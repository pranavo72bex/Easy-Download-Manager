# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

"""The QA scenarios. Each takes no arguments, raises Fail or Skip, or returns
a short note. Names are unique: each scenario uses its own file names, so the
origin's per-name counters are its own."""
import json
import os
import pathlib
import shutil
import struct
import subprocess
import time
import urllib.parse

from harness import (BINARY, EDM, DOWNLOADS, MOCKVIDEO, ORIGIN, ORIGIN_HOST, Fail, Skip, check, content, exact,
                     no_leftovers, proxied, reason, seed_of, stats, toxiproxy, url)
import sys

# UTF-8 for this script's own output, whatever the console's code page.
for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass

SCENARIOS = {}
MB = 1 << 20


def scenario(fn):
    SCENARIOS[fn.__name__] = fn
    return fn


def simple(name, size, settings=None, seconds=60, **opts):
    """One download from start to end; the file checked and nothing left over."""
    edm = EDM(name, settings).start()
    try:
        edm.add(url(name, size, **opts))
        row = edm.wait(f"/f/{urllib.parse.quote(name)}?", seconds=seconds)
        exact(row, name, size)
        no_leftovers(edm, row)
        return row
    finally:
        edm.close()


# ------------------------------------------------------------ the basics

@scenario
def single_connection():
    simple("single.bin", 3 * MB, {"connections": 1})
    check(stats("single.bin")["max_open"] == 1, f"1 connection asked, {stats('single.bin')['max_open']} used")


@scenario
def connections_1_8_32():
    used = {}
    for n in (1, 8, 32):
        name = f"conn{n}.bin"
        simple(name, 24 * MB, {"connections": n}, drip=4 * MB)
        # Held at once for more than a moment (origin.py `held_at_once`): one
        # socket torn down as the next opens is not a connection more.
        used[n] = stats(name)["max_held"]
        if used[n] > n:
            # Which requests overlapped: seconds from the first, and the bytes each asked for.
            spans = sorted(stats(name)["spans"])
            for began, ended, a, z in spans:
                print(f"  {began - spans[0][0]:7.3f} {ended - spans[0][0]:7.3f}  bytes {a}-{z}", flush=True)
        check(used[n] <= n, f"{n} connections allowed, {used[n]} held at once (sockets at any instant: {stats(name)['max_open']})")
    check(used[8] > 1 and used[32] > used[8] // 2, f"connections opened: {used}")
    return f"opened {used}"


@scenario
def sizes_and_boundaries():
    for size in (0, 1, 65535, 65536, 65537, MB - 1, MB, MB + 1, 4 * MB - 1, 4 * MB + 1):
        simple(f"size{size}.bin", size, {"connections": 8})


@scenario
def no_range_support():
    simple("noranges.bin", 6 * MB, {"connections": 8}, ranges=0)
    simple("arnone.bin", 6 * MB, {"connections": 8}, ar="none")
    check(stats("noranges.bin")["requests"] <= 2, f"no ranges, yet {stats('noranges.bin')['requests']} requests")


@scenario
def length_missing_or_chunked():
    simple("nolen.bin", 3 * MB + 7, {"connections": 8}, nolen=1)
    simple("chunked.bin", 3 * MB + 7, {"connections": 8}, chunked=1)


@scenario
def length_wrong():
    # Says more than it sends, then closes: must never be "completed" short.
    edm = EDM("length_wrong", {"connections": 4}).start()
    try:
        edm.add(url("longclaim.bin", 1 * MB, len=2 * MB))
        row = edm.wait("longclaim.bin", seconds=90)
        if row["state"]["kind"] == "completed":
            size = pathlib.Path(row["path"]).stat().st_size
            check(size == row["progress"]["total"], f"completed with {size} bytes but reports {row['progress']['total']}")
            check(size != 2 * MB, "a file padded to the claimed length")
        else:
            check(reason(row), "failed without a reason")
        no_leftovers(edm)
    finally:
        edm.close()


# ------------------------------------------------------------ redirects, names

@scenario
def redirects():
    edm = EDM("redirects").start()
    try:
        names = []
        for code in (301, 302, 307, 308):
            name = f"r{code}.bin"
            edm.add(f"{ORIGIN}/redir/{code}/4/f/{name}?size={MB + code}")
            names.append((name, MB + code))
        edm.add(f"{ORIGIN}/rel/3/f/rel.bin?size={MB}")
        names.append(("rel.bin", MB))
        for name, size in names:
            exact(edm.wait(name, seconds=60), name, size)
        edm.add(f"{ORIGIN}/loop/302/loop.bin")
        row = edm.wait("/loop/", seconds=60)
        check(row["state"]["kind"] == "failed", f"a redirect loop ended {row['state']}")
        check(reason(row), "a redirect loop failed with no reason")
        no_leftovers(edm)
        return f"loop said: {reason(row)}"
    finally:
        edm.close()


HOSTILE_NAMES = {
    "unicode": "attachment; filename*=UTF-8''%E6%96%87%E4%BB%B6%20r%C3%A9sum%C3%A9.pdf",
    "spaces": 'attachment; filename="my report  final.pdf"',
    "traversal": 'attachment; filename="../../evil.exe"',
    "traversal_star": "attachment; filename*=UTF-8''..%2F..%2F..%2Fetc%2Fevil.sh",
    "absolute": 'attachment; filename="/etc/passwd"',
    "backslash": 'attachment; filename="..\\\\..\\\\win.ini"',
    "con": 'attachment; filename="CON"',
    "nul_ext": 'attachment; filename="NUL.txt"',
    "long": 'attachment; filename="' + "a" * 400 + '.bin"',
    "dots": 'attachment; filename="..."',
    # Percent-encoded: a raw control byte in a header is not HTTP at all, and
    # the client refusing the response is right.
    "control": "attachment; filename*=UTF-8''bad%01name%0A.bin",
}


@scenario
def hostile_filenames():
    edm = EDM("hostile_filenames").start()
    try:
        out = edm.out.resolve()
        for key, cd in HOSTILE_NAMES.items():
            edm.add(url(f"cd_{key}", 1000, cd=cd))
        seen = {}
        for key in HOSTILE_NAMES:
            row = edm.wait(f"/f/cd_{key}?", seconds=60)
            p = exact(row, f"cd_{key}", 1000).resolve()
            check(out in p.parents, f"{key}: written outside the folder: {p}")
            check(len(p.name.encode()) <= 255, f"{key}: name of {len(p.name.encode())} bytes")
            check(not any(ord(c) < 32 for c in p.name), f"{key}: control character in {p.name!r}")
            check(p.name.upper().split(".")[0] not in ("CON", "NUL", "PRN", "AUX"), f"{key}: reserved Windows name {p.name}")
            check(p.name not in ("", ".", ".."), f"{key}: empty name")
            seen[key] = p.name
        check("文件" in seen["unicode"], f"unicode name lost: {seen['unicode']}")
        check(seen["spaces"].startswith("my report"), f"spaces: {seen['spaces']}")
        no_leftovers(edm)
        return json.dumps(seen, ensure_ascii=False)[:300]
    finally:
        edm.close()


@scenario
def no_overwrite():
    edm = EDM("no_overwrite").start()
    try:
        keep = edm.out / "same.bin"
        keep.write_bytes(b"the person's own file")
        edm.add(url("same.bin", 50_000))
        row = edm.wait("same.bin")
        p = exact(row, "same.bin", 50_000)
        check(keep.read_bytes() == b"the person's own file", "an existing file was overwritten")
        check(p != keep, "downloaded over the existing file")
        return f"saved as {p.name}"
    finally:
        edm.close()


# ------------------------------------------------------------ resume

def mid(edm, needle, at, seconds=60):
    """Waits until `needle` has at least `at` bytes."""
    deadline = time.time() + seconds
    while time.time() < deadline:
        r = edm.row(needle)
        if r and r["progress"]["downloaded"] >= at:
            return r
        if r and r["state"]["kind"] in ("completed", "failed"):
            raise Fail(f"{needle} ended before {at} bytes: {r['state']}")
        time.sleep(0.1)
    r = edm.row(needle)
    raise Fail(f"{needle} never reached {at} bytes: {r and r['state']} {r and r['progress']} {r and r.get('stalled')}")


@scenario
def pause_resume():
    edm = EDM("pause_resume", {"connections": 4}).start()
    try:
        edm.add(url("pause.bin", 8 * MB, drip=MB))
        row = mid(edm, "pause.bin", 2 * MB)
        check(edm.act("downloads.pause", row)["ok"], "pause refused")
        row = edm.wait("pause.bin", kinds=("paused",), seconds=10)
        # The row is paused at once, and what was in flight as it stopped is
        # counted a moment later (the runner's Update::Progress after a
        # pause): held is the count once two reads agree, then it must stay.
        held, deadline = row["progress"]["downloaded"], time.time() + 5
        while time.time() < deadline:
            time.sleep(0.3)
            now = edm.row("pause.bin")["progress"]["downloaded"]
            if now == held:
                break
            held = now
        time.sleep(1.5)
        check(edm.row("pause.bin")["progress"]["downloaded"] == held, "bytes still arriving while paused")
        check(edm.act("downloads.resume", row)["ok"], "resume refused")
        exact(edm.wait("pause.bin", seconds=90), "pause.bin", 8 * MB)
        no_leftovers(edm, edm.row("pause.bin"))
    finally:
        edm.close()


def restart_resume(kill):
    tag = "kill" if kill else "restart"
    name = f"{tag}.bin"
    edm = EDM(f"{tag}_resume", {"connections": 4}).start()
    try:
        # Slow enough that the stop comes seconds in: EDM writes down how far
        # each range got once a second, and a stop before the first record
        # rightly starts again.
        edm.add(url(name, 8 * MB, drip=256 * 1024, etag='"v1"'))
        mid(edm, name, 3 * MB, seconds=60)
        edm.stop(kill=kill)
        before = stats(name)["bytes"]
        edm.start()
        row = edm.row(name)
        check(row is not None, "the download was forgotten after the restart")
        if row["state"]["kind"] in ("paused", "failed"):
            edm.act("downloads.resume", row)
        exact(edm.wait(name, seconds=120), name, 8 * MB)
        sent = stats(name)["bytes"] - before
        check(sent < 8 * MB, f"resumed from scratch: {sent} more bytes sent for 8 MB")
        no_leftovers(edm, edm.row(name))
        return f"{sent // 1024} KB fetched after the {tag}"
    finally:
        edm.close()


@scenario
def resume_after_restart():
    return restart_resume(kill=False)


@scenario
def resume_after_kill9():
    return restart_resume(kill=True)


@scenario
def resume_without_ranges():
    edm = EDM("resume_without_ranges", {"connections": 4}).start()
    try:
        edm.add(url("norange_resume.bin", 6 * MB, ranges=0, drip=2 * MB))
        row = mid(edm, "norange_resume.bin", 2 * MB)
        edm.act("downloads.pause", row)
        edm.wait("norange_resume.bin", kinds=("paused",), seconds=10)
        edm.act("downloads.resume", row)
        exact(edm.wait("norange_resume.bin", seconds=90), "norange_resume.bin", 6 * MB)
        no_leftovers(edm, edm.row("norange_resume.bin"))
    finally:
        edm.close()


@scenario
def file_replaced_mid_download():
    """The server's file changes (new ETag, new bytes) while EDM fetches it:
    the result is one version whole, or a clear failure; never the two stitched."""
    notes = []
    for variant, extra in (("same size", {}), ("new size", {"newsize": 5 * MB})):
        name = f"changing_{variant[:3]}.bin"
        edm = EDM(f"changing_{variant[:3]}", {"connections": 8}).start()
        try:
            # Slow, so ranges asked for later (splits, retries) meet the new file.
            edm.add(f"{ORIGIN}/changing/{name}?" + urllib.parse.urlencode({"size": 6 * MB, "flip": 2 * MB, "drip": 256 * 1024, **extra}))
            row = edm.wait(name, seconds=180)
            if row["state"]["kind"] == "completed":
                p = pathlib.Path(row["path"])
                got = content.file_sha256(p)
                size = p.stat().st_size
                v1 = content.sha256(seed_of(name), 6 * MB)
                v2 = content.sha256(seed_of(name) + 1, int(extra.get("newsize", 6 * MB)))
                check(got in (v1, v2), f"{variant}: the file is neither version ({size} bytes): two versions stitched")
                notes.append(f"{variant}: {'v2' if got == v2 else 'v1'} whole, {len(stats(name)['ranges'])} requests")
            else:
                check(reason(row), f"{variant}: failed with no reason")
                notes.append(f"{variant}: failed: {reason(row)}")
        finally:
            edm.close()
    return "; ".join(notes)


@scenario
def range_past_end_416():
    """The file shrinks while paused: the resume's range is past its end (416)."""
    name = "shrinks.bin"
    edm = EDM("range_past_end_416", {"connections": 1}).start()
    try:
        edm.add(f"{ORIGIN}/changing/{name}?" + urllib.parse.urlencode({"size": 6 * MB, "flip": 3 * MB, "newsize": MB, "drip": MB}))
        row = mid(edm, name, 3 * MB + 1, seconds=60)
        edm.act("downloads.pause", row)
        edm.wait(name, kinds=("paused",), seconds=10)
        edm.act("downloads.resume", row)
        row = edm.wait(name, seconds=90)
        if row["state"]["kind"] == "completed":
            p = pathlib.Path(row["path"])
            check(content.file_sha256(p) == content.sha256(seed_of(name) + 1, MB),
                  f"completed with {p.stat().st_size} bytes that are not the new file")
            return "restarted and fetched the new file"
        check(reason(row), "failed with no reason")
        return f"failed: {reason(row)}"
    finally:
        edm.close()


# ------------------------------------------------------------ server errors

@scenario
def http_errors():
    # Three tries: the default ten, half a minute apart at the end, take over
    # two minutes to fail a lasting 500, by design.
    edm = EDM("http_errors", {"attempts": 3}).start()
    try:
        for code in (404, 403, 500):
            edm.add(url(f"err{code}.bin", 1000, status=code))
        said = {}
        for code in (404, 403, 500):
            row = edm.wait(f"err{code}.bin", seconds=120)
            check(row["state"]["kind"] == "failed", f"{code}: {row['state']}")
            check(reason(row), f"{code}: failed with no reason")
            said[code] = reason(row)
        no_leftovers(edm)
        return json.dumps(said)[:300]
    finally:
        edm.close()


@scenario
def retry_503_and_429():
    edm = EDM("retry_503_and_429").start()
    try:
        t0 = time.time()
        edm.add(url("busy503.bin", MB, e503=2), url("slow429.bin", MB, e429=2, ra=2))
        exact(edm.wait("busy503.bin", seconds=120), "busy503.bin", MB)
        exact(edm.wait("slow429.bin", seconds=120), "slow429.bin", MB)
        took = time.time() - t0
        check(stats("slow429.bin")["requests"] >= 3, "429 was not retried")
        return f"{took:.1f}s"
    finally:
        edm.close()


@scenario
def stalls_and_cuts():
    simple("cut.bin", 6 * MB, {"connections": 4}, cut=300_000, cutn=6)
    simple("stall.bin", 3 * MB, {"connections": 2}, seconds=180, stall=500_000, stalln=2)
    simple("drip1k.bin", 6_000, {"connections": 1}, seconds=60, drip=1024)


# ------------------------------------------------------------ auth, cookies, TLS

@scenario
def basic_auth():
    edm = EDM("basic_auth").start()
    try:
        host = urllib.parse.urlsplit(ORIGIN)
        good = f"{host.scheme}://qa:secret@{host.netloc}/basic/auth_ok.bin?size={MB}"
        edm.add(good, f"{ORIGIN}/basic/auth_none.bin?size={MB}")
        exact(edm.wait("auth_ok.bin"), "auth_ok.bin", MB)
        row = edm.wait("auth_none.bin", seconds=120)
        check(row["state"]["kind"] == "failed", f"no login: {row['state']}")
        check(reason(row), "no login: failed with no reason")
        return reason(row)
    finally:
        edm.close()


def native_host(edm, *messages):
    """Speaks to EDM as the browser does: EDM started as the native host."""
    frames = b"".join(struct.pack("<I", len(m)) + m for m in (json.dumps(x).encode() for x in messages))
    run = subprocess.run([str(BINARY), "chrome-extension://fojpndfjodldkfbamkofdmnfedgjjejo/"],
                         input=frames, capture_output=True, timeout=60, env={**os.environ, "EDM_HOME": str(edm.home)})
    out, answers = run.stdout, []
    while len(out) >= 4:
        n = struct.unpack("<I", out[:4])[0]
        answers.append(json.loads(out[4:4 + n]))
        out = out[4 + n:]
    return answers


@scenario
def cookie_from_browser():
    edm = EDM("cookie_from_browser").start()
    try:
        hello = {"protocolVersion": 1, "type": "engine.hello"}
        u = f"{ORIGIN}/cookie/cookie_ok.bin?size={MB}"
        said = native_host(edm, hello, {"protocolVersion": 1, "type": "download.start", "id": "c1", "url": u,
                                       "referrer": ORIGIN + "/", "cookies": "session=qa; other=1"})
        check(any(a.get("type") == "download.started" for a in said), f"the hand-off was refused: {said}")
        exact(edm.wait("cookie_ok.bin"), "cookie_ok.bin", MB)
        # Header names in any case: hyper sends them in lower case.
        sent = [next((v for k, v in h.items() if k.lower() == "cookie"), "") for h in stats("cookie_ok.bin")["headers"]]
        check(all("session=qa" in c for c in sent), f"a request went without the cookie: {sent}")
    finally:
        edm.close()


@scenario
def bad_certificates():
    if not os.environ.get("ORIGIN"):
        raise Skip("the HTTPS ports are the origin container's; run in the compose stack")
    edm = EDM("bad_certificates").start()
    try:
        cases = {8443: "private CA", 8444: "expired", 8445: "wrong host", 8446: "self-signed"}
        for port in cases:
            edm.add(f"https://{ORIGIN_HOST}:{port}/f/tls{port}.bin?size=1000")
        said = {}
        for port, what in cases.items():
            row = edm.wait(f"tls{port}.bin", seconds=120)
            check(row["state"]["kind"] == "failed", f"{what}: accepted ({row['state']})")
            check(reason(row), f"{what}: failed with no reason")
            said[what] = reason(row)
            check(stats(f"tls{port}.bin").get("requests", 0) == 0, f"{what}: a request got through")
        no_leftovers(edm)
        return json.dumps(said)[:400]
    finally:
        edm.close()


# ------------------------------------------------------------ the queue

@scenario
def queue_limit_20():
    edm = EDM("queue_limit_20", {"concurrency": 3, "connections": 2}).start()
    try:
        names = [f"q{i:02}.bin" for i in range(20)]
        edm.add(*[url(n, 600_000, drip=600_000) for n in names])
        most = 0
        deadline = time.time() + 180
        while time.time() < deadline:
            rows = [r for r in edm.rows() if "/f/q" in r["url"]]
            running = sum(1 for r in rows if r["state"]["kind"] == "running")
            most = max(most, running)
            if len(rows) == 20 and all(r["state"]["kind"] in ("completed", "failed") for r in rows):
                break
            time.sleep(0.2)
        check(most <= 3, f"{most} running with a limit of 3")
        for n in names:
            exact(edm.row(f"/f/{n}?"), n, 600_000)
        return f"at most {most} at once"
    finally:
        edm.close()


@scenario
def duplicate_url():
    edm = EDM("duplicate_url").start()
    try:
        u = url("dup.bin", MB)
        first = edm.add(u)
        exact(edm.wait("dup.bin"), "dup.bin", MB)
        second = edm.add(u)
        rows = [r for r in edm.rows() if "dup.bin" in r["url"]]
        check(len(rows) == 1, f"the same link listed {len(rows)} times ({first}, {second})")
        files = [p for p in edm.out.iterdir() if p.name.startswith("dup")]
        check(len(files) == 1, f"the same link saved {len(files)} times: {files}")
        return json.dumps(second)
    finally:
        edm.close()


@scenario
def cancel_each_phase():
    edm = EDM("cancel_each_phase", {"connections": 4}).start()
    try:
        edm.add(url("cancel_connecting.bin", MB, delay=8))
        time.sleep(1)
        row = edm.row("cancel_connecting.bin")
        check(edm.act("downloads.cancel", row)["ok"], "cancel refused while connecting")
        edm.wait("cancel_connecting.bin", kinds=("cancelled",), seconds=15)
        edm.add(url("cancel_moving.bin", 8 * MB, drip=MB))
        row = mid(edm, "cancel_moving.bin", MB)
        check(edm.act("downloads.cancel", row)["ok"], "cancel refused while downloading")
        edm.wait("cancel_moving.bin", kinds=("cancelled",), seconds=15)
        time.sleep(1)
        for n in ("cancel_connecting.bin", "cancel_moving.bin"):
            no_leftovers(edm, edm.row(n))
            check(not (edm.out / n).exists(), f"{n}: a file left after cancel")
    finally:
        edm.close()


@scenario
def history_after_restart():
    edm = EDM("history_after_restart").start()
    try:
        edm.add(url("hist.bin", 100_000), url("hist404.bin", 10, status=404))
        edm.wait("hist.bin")
        edm.wait("hist404.bin", seconds=120)
        before = {r["url"]: r["state"]["kind"] for r in edm.rows()}
        edm.stop()
        edm.start()
        after = {r["url"]: r["state"]["kind"] for r in edm.rows()}
        check(before == after, f"history changed across a restart: {before} -> {after}")
    finally:
        edm.close()


@scenario
def resources_over_100_downloads():
    edm = EDM("resources_over_100_downloads", {"concurrency": 4, "connections": 4}).start()
    try:
        def wave(i):
            names = [f"leak{i}_{j}.bin" for j in range(20)]
            edm.add(*[url(n, 200_000) for n in names])
            for n in names:
                exact(edm.wait(f"/f/{n}?", seconds=120), n, 200_000)
        # Tokio keeps an idle blocking thread for 10 s: counted sooner, the two numbers say how many
        # were busy at once, and not whether any stayed behind.
        settle = 12
        wave(0)
        time.sleep(settle)
        base = edm.pid_stats()
        for i in range(1, 5):
            wave(i)
        time.sleep(settle)
        end = edm.pid_stats()
        check(end[1] <= base[1] + 8, f"open files grew {base[1]} -> {end[1]} over 80 downloads")
        if base[2]:
            check(end[2] <= base[2] + 8, f"threads grew {base[2]} -> {end[2]}")
        check(end[0] <= base[0] * 1.5 + 20_000, f"memory grew {base[0]} -> {end[0]} KB")
        return f"rss {base[0]}->{end[0]} KB, fds {base[1]}->{end[1]}, threads {base[2]}->{end[2]}"
    finally:
        edm.close()


# ------------------------------------------------------------ the disk

def small_disk():
    total = shutil.disk_usage(DOWNLOADS).total
    if total > 1 << 30:
        raise Skip(f"the download folder is not a small disk ({total >> 20} MB); run in the compose stack")


def held_for_room(edm, needle):
    """EDM pauses a download that will not fit and says why in the row's
    `stalled` (the window offers another folder, or Resume once there is
    room): a pause with that reason, not a failure."""
    row = edm.wait(needle, kinds=("paused", "failed", "completed"), seconds=120)
    check(row["state"]["kind"] != "completed", f"{needle}: bigger than the disk, yet completed")
    said = row.get("stalled") or reason(row)
    check(any(w in said.lower() for w in ("room", "space", "disk", "full")), f"{needle}: unclear: {row['state']} {said!r}")
    return row, said


@scenario
def disk_full():
    small_disk()
    edm = EDM("disk_full", {"connections": 4}).start()
    try:
        free = shutil.disk_usage(DOWNLOADS).free
        edm.add(url("toobig.bin", free + 50 * MB))
        row, said = held_for_room(edm, "toobig.bin")
        check(not any(edm.out.iterdir()), f"files left for a download that did not fit: {list(edm.out.iterdir())}")
        edm.act("downloads.cancel", row)
        # The disk is usable again afterwards and a small download still works.
        edm.add(url("after_full.bin", MB))
        exact(edm.wait("after_full.bin", seconds=60), "after_full.bin", MB)
        return said
    finally:
        edm.close()
        shutil.rmtree(DOWNLOADS / "disk_full", ignore_errors=True)


@scenario
def disk_fills_mid_download():
    """No length stated, so nothing to refuse up front: the disk fills while
    the bytes arrive. Stopped with a reason, the disk not left full."""
    small_disk()
    edm = EDM("disk_fills", {"connections": 1}).start()
    try:
        edm.add(url("fills.bin", 400 * MB, nolen=1, ranges=0))
        row = edm.wait("fills.bin", kinds=("paused", "failed", "completed"), seconds=180)
        check(row["state"]["kind"] != "completed", "400 MB on a 200 MB disk, yet completed")
        said = row.get("stalled") or reason(row)
        check(said, f"stopped with no reason: {row['state']}")
        edm.act("downloads.cancel", row)
        time.sleep(1)
        check(shutil.disk_usage(DOWNLOADS).free > 150 * MB, f"the disk left full: {shutil.disk_usage(DOWNLOADS).free >> 20} MB free")
        return said
    finally:
        edm.close()
        shutil.rmtree(DOWNLOADS / "disk_fills", ignore_errors=True)


@scenario
def five_gigabytes_on_small_disk():
    small_disk()
    edm = EDM("five_gb", {"connections": 8}).start()
    try:
        edm.add(url("five.bin", 5 << 30))
        row, said = held_for_room(edm, "five.bin")
        check("5" in said, f"the 5 GB size is not said: {said}")
        edm.act("downloads.cancel", row)
        return said
    finally:
        edm.close()
        shutil.rmtree(DOWNLOADS / "five_gb", ignore_errors=True)


@scenario
def folder_removed_or_read_only():
    notes = []
    for how in ("removed", "read_only"):
        edm = EDM(f"folder_{how}", {"connections": 2}).start()
        try:
            name = f"folder_{how}.bin"
            edm.add(url(name, 6 * MB, drip=MB))
            mid(edm, name, MB)
            if how == "removed":
                shutil.rmtree(edm.out)
            else:
                edm.out.chmod(0o555)
            row = edm.wait(name, kinds=("failed", "completed"), seconds=120)
            if row["state"]["kind"] == "completed":
                exact(row, name, 6 * MB)
                notes.append(f"{how}: completed in {pathlib.Path(row['path']).parent}")
            else:
                check(reason(row), f"{how}: failed with no reason")
                notes.append(f"{how}: {reason(row)}")
        finally:
            edm.out.mkdir(parents=True, exist_ok=True)
            edm.out.chmod(0o755)
            edm.close()
    return "; ".join(notes)


# ------------------------------------------------------------ the network (toxiproxy)

def through_proxy(name, size, settings, during, seconds=180, before=None):
    base = proxied()
    if before:
        before()
    edm = EDM(name, settings).start()
    try:
        edm.add(f"{base}/f/{name}?size={size}&drip={2 * MB}")
        mid(edm, name, MB, seconds=seconds)
        during()
        row = edm.wait(name, kinds=("completed", "failed"), seconds=seconds)
        if row["state"]["kind"] == "failed":
            edm.act("downloads.resume", row)
            row = edm.wait(name, seconds=seconds)
        exact(row, name, size)
        no_leftovers(edm, row)
    finally:
        edm.close()
        toxiproxy("DELETE", "/proxies/origin")


def outage(seconds):
    def go():
        toxiproxy("POST", "/proxies/origin", {"enabled": False})
        time.sleep(seconds)
        toxiproxy("POST", "/proxies/origin", {"enabled": True})
    return go


@scenario
def network_loss_5s():
    through_proxy("loss5.bin", 8 * MB, {"connections": 4}, outage(5))


@scenario
def network_loss_60s():
    through_proxy("loss60.bin", 8 * MB, {"connections": 4}, outage(60), seconds=300)


@scenario
def bad_link():
    def toxics():
        for t in ({"name": "lat", "type": "latency", "attributes": {"latency": 300, "jitter": 200}},
                  {"name": "bw", "type": "bandwidth", "attributes": {"rate": 200}},
                  {"name": "reset", "type": "reset_peer", "toxicity": 0.05, "attributes": {"timeout": 2000}}):
            toxiproxy("POST", "/proxies/origin/toxics", t)
    # From the first byte: latency with jitter, 200 KB/s on each connection, and
    # one connection in twenty reset.
    through_proxy("badlink.bin", 6 * MB, {"connections": 8}, lambda: None, seconds=300, before=toxics)


# ------------------------------------------------------------ video pages

def mockvideo():
    if not MOCKVIDEO:
        raise Skip("no mock video site")
    return MOCKVIDEO


@scenario
def video_page():
    # A video page of a site other than YouTube, typed or pasted as an address.
    # Since 2026-11-21 (contract row B40, `edm_core::pagemedia`) a page that
    # carries a video EDM can find is not asked about: its video is downloaded
    # under the page's title (og:title "QA clip"), whole, and nothing of the
    # page is saved beside it. Only a page with none is refused here
    # (`video_page_without_media`).
    import urllib.request
    site = mockvideo()
    edm = EDM("video_page").start()
    try:
        edm.add(f"{site}/watch?v=ok")
        row = edm.wait("watch?v=ok", seconds=180)
        check(row["state"]["kind"] == "completed", f"{row['state']} {reason(row)!r}")
        saved = pathlib.Path(row["path"])
        with urllib.request.urlopen(f"{site}/clip.mp4", timeout=30) as served:
            clip = served.read()
        check(saved.read_bytes() == clip, f"{saved.name} is not the page's clip.mp4 ({saved.stat().st_size} of {len(clip)} bytes)")
        check(saved.name.startswith("QA clip"), f"named {saved.name!r}, not after the page's title")
        files = sorted(x.name for x in saved.parent.iterdir())
        check(files == [saved.name], f"beside the video, the folder holds {files}")
        no_leftovers(edm, row)
        return saved.name
    finally:
        edm.close()


@scenario
def video_page_without_media():
    site = mockvideo()
    edm = EDM("video_page_without_media").start()
    try:
        edm.add(f"{site}/nomedia.html")
        row = edm.wait("nomedia.html", seconds=180)
        if row["state"]["kind"] == "completed":
            # Saved as the page itself is an acceptable answer for a plain page.
            check(pathlib.Path(row["path"]).stat().st_size < 10_000, "a page with no media saved as something large")
            return "saved the page"
        check(reason(row), "failed with no reason")
        return reason(row)
    finally:
        edm.close()


@scenario
def hls_streams():
    site = mockvideo()
    edm = EDM("hls_streams").start()
    try:
        edm.add(f"{site}/hls/index.m3u8", f"{site}/hls-missing/index.m3u8")
        good = edm.wait("/hls/index.m3u8", seconds=180)
        check(good["state"]["kind"] == "completed", f"HLS: {good['state']}")
        check(pathlib.Path(good["path"]).stat().st_size > 10_000, "HLS file tiny")
        bad = edm.wait("/hls-missing/index.m3u8", seconds=180)
        check(bad["state"]["kind"] == "failed", f"HLS with a segment missing: {bad['state']}")
        check(reason(bad), "missing segment: failed with no reason")
        return reason(bad)
    finally:
        edm.close()
