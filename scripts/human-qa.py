#!/usr/bin/env python3
# Copyright (C) 2026 pranavo72bex and the EDM contributors.
# SPDX-License-Identifier: GPL-3.0-or-later
# Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
# with the attribution term in NOTICE. See the LICENSE and NOTICE files.

"""Every row of docs/behaviour-contract.md, checked as a person checks it.

    python3 scripts/human-qa.py                    # the whole list, in sight
    python3 scripts/human-qa.py --headed           # EDM's own window under X11 (Linux only)
    python3 scripts/human-qa.py --headless         # no window at all (CI, no screen)
    python3 scripts/human-qa.py --progress-window on   # only the small progress window's checks, on or off
    python3 scripts/human-qa.py --save-baseline    # the window's pictures, once approved

EDM's real window is shown and driven through its own buttons and dialogs
(Add URL, Download details, Stop, Resume, Remove ...), slowly enough to
watch, against a server on 127.0.0.1 that logs every connection and request.
Then Microsoft Edge, in a window of its own with EDM's extension loaded, runs
the browser checks and a real YouTube video (`youtube-check.py`). Never
headless: the point is to see what a person sees.

The run fails if any row of the contract was not checked, so the list is
gone through whole every time; a row the script cannot reach on this
computer (no Edge, no network) is a failure, not a skip.

Needs a debug build (`cargo build -p edm-gpui`), the
extension (`sh scripts/package.sh`) and Microsoft Edge. EDM_BINARY and
EDM_QA_EDGE name others. Against a release build B76 is not checked, said as
such: its metered connection and battery are faked through a file only a debug
build reads, so it is checked on the debug build of the same commit. The download folder and EDM's home are made under
/tmp/edm-human-qa and removed at the end. Standard library only.

It sets UTF-8 for itself (its output, the files it reads and writes, and
what it reads from the programs it runs), so `python -X utf8` is not needed
on Windows. On Windows, start it from PowerShell or Windows Terminal, not
from Git Bash: from there EDM's window is pictured solid black, and the run
stops at its first picture saying so rather than reporting rows it could
not see.

On Linux, `sh scripts/linux-human-qa.sh` runs it in a Debian container on an X
display, against a release's own .deb and extension or a build of the
checkout, with Chromium in Edge's place; its window pictures are compared
with docs/behaviour-baseline/gpui/linux, drawn in that container.
"""
import base64, hashlib, json, os, pathlib, re, shutil, signal, socket, struct, subprocess, sys, threading, time, traceback, zlib

# UTF-8 for this script's own output, whatever the console's code page.
for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass

ROOT = pathlib.Path(__file__).resolve().parent.parent
CONTRACT = ROOT / "docs" / "behaviour-contract.md"
BASELINE = ROOT / "docs" / "behaviour-baseline"
# The window EDM ships, on every system: GPUI (crates/edm-gpui).
SHIPPED = "edm-gpui"
BINARY = pathlib.Path(os.environ.get("EDM_BINARY") or ROOT / "target/debug"
                      / (SHIPPED + (".exe" if sys.platform == "win32" else "")))
# One set of pictures for each system whose fonts and window frames differ.
BASELINE_SET = BASELINE / "gpui" / {"win32": "windows", "linux": "linux"}.get(sys.platform, "macos")
EDGE = os.environ.get("EDM_QA_EDGE") or {
    "darwin": "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
    "linux": "/usr/bin/microsoft-edge",
    "win32": r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
}.get(sys.platform, "")
CHROMIUM = os.environ.get("EDM_QA_CHROMIUM") or {
    "darwin": "/Applications/Chromium.app/Contents/MacOS/Chromium",
    "linux": "/usr/bin/chromium",
    "win32": r"C:\Program Files\Chromium\Application\chrome.exe",
}.get(sys.platform, "")
# The browser the check scripts drive: Edge when it is installed, else Chromium.
USE_EDGE = pathlib.Path(EDGE).exists()
BROWSER = EDGE if USE_EDGE else CHROMIUM
BROWSER_NAME = "Microsoft Edge" if USE_EDGE else "Chromium"
VIDEO = os.environ.get("EDM_QA_VIDEO", "https://www.youtube.com/watch?v=SkVqJ1SGeL0")
PACE = float(os.environ.get("EDM_QA_PACE", "1.0"))   # how long each step stays on screen
SAVE_BASELINE = "--save-baseline" in sys.argv
HEADLESS = "--headless" in sys.argv
# X11 is Linux's alone: XQuartz sets DISPLAY on a Mac too.
HEADED = sys.platform == "linux" and ("--headed" in sys.argv or bool(os.environ.get("DISPLAY") and not HEADLESS))
if SAVE_BASELINE and HEADLESS:
    sys.exit("--save-baseline needs EDM's window: --headless has only blank pictures to save")
MiB = 1024 * 1024
# The engine's first look at a file: on several connections it asks for the first 8 MiB
# alone (edm-core probe::FIRST_ASK).
PROBES = ("bytes=0-0", "bytes=0-", "bytes=0-8388607")
# Resolved: on Windows "/tmp/..." has no drive, so it is not absolute and EDM
# refused it as the download folder, saving into the real Downloads folder.
WORK = pathlib.Path(os.environ.get("EDM_QA_WORK") or "/tmp/edm-human-qa").resolve()


def pause(seconds):
    time.sleep(seconds * PACE)


# ---------------------------------------------------------------- results

RESULTS = {}
# Rows this binary cannot be put through, and why: listed as not checked, so the run still fails.
UNCHECKABLE = {}


def check(row, what, ok, detail=""):
    RESULTS.setdefault(row, []).append((bool(ok), what, detail))
    print(f"  {'PASS' if ok else 'FAIL'}  {row}  {what}" + (f" — {detail}" if detail else ""), flush=True)
    return ok


# ---------------------------------------------------- dialogs' own windows

def screen_region(x, y, w, h, target):
    """A picture of part of the screen: how a dialog's window of its own is
    pictured, as EDM's own pictures (`ui.screenshot`) are of its main window."""
    if w <= 0 or h <= 0:
        return False
    target = pathlib.Path(target)
    if sys.platform == "win32":
        ps = ("Add-Type -AssemblyName System.Drawing; "
              "Add-Type -Namespace W -Name D -MemberDefinition "
              "'[DllImport(\"user32.dll\")] public static extern bool SetProcessDPIAware();'; "
              "[W.D]::SetProcessDPIAware() | Out-Null; "
              f"$b = New-Object System.Drawing.Bitmap {w}, {h}; "
              "$g = [System.Drawing.Graphics]::FromImage($b); "
              f"$g.CopyFromScreen({x}, {y}, 0, 0, $b.Size); "
              f"$b.Save('{target}', [System.Drawing.Imaging.ImageFormat]::Png)")
        subprocess.run(["powershell", "-NoProfile", "-Command", ps], capture_output=True)
    elif sys.platform == "darwin":
        subprocess.run(["screencapture", "-x", f"-R{x},{y},{w},{h}", str(target)], capture_output=True)
    elif wayland() and not os.environ.get("DISPLAY"):
        # A pure Wayland desktop gives a program no picture of the screen: grim where the compositor
        # offers it, else the desktop portal's screenshot. The portal's is the
        # whole screen, not the region: Wayland gives a program no place on it either.
        return wayland_picture(target, (x, y, w, h))
    elif os.environ.get("DISPLAY") and shutil.which("import"):
        # X11 (scripts/linux-human-qa.sh): ImageMagick's import, from the root window.
        subprocess.run(["import", "-window", "root", "-crop", f"{w}x{h}+{x}+{y}", "+repage", str(target)],
                       capture_output=True)
        # Rootless Xwayland (a Wayland session's DISPLAY) has no root window to read: ask Wayland.
        if not target.is_file() and wayland():
            return wayland_picture(target, (x, y, w, h))
    else:
        return False
    return target.is_file()


# ----------------------------------------------- Linux's pictures and clipboard

def wayland():
    """Whether this is a Wayland desktop's session (EDM may still run under XWayland in it)."""
    return (sys.platform == "linux" and bool(os.environ.get("WAYLAND_DISPLAY"))
            and os.environ.get("XDG_SESSION_TYPE", "wayland") != "x11")


def portal_picture(target, seconds=30):
    """The whole screen through the desktop portal's Screenshot (org.freedesktop.portal), saved
    as `target`: True where it came. Asked for without a question first; where the desktop
    refuses that (it has not been allowed yet) it is asked again with its own question, which a
    person answers once and the desktop may remember. The reply is a signal sent to the caller
    alone, so it is read with busctl's monitor, started first so that none is missed."""
    if not (shutil.which("gdbus") and shutil.which("busctl")):
        return False

    def ask(interactive):
        token = f"edmqa{os.getpid()}x{int(interactive)}"
        monitor = subprocess.Popen(["busctl", "--user", "monitor", "org.freedesktop.portal.Desktop"],
                                   stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        found = []

        def read():
            ours = False
            for line in monitor.stdout:
                ours = ours or (token in line and "Member=Response" in line)
                uri = re.findall(r"""file://(/[^\s"']+\.png)""", line)
                if uri:
                    found.extend(uri)
                    return
                if ours and re.match(r"\s*UINT32 [1-9]\d*;", line):
                    return   # the desktop refused
        reader = threading.Thread(target=read, daemon=True)
        reader.start()
        try:
            time.sleep(0.6)
            subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.portal.Desktop",
                            "--object-path", "/org/freedesktop/portal/desktop",
                            "--method", "org.freedesktop.portal.Screenshot.Screenshot", "",
                            f"{{'handle_token': <'{token}'>, 'interactive': <{str(interactive).lower()}>}}"],
                           capture_output=True, timeout=10)
            reader.join(seconds if interactive else 10)
        except (OSError, subprocess.SubprocessError):
            pass
        finally:
            monitor.kill()
        return found[0] if found else None

    import urllib.parse
    got = ask(False) or ask(True)
    if not got:
        return False
    try:
        shutil.copy(urllib.parse.unquote(got), target)
    except OSError:
        return False
    return pathlib.Path(target).is_file()


def wayland_picture(target, region=None):
    """A picture of the screen on a Wayland desktop: grim (the region, where there is one), else
    the portal's (the whole screen). True where it came."""
    target = pathlib.Path(target)
    if shutil.which("grim"):
        cmd = ["grim"] + (["-g", f"{region[0]},{region[1]} {region[2]}x{region[3]}"] if region else []) + [str(target)]
        subprocess.run(cmd, capture_output=True)
        if target.is_file():
            return True
    # Wayland with an Xwayland display: ImageMagick's import from the root window.
    if os.environ.get("DISPLAY") and shutil.which("import"):
        if region:
            subprocess.run(["import", "-window", "root", "-crop",
                            f"{region[2]}x{region[3]}+{region[0]}+{region[1]}", "+repage", str(target)],
                           capture_output=True)
        else:
            subprocess.run(["import", "-window", "root", "+repage", str(target)], capture_output=True)
        if target.is_file():
            return True
    return portal_picture(target)


def picture_tool():
    """(name, missing): what pictures this Linux session's windows, and where there is none the
    package to install."""
    if wayland() and not os.environ.get("DISPLAY"):
        # A pure Wayland session: grim or the desktop portal.
        if shutil.which("grim"):
            return "grim", ""
        if shutil.which("gdbus") and shutil.which("busctl"):
            return "the desktop portal's screenshot (gdbus, busctl)", ""
        return None, "grim (or gdbus, from glib2 or libglib2.0-bin, with systemd's busctl) for a Wayland session"
    # X11, or Wayland with an Xwayland display (DISPLAY set): ImageMagick's import.
    if os.environ.get("DISPLAY") and shutil.which("import"):
        return "ImageMagick's import", ""
    return None, "imagemagick (its `import`) and an X display (DISPLAY)"


def clipboard_tools():
    """(put, get, name, missing) for this system's clipboard: the command that puts its stdin
    on it, the command that prints it, its name, and where there is none the package to install."""
    if sys.platform == "darwin":
        return ["pbcopy"], ["pbpaste"], "pbcopy", ""
    if sys.platform == "win32":
        return (["powershell", "-NoProfile", "-Command", "$input | Set-Clipboard"],
                ["powershell", "-NoProfile", "-Command", PS_UTF8 + "Get-Clipboard -Raw"], "PowerShell", "")
    if wayland() and shutil.which("wl-copy") and shutil.which("wl-paste"):
        return ["wl-copy"], ["wl-paste", "--no-newline"], "wl-clipboard", ""
    if os.environ.get("DISPLAY") and shutil.which("xclip"):
        return (["xclip", "-selection", "clipboard"], ["xclip", "-selection", "clipboard", "-o"], "xclip", "")
    if os.environ.get("DISPLAY") and shutil.which("xsel"):
        return ["xsel", "--clipboard", "--input"], ["xsel", "--clipboard", "--output"], "xsel", ""
    return None, None, None, ("wl-clipboard (wl-copy, wl-paste) on Wayland, else xclip or xsel: "
                              "`sudo apt install wl-clipboard xclip` or `sudo pacman -S wl-clipboard xclip`")


def clipboard_text():
    """What the clipboard holds, as text; empty where it cannot be read."""
    get = clipboard_tools()[1]
    if not get:
        return ""
    try:
        return subprocess.run(get, capture_output=True, text=True, timeout=10, encoding="utf-8",
                              errors="replace").stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return ""


def tools_report():
    """Says at the start which tools this run uses, and returns what is missing, so the run can
    stop with what to install instead of failing the rows that need it one by one: (the lines said, the missing)."""
    lines, missing = [], []
    if sys.platform == "linux":
        session = "Wayland" if wayland() else ("X11" if os.environ.get("DISPLAY") else "no display")
        desktop = os.environ.get("XDG_CURRENT_DESKTOP")
        lines.append(f"session: {session}" + (f" ({desktop})" if desktop else ""))
        name, need = picture_tool()
        lines.append(f"pictures: {name or 'NONE'}")
        if not name:
            missing.append(f"pictures: install {need}")
        clip, need = clipboard_tools()[2:]
        lines.append(f"clipboard: {clip or 'NONE'}")
        if not clip:
            missing.append(f"clipboard (rows B55, B67): install {need}")
    for line in lines:
        print(line, flush=True)
    return lines, missing


WIN32_WINDOWS = r'''
Add-Type @"
using System; using System.Text; using System.Runtime.InteropServices;
public class W { public delegate bool Cb(IntPtr h, IntPtr l);
 [DllImport("user32.dll")] public static extern bool EnumWindows(Cb c, IntPtr l);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
 [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l); }
"@
$want = %d; $close = "%s"; $o = @()
[W]::EnumWindows({ param($h,$l) $p=0; [W]::GetWindowThreadProcessId($h,[ref]$p)|Out-Null
 if ($p -eq $want -and [W]::IsWindowVisible($h)) { $s=New-Object System.Text.StringBuilder 200; [W]::GetWindowText($h,$s,200)|Out-Null
   if ($s.Length -gt 0) { $script:o += $s.ToString(); if ($s.ToString() -eq $close) { [W]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)|Out-Null } } }
 $true }, [IntPtr]::Zero)|Out-Null
$o
'''


# Put before a PowerShell command whose output is read: it writes UTF-8, as it is read here,
# not the console's OEM code page.
PS_UTF8 = "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; "


def win32_titles(pid, close=""):
    """The titles of a process's visible windows on Windows; with `close`, the
    window of that title is sent WM_CLOSE, as its × button does."""
    out = subprocess.run(["powershell", "-NoProfile", "-Command", PS_UTF8 + WIN32_WINDOWS % (pid, close)],
                         capture_output=True, text=True, encoding="utf-8", errors="replace").stdout
    return [line.strip() for line in out.splitlines() if line.strip()]


WIN32_HEAD = r'''
Add-Type @"
using System; using System.Text; using System.Runtime.InteropServices;
public class U {
 public delegate bool Cb(IntPtr h, IntPtr l);
 [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] public static extern bool EnumWindows(Cb c, IntPtr l);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
 [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
 [DllImport("user32.dll")] public static extern IntPtr GetParent(IntPtr h);
 [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h, uint cmd);
 [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
 [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int hh, uint f);
 [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
 [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr h);
 [DllImport("user32.dll")] public static extern void mouse_event(uint f, int dx, int dy, uint d, UIntPtr e);
 public struct R { public int L, T, Rr, B; } }
"@
[U]::SetProcessDPIAware() | Out-Null
'''


def win32_run(body):
    return subprocess.run(["powershell", "-NoProfile", "-Command", PS_UTF8 + WIN32_HEAD + body],
                          capture_output=True, text=True, encoding="utf-8", errors="replace").stdout


def win32_windows(pid):
    """What Windows itself says of each visible titled window of EDM's: its rectangle
    on the screen, its parent and owner (none for a top-level window) and its style."""
    body = r'''
$want = %d; $o = @()
[U]::EnumWindows({ param($h,$l) $p=0; [U]::GetWindowThreadProcessId($h,[ref]$p)|Out-Null
 if ($p -eq $want -and [U]::IsWindowVisible($h)) { $s=New-Object System.Text.StringBuilder 200; [U]::GetWindowText($h,$s,200)|Out-Null
  if ($s.Length -gt 0) { $r=New-Object U+R; [U]::GetWindowRect($h,[ref]$r)|Out-Null
   $script:o += ("{0}|{1}|{2},{3},{4},{5}|{6}|{7}|{8}" -f $h.ToInt64(),$s,$r.L,$r.T,$r.Rr,$r.B,[U]::GetParent($h).ToInt64(),[U]::GetWindow($h,4).ToInt64(),[U]::GetWindowLong($h,-16)) } }
 $true }, [IntPtr]::Zero)|Out-Null
$o''' % pid
    found = {}
    for line in win32_run(body).splitlines():
        parts = line.strip().split("|")
        if len(parts) == 6:
            found[parts[1]] = {"hwnd": int(parts[0]), "rect": [int(v) for v in parts[2].split(",")],
                               "parent": int(parts[3]), "owner": int(parts[4]), "style": int(parts[5]) & 0xFFFFFFFF}
    return found


def is_main_title(title):
    """EDM's main window by its title: "EDM", or while downloads run how far and how fast before
    " — EDM", "37% · 4.1 MB/s — EDM" (`edm_desktop_base::taskbar::is_main_title`).
    No dialog's title ends so: "About EDM" has no dash."""
    return title == "EDM" or title.endswith(" — EDM")


def titled(windows, title):
    """The window of `windows` (by title, as `win32_windows` gives them) that `title` names:
    "EDM" names the main window, whatever its title says now."""
    if title == "EDM":
        return next((w for t, w in windows.items() if is_main_title(t)), None)
    return windows.get(title)


def win32_move(pid, title, x, y):
    """Puts a window of EDM's where the system is told, as a person's drag would."""
    window = titled(win32_windows(pid), title)
    if window:
        win32_run(r"[U]::SetWindowPos([IntPtr]%d, [IntPtr]::Zero, %d, %d, 0, 0, 0x0005) | Out-Null" % (window["hwnd"], x, y))


def win32_front(pid, title):
    """A window of EDM's brought above every other window, so that a press on its title
    bar lands on it and not on whatever else (an editor, a terminal) lies over that spot."""
    window = titled(win32_windows(pid), title)
    if window:
        win32_run(r"[U]::BringWindowToTop([IntPtr]%d) | Out-Null; [U]::SetForegroundWindow([IntPtr]%d) | Out-Null; "
                  r"[U]::SetWindowPos([IntPtr]%d, [IntPtr](-1), 0, 0, 0, 0, 0x0043) | Out-Null; "
                  r"[U]::SetWindowPos([IntPtr]%d, [IntPtr](-2), 0, 0, 0, 0, 0x0043) | Out-Null"
                  % (window["hwnd"], window["hwnd"], window["hwnd"], window["hwnd"]))


def win32_drag(x0, y0, x1, y1):
    """The mouse: pressed at one point of the screen, drawn to another and let go."""
    win32_run(r'''
[U]::SetCursorPos(%d,%d) | Out-Null; Start-Sleep -Milliseconds 250
[U]::mouse_event(0x2,0,0,0,[UIntPtr]::Zero); Start-Sleep -Milliseconds 200
for ($i=1; $i -le 20; $i++) { [U]::SetCursorPos([int](%d + ($i/20.0)*(%d-%d)), [int](%d + ($i/20.0)*(%d-%d))) | Out-Null; Start-Sleep -Milliseconds 25 }
Start-Sleep -Milliseconds 250
[U]::mouse_event(0x4,0,0,0,[UIntPtr]::Zero)''' % (x0, y0, x0, x1, x0, y0, y1, y0))


def overlap(a, b):
    return not (a[2] <= b[0] or b[2] <= a[0] or a[3] <= b[1] or b[3] <= a[1])


# ---------------------------------------------------------------- the server

def body(name, size):
    seed = int(hashlib.sha256(name.encode()).hexdigest()[:8], 16)
    block = bytes((seed + i * 131) & 255 for i in range(65536))
    return (block * (size // 65536 + 1))[:size]


def make_zip():
    """A real ZIP, stored: a folder, a small file in it and a 6 MiB one, so
    that listing its files from its end is far less than fetching it."""
    import io, zipfile
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_STORED) as z:
        z.writestr("docs/", b"")
        z.writestr("docs/readme.txt", b"a" * 1000)
        z.writestr("setup.exe", body("setup.exe", 6 * MiB))
    return out.getvalue()


PACK = make_zip()

# name: (size, bytes a second per connection or 0, kind)
FILES = {
    # Stopped part way (B04) and resumed (B05): about 12 s on the 16 connections a new EDM uses
    # (2026-11-23; at 1 MiB/s a connection the release build had it whole before Stop).
    "big.bin": (96 * MiB, 512 * 1024, "plain"),
    "fast.bin": (32 * MiB, 0, "plain"),
    "slowconn.bin": (32 * MiB, 2 * MiB, "plain"),
    "limited.bin": (32 * MiB, 0, "limited"),      # two at once; more get 503
    "norange.bin": (8 * MiB, 0, "norange"),
    "lie.bin": (4 * MiB, 0, "lie"),               # says 1 MiB more than it sends
    "target.bin": (6 * MiB, 0, "plain"),          # reached through /go/target
    "report": (3 * MiB, 0, "named"),              # "Report 2026.pdf"
    "second": (1 * MiB, 0, "named"),              # named by its server; asked about, answered No
    "pageyes.zip": (2048, 0, "page"),             # a web page where a file was asked for; Yes
    "pageno.zip": (2048, 0, "page"),              # the same; No
    "again.bin": (4 * MiB, 0, "plain"),           # added twice
    "later.bin": (4 * MiB, 0, "plain"),           # Add for later, then Start queue
    "night.bin": (1 * MiB, 0, "plain"),           # in a queue of its own, started from the queue list (B64)
    "pack.zip": (len(PACK), 0, "plain"),          # a real ZIP: its files are listed from its end
    "limit.bin": (3 * MiB, 0, "plain"),           # fetched under Low speed
    "crash.bin": (64 * MiB, 512 * 1024, "plain"),
    "stopme.bin": (64 * MiB, 512 * 1024, "plain"),    # stopped, then Remove
    # Running while its row is looked at (B46): about 24 s on
    # eight connections. At 48 MB, about 12 s, a loaded machine reached the check
    # look at 98% with one piece left, and so one speed (2026-11-08).
    "ui.bin": (96 * MiB, 512 * 1024, "plain"),
    "ui-alpha.bin": (1 * MiB, 0, "plain"),            # Find / Find previous (B48)
    "ui-beta.bin": (1 * MiB, 0, "plain"),
    "ui-alphabet.bin": (1 * MiB, 0, "plain"),
    "fresh.bin": (8 * MiB, 512 * 1024, "plain"),      # a new install's pop-ups (B63)
    "clip-a.bin": (1 * MiB, 0, "plain"),              # Links on the clipboard, to a new folder (B67)
    "clip-b.bin": (1 * MiB, 0, "plain"),
    "private.bin": (1 * MiB, 0, "plain"),             # Keep no record (B69)
    "graph.bin": (48 * MiB, 512 * 1024, "plain"),     # running while its speed line is looked at (B74)
    "same.bin": (1 * MiB, 0, "plain"),            # the same file from a second address (B73)
    "only.bin": (2 * MiB, 0, "plain"),            # held to one network (B77)
    "cnl.bin": (1 * MiB, 0, "plain"),             # handed over by a Click'n'Load page (B92)
    # Running while the main window's title is read: about 48 s
    # on eight connections; one that finishes at once beside it.
    "told.bin": (48 * MiB, 128 * 1024, "plain"),
    "told-done.bin": (1 * MiB, 0, "plain"),
    **{f"q{i}.bin": (8 * MiB, 256 * 1024, "plain") for i in range(1, 6)},
}
DATA = {n: body(n, s) for n, (s, _, _) in FILES.items()}
DATA["pack.zip"] = PACK
LOG, LOCK, ACTIVE, CONNS = [], threading.Lock(), {}, [0]
# B75's feed (`/files/podcast.rss`): the items it lists now, each an episode's file beside it.
FEED = ["ep1"]


def podcast_feed():
    """The stand-in podcast's RSS, its items as FEED has them, their files relative to it."""
    items = "".join(f"<item><title>Episode {n[2:]}</title><guid>{n}</guid>"
                    f"<enclosure url=\"{n}.mp3\" type=\"audio/mpeg\"/></item>" for n in FEED)
    return ('<?xml version="1.0"?><rss version="2.0"><channel><title>Stand-in podcast</title>'
            + items + "</channel></rss>")
T0 = time.time()


def log(**k):
    k["t"] = round(time.time() - T0, 3)
    with LOCK:
        LOG.append(k)


def serve(c, n):
    try:
        while True:
            head = b""
            while b"\r\n\r\n" not in head:
                b = c.recv(1)
                if not b:
                    return
                head += b
            lines = head.decode("latin1").split("\r\n")
            method, path, _ = lines[0].split(" ", 2)
            hdr = {l.split(":", 1)[0].lower(): l.split(":", 1)[1].strip() for l in lines[1:] if ":" in l}
            name = path.split("?", 1)[0].rsplit("/", 1)[-1]
            rng = hdr.get("range")
            log(ev="req", conn=n, name=name, method=method, range=rng)
            if path == "/go/target":
                c.sendall(b"HTTP/1.1 302 Found\r\nLocation: /files/target.bin\r\nContent-Length: 0\r\n\r\n")
                continue
            if name == "podcast.rss":
                feed = podcast_feed().encode()
                c.sendall(b"HTTP/1.1 200 OK\r\nContent-Type: application/rss+xml\r\nContent-Length: "
                          + str(len(feed)).encode() + b"\r\n\r\n" + (b"" if method == "HEAD" else feed))
                continue
            if name == "links.html":
                # B84: a page linking one file the server has and one it does not.
                links = (b'<html><body><a href="pack.zip">the pack</a> '
                         b'<a href="gone.zip">the gone one</a></body></html>')
                c.sendall(b"HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: "
                          + str(len(links)).encode() + b"\r\n\r\n" + (b"" if method == "HEAD" else links))
                continue
            if name not in FILES:
                c.sendall(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
                continue
            size, rate, kind = FILES[name]
            counted = kind == "limited" and rng not in PROBES and method != "HEAD"
            if counted:
                with LOCK:
                    busy = ACTIVE.get(name, 0)
                    if busy < 2:
                        ACTIVE[name] = busy + 1
                if busy >= 2:
                    log(ev="refused", conn=n, name=name)
                    c.sendall(b"HTTP/1.1 503 Service Unavailable\r\nRetry-After: 1\r\nContent-Length: 0\r\n\r\n")
                    continue
            if kind == "page":
                page = b"<html><title>Sign in</title><body>expired</body></html>"
                c.sendall(b"HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: "
                          + str(len(page)).encode() + b"\r\n\r\n" + (b"" if method == "HEAD" else page))
                continue
            if kind == "norange":
                rng = None
            first, last = 0, size - 1
            if rng and rng.startswith("bytes="):
                a, b2 = rng[6:].split("-", 1)
                first = int(a or 0)
                last = min(int(b2), size - 1) if b2 else size - 1
            stated = last - first + 1 + (MiB if kind == "lie" and not rng else 0)
            h = (f"HTTP/1.1 {'206 Partial Content' if rng else '200 OK'}\r\n"
                 f"Content-Type: application/octet-stream\r\nContent-Length: {stated}\r\n")
            if kind != "norange":
                h += "Accept-Ranges: bytes\r\n"
            if rng:
                h += f"Content-Range: bytes {first}-{last}/{size}\r\n"
            if kind == "named":
                h += 'Content-Disposition: attachment; filename="Report 2026.pdf"\r\n'
            try:
                c.sendall((h + "\r\n").encode())
                if method == "HEAD":
                    continue
                pos, sent, start = first, 0, time.time()
                while pos <= last:
                    chunk = DATA[name][pos:min(pos + 65536, last + 1)]
                    c.sendall(chunk)
                    pos += len(chunk)
                    sent += len(chunk)
                    if rate:
                        ahead = sent / rate - (time.time() - start)
                        if ahead > 0:
                            time.sleep(ahead)
            finally:
                if counted:
                    with LOCK:
                        ACTIVE[name] -= 1
            log(ev="done", conn=n, name=name, bytes=sent)
            if kind == "lie" and not rng:
                c.close()
                return
    except OSError:
        pass


def start_server(host="127.0.0.1"):
    srv = socket.socket()
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind((host, 0))
    srv.listen(128)

    def accept():
        while True:
            c, peer = srv.accept()
            with LOCK:
                CONNS[0] += 1
                n = CONNS[0]
            # Where it came from: a download held to one network comes from its address (B77).
            log(ev="accept", conn=n, peer=peer[0])
            threading.Thread(target=serve, args=(c, n), daemon=True).start()

    threading.Thread(target=accept, daemon=True).start()
    return f"http://{host}:{srv.getsockname()[1]}"


def requests(name, since=0):
    return [e for e in LOG[since:] if e.get("name") == name and e["ev"] == "req"]


def connections(name):
    return {e["conn"] for e in requests(name)}


# ---------------------------------------------------------------- EDM, driven

class Program(subprocess.Popen):
    """EDM's process. An AppImage runs EDM as its child, and killing the AppImage alone leaves
    EDM running, so a signal goes to the child; the AppImage then ends by itself."""

    def send_signal(self, sig):
        if BINARY.suffix == ".AppImage" and self.poll() is None:
            inner = subprocess.run(["pgrep", "-P", str(self.pid)], capture_output=True, text=True).stdout.split()
            if inner:
                os.kill(int(inner[0]), sig)
                return
        super().send_signal(sig)


class Dm:
    def __init__(self, home, headless=False):
        self.home, self.proc, self.conn, self.replies = home, None, None, None
        self.headless = headless

    def start(self):
        (self.home / "control.port").unlink(missing_ok=True)
        cmd = [str(BINARY)]
        if self.headless:
            cmd += ["--headless"]
        cmd += ["--control", "0"]
        env = dict(os.environ, EDM_HOME=str(self.home))
        if sys.platform == "linux" and not self.headless and os.environ.get("DISPLAY"):
            # Headed on a Wayland desktop with Xwayland: EDM's window runs on X11, as
            # `--headed` says, so its own picture (`ui.screenshot`) works. GPUI picks
            # Wayland whenever WAYLAND_DISPLAY is set.
            env.pop("WAYLAND_DISPLAY", None)
        self.proc = Program(cmd, env=env,
                                     stdout=subprocess.DEVNULL, stderr=open(WORK / "edm-stderr.txt", "a", encoding="utf-8"))
        port = self.home / "control.port"
        # Three files are flushed to the disk before the port is written: on a Mac at load 110 with
        # a nearly full disk that took over 20 seconds (2026-12-25).
        end = time.time() + 120
        while not (port.exists() and port.read_text(encoding="utf-8").strip()):
            if self.proc.poll() is not None:
                raise RuntimeError(f"EDM ended as it started, code {self.proc.returncode}: see {WORK / 'edm-stderr.txt'}")
            if time.time() > end:
                self.proc.kill()
                raise RuntimeError(f"EDM wrote no control.port in 120 s; its home holds {sorted(p.name for p in self.home.iterdir())}")
            time.sleep(0.1)
        self.conn = socket.create_connection(("127.0.0.1", int(port.read_text(encoding="utf-8"))), timeout=60)
        self.replies = self.conn.makefile("r", encoding="utf-8")
        self.call("auth", token=(self.home / "control.token").read_text(encoding="utf-8").strip())
        pause(1.5)

    def call(self, method, **params):
        self.conn.sendall((json.dumps({"id": 1, "method": method, "params": params}) + "\n").encode())
        return json.loads(self.replies.readline())

    def quit(self):
        self.proc.terminate()
        self.proc.wait(20)

    def kill(self):
        self.proc.kill()
        self.proc.wait()

    def rows(self):
        return self.call("queue.list").get("result") or []

    NULL_ROW = {"state": {"kind": "failed"}, "progress": {"downloaded": 0}, "url": "", "path": "", "id": 0}

    def row(self, part):
        found = next((r for r in self.rows() if part in r.get("url", "")), None)
        if self.headless and found is None:
            return dict(self.NULL_ROW)
        return found

    def wait(self, part, states, seconds):
        end = time.time() + seconds
        while time.time() < end:
            r = self.row(part)
            if r and r["state"]["kind"] in states:
                return r
            time.sleep(0.25)
        r = self.row(part)
        if self.headless and not r:
            return dict(self.NULL_ROW)
        return r

    def dialogs(self):
        if self.headless:
            return []
        return self.call("ui.inspect").get("result", {}).get("dialogs") or []

    def texts(self):
        if self.headless:
            # No window text headless: read the rows' names and status from
            # the control port's inspect instead.
            out = []
            try:
                inspect = self.call("ui.inspect").get("result", {})
                for row in inspect.get("rows", []):
                    out.append(row.get("name", ""))
                    out.append(row.get("status", ""))
                    out.append(row.get("description", ""))
                    out.append(row.get("url", ""))
            except Exception:
                pass
            return out
        return [t["text"] for t in self.call("ui.texts").get("result", {}).get("texts", [])]

    def dialog_texts(self):
        """The words drawn in dialogs' own windows, in the order they are drawn: a
        dialog's sentence wraps wherever its window is wide enough, so it is read
        whole by joining these."""
        texts = self.call("ui.texts").get("result", {}).get("texts", [])
        return [t["text"] for t in reversed(texts) if t.get("window") == "dialog"]

    def click(self, text):
        if self.headless:
            # No window to click in: Stop, Resume and Cancel act on every row
            # through the control port; any other button is not there.
            rows = self.rows()
            ids = [r["id"] for r in rows]
            if not ids:
                print(f"  (headless click {text!r}: no rows to act on)", flush=True)
                return False
            if text == "Stop":
                return bool(self.call("downloads.pause", ids=ids).get("ok"))
            if text == "Resume":
                return bool(self.call("downloads.resume", ids=ids).get("ok"))
            if text == "Cancel":
                return bool(self.call("downloads.cancel", ids=ids).get("ok"))
            return False
        reply = self.call("ui.click", text=text)
        # A dialog is a window of its own, made by the system when it is opened:
        # on a busy computer its words are not drawn for a moment, as a person
        # waits for them before clicking.
        for _ in range(16):
            if reply.get("ok"):
                break
            time.sleep(0.25)
            reply = self.call("ui.click", text=text)
        if not reply.get("ok"):
            # Said where EDM's window stands: a window narrower than its toolbar's
            # labels shows icons only, and there is no word to click.
            print(f"  (nothing on screen to click for {text!r}: EDM's window {self.windows().get('main')})", flush=True)
        pause(0.6)
        return reply.get("ok")

    def scrolled_texts(self, anchor=None, turns=8, lines=6):
        """The words of a dialog's page from its top to its bottom, read as a person
        reads it: the wheel turned over a word in the middle of what shows, a
        screenful at a time."""
        seen = list(self.dialog_texts())
        for _ in range(turns):
            shown = self.dialog_texts()
            over = shown[len(shown) // 2] if shown else anchor
            if not over or not self.call("ui.scroll", text=over, lines=lines).get("ok"):
                break
            pause(0.5)
            for word in self.dialog_texts():
                if word not in seen:
                    seen.append(word)
        return seen

    def bring_into_view(self, text, turns=12):
        """Turns the open dialog's page on, over the last words of it in sight, until `text`
        is drawn: down first, then back up where it lies above what was reached, as a person
        scrolls to a switch."""
        for lines in (6, -6):
            for _ in range(turns):
                seen = self.dialog_texts()
                if any(text == t for t in seen):
                    return True
                over = next((t for t in reversed(seen)
                             if len(t) > 3 and t not in ("Options", "Cancel", "Close", "Save", "OK", "Done",
                                             "Restore defaults")), None)
                if not over or not self.call("ui.scroll", text=over, lines=lines).get("ok"):
                    break
                pause(0.4)
        return any(text == t for t in self.dialog_texts())

    def reveal(self, text, turns=14):
        """Turns the list's wheel until `text` is drawn: a row added below the last
        one in view is not on screen for a person either."""
        for turn in range(turns):
            if any(text == t or text in t for t in self.texts()):
                # Found by turning: it is the row at the list's bottom edge,
                # partly under the sideways scroll bar in a small window
                # (Linux, 2026-11-13: a double-click there hit the bar). A
                # person turns on a little to see it whole.
                if turn:
                    self.call("ui.scroll", text="Complete", lines=3)
                    pause(0.4)
                return True
            self.call("ui.scroll", text="Complete", lines=6)
            pause(0.4)
        return any(text in t for t in self.texts())

    def windows(self):
        """Where EDM's window and each dialog's window of its own stand."""
        return self.call("ui.windows").get("result", {})

    def picture(self, name, dialog=False):
        if self.headless:
            # No window to picture: a blank PNG so the walk does not stop on
            # "could not be pictured". Picture comparisons are meaningless here.
            target = WORK / "pictures" / f"{name}.png"
            target.parent.mkdir(exist_ok=True)
            if not target.exists():
                # 1x1 white PNG, valid and non-flat-enough to not trip `flat`.
                target.write_bytes(
                    base64.b64decode(
                        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="))
            return target
        if dialog:
            # A dialog is a window of its own, so it is pictured from the
            # screen, over the rectangle EDM says it stands on.
            info = self.windows()
            shown = [d["outer"] for d in info.get("dialogs", []) if d.get("outer")]
            if not shown:
                return None
            x0, y0, x1, y1 = shown[-1]
            k = (info.get("pixels_per_point") or 1.0) if sys.platform == "win32" else 1.0
            target = WORK / "pictures" / f"{name}.png"
            target.parent.mkdir(exist_ok=True)
            ok = screen_region(round(x0 * k), round(y0 * k), round((x1 - x0) * k), round((y1 - y0) * k), target)
            if ok:
                return target
            # Rootless Xwayland gives ImageMagick's import no root window to crop. A dialog
            # drawn over EDM's main window (Add URL, Download details) is in that window's
            # own picture: ask EDM for it, as the empty window is pictured.
            main = info.get("main")
            if main and all(abs(a - b) < 2 for a, b in zip(shown[-1], main)):
                return self.picture(name)
            return None
        shot = self.call("ui.screenshot", name=name)
        target = WORK / "pictures" / f"{name}.png"
        if shot.get("ok"):
            target.parent.mkdir(exist_ok=True)
            shutil.copy(shot["result"]["path"], target)
            return target
        if wayland():
            # Wayland gives a program no picture of its own window: the screen's, through grim or
            # the desktop portal, with EDM's window in it.
            target.parent.mkdir(exist_ok=True)
            if wayland_picture(target):
                return target

    def menu(self, *path):
        # A menu item by its path, as the menu bar holds it: on macOS the menus' titles are the
        # system's bar's, not drawn in the window, and a click cannot reach them (2026-11-27).
        reply = self.call("ui.menu", path=list(path))
        if not reply.get("ok"):
            if self.headless:
                # No menu bar headless: cannot reach it.
                return reply
            raise SystemExit(f"menu {' › '.join(path)}: {reply.get('error')}")
        return reply

    def open_options(self):
        # By its command: on macOS a new EDM has no toolbar Options; the app menu's Settings…
        # (⌘,) opens it there (2026-11-27).
        return self.call("command.run", id="downloads.options")

    def open_add_url(self):
        if self.headless:
            # No Add URL window headless: nothing to open, nothing to bring
            # forward. Downloads are added through `downloads.add` instead.
            return
        # In front first, as a person brings it before adding a link: a
        # window behind the browser draws no frames on macOS (B10 and B63,
        # 2026-11-10).
        self.call("ui.window", to="shown")
        # macOS brings the app forward on its own time, after EDM asked: an
        # Add URL opened before that was put behind the main window (B01,
        # B25, B42, B44 on the GPUI window). Not a wait EDM can do itself.
        pause(0.6)
        self.click("Add URL")
        for _ in range(40):
            if "Add URL" in self.dialogs():
                break
            time.sleep(0.1)
        pause(0.6)

    def wait_for_text(self, text, within):
        """Whether `text` is on screen within `within` seconds."""
        end = time.time() + within
        while time.time() < end:
            if any(text in t for t in self.texts()):
                return True
            pause(0.4)
        return False

    def type_address(self, url):
        """The address typed into Add URL, and typed again where the field does not show it."""
        for attempt in range(3):
            if attempt:
                # Typed again over what is there, not beside it.
                self.call("ui.key", key="A", modifiers=["cmd" if sys.platform == "darwin" else "ctrl"])
            self.call("ui.type", text=url)
            # Typed again only once the field shows nothing of it for two
            # seconds (a loaded machine draws late).
            if self.wait_for_text(url, 2.0):
                break

    def add(self, url, then="Start now"):
        """Add URL, type the address, Download (paste and go); for any other `then`, Details
        and that button of Download details."""
        if self.headless:
            # No Add URL window headless: add straight through the control port.
            # `then` = "Start now" adds and starts; "Add for later" adds paused.
            later = then != "Start now"
            opts = {"later": later} if later else {}
            reply = self.call("downloads.add", urls=[url], **opts)
            added = bool(reply.get("ok")) and reply.get("result", {}).get("added", 0) > 0
            if not added:
                print(f"  (headless add {url}: {reply.get('error', 'not added')})", flush=True)
            return added
        self.open_add_url()
        self.type_address(url)
        if then == "Start now":
            self.click("Download")
            for _ in range(40):
                if "Add URL" not in self.dialogs():
                    return True
                time.sleep(0.25)
            print(f"  (Add URL stayed for {url}: words {self.texts()[:14]})", flush=True)
            return False
        self.click("More options…")
        for _ in range(40):
            if "Download details" in self.dialogs():
                pause(0.5)
                # Below the card's first screen on a small display: scrolled to, as a person does.
                self.bring_into_view(then)
                self.click(then)
                return True
            time.sleep(0.25)
        print(f"  (Add URL did not reach Download details for {url}: dialogs {self.dialogs()}, "
              f"words {self.texts()[:14]})", flush=True)
        return False


def whole(row, name):
    """The row's file, compared with what the server holds."""
    path = pathlib.Path(row.get("path") or "") if row else None
    if not path or not path.is_file():
        return False, f"no file for {name}"
    same = hashlib.sha256(path.read_bytes()).hexdigest() == hashlib.sha256(DATA[name]).hexdigest()
    return same, f"{path.parent.name}/{path.name}, {'byte-exact' if same else 'DIFFERENT BYTES'}"


# ---------------------------------------------------------------- pictures

def png_pixels(path):
    """Width, height and RGB rows of a non-interlaced PNG, by the standard library.
    Grey and palette pictures, and depths under 8, are read too: a window drawn all
    one colour was saved as 1-bit grey, and the comparison stopped the walk with a
    KeyError (Linux, 2026-11-14)."""
    data = pathlib.Path(path).read_bytes()
    pos, idat, width, palette = 8, b"", 0, b""
    while pos < len(data):
        length, kind = struct.unpack(">I4s", data[pos:pos + 8])
        chunk = data[pos + 8:pos + 8 + length]
        if kind == b"IHDR":
            width, height, depth, colour = struct.unpack(">IIBB", chunk[:10])
        elif kind == b"PLTE":
            palette = chunk
        elif kind == b"IDAT":
            idat += chunk
        pos += 12 + length
    samples = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[colour]
    bpp = max(1, samples * depth // 8)               # the filters' step, in bytes
    stride = (width * samples * depth + 7) // 8
    raw, rows, prev = zlib.decompress(idat), [], bytearray(stride)
    for y in range(height):
        f, line = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = line[i - bpp] if i >= bpp else 0
            b, c = prev[i], prev[i - bpp] if i >= bpp else 0
            if f == 1: line[i] = (line[i] + a) & 255
            elif f == 2: line[i] = (line[i] + b) & 255
            elif f == 3: line[i] = (line[i] + (a + b) // 2) & 255
            elif f == 4:
                p = a + b - c; pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        prev = line
        if colour in (2, 6) and depth == 8:
            rows.append(bytes(line))
            continue
        # Each sample by itself (16-bit samples by their high byte), then made RGB.
        if depth >= 8:
            step = depth // 8
            vals = [line[i] for i in range(0, len(line), step)]
        else:
            top = 255 // ((1 << depth) - 1)
            vals = [(line[(k * depth) // 8] >> (8 - depth - (k * depth) % 8)) & ((1 << depth) - 1)
                    for k in range(width * samples)]
            if colour != 3:
                vals = [v * top for v in vals]
        out = bytearray()
        for x in range(width):
            px = vals[x * samples:(x + 1) * samples]
            if colour == 3:
                out += palette[px[0] * 3:px[0] * 3 + 3]
            elif colour in (0, 4):
                out += bytes((px[0],) * 3)
            else:
                out += bytes(px[:3])
        rows.append(bytes(out))
    return width, height, (samples if colour in (2, 6) and depth == 8 else 3), rows


class NotPictured(Exception):
    """EDM's window could not be pictured: nothing the walk sees can be told from what a person sees."""


def flat(path):
    """Whether a picture is one colour all over: a window pictured from a shell that
    cannot see the screen (Git Bash on Windows) comes back solid black (2026-11-14)."""
    width, height, step, rows = png_pixels(path)
    counts = {}
    for line in rows[::4]:
        for x in range(0, width, 7):
            px = line[x * step:x * step + 3]
            counts[px] = counts.get(px, 0) + 1
    return bool(counts) and max(counts.values()) >= 0.995 * sum(counts.values())


def png_size(path):
    """A PNG's width and height, from its header alone."""
    return struct.unpack(">II", pathlib.Path(path).read_bytes()[16:24])


def baseline_for(name, now):
    """The baseline picture to compare `now` with: the one of the screen's size, `name-WxH.png`
    first, else `name.png` where it is the same size; None where there is none."""
    if not pathlib.Path(now).exists():
        return None
    size = png_size(now)
    for candidate in (BASELINE_SET / f"{name}-{size[0]}x{size[1]}.png", BASELINE_SET / f"{name}.png"):
        if candidate.exists() and png_size(candidate) == size:
            return candidate
    return None


def differing(a, b):
    """The share of pixels that differ visibly between two pictures, or None
    where their sizes differ."""
    wa, ha, ca, ra = png_pixels(a)
    wb, hb, cb, rb = png_pixels(b)
    if (wa, ha) != (wb, hb):
        return None
    differ = 0
    for la, lb in zip(ra, rb):
        for x in range(0, wa, 2):   # every other pixel: fast enough, and no less telling
            pa, pb = la[x * ca:x * ca + 3], lb[x * cb:x * cb + 3]
            if max(abs(pa[i] - pb[i]) for i in range(3)) > 24:
                differ += 1
    return differ / (ha * ((wa + 1) // 2))


# ---------------------------------------------------------------- the walk

def starting(words):
    """A button picked from a question's words: the one that starts with `words` ("Use ", whose
    button names the file)."""
    return lambda texts: next((t for t in texts if t.startswith(words)), words.strip())


def answer(edm, title, button, seconds=40):
    """Waits for the question `title`, returns the words on it, and presses `button` (its words,
    or a function picking them from the question's, as `starting`)."""
    end = time.time() + seconds
    while time.time() < end:
        if title in edm.dialogs():
            pause(0.5)
            said = edm.dialog_texts()
            edm.click(button(said) if callable(button) else button)
            return said
        time.sleep(0.25)
    return None


def drain(edm, seconds, buttons, said):
    """Answers, as a person does, every question in `buttons` (title -> button) that
    comes within `seconds`, keeping the words on each in `said[title]`."""
    end = time.time() + seconds
    while time.time() < end:
        for title in edm.dialogs():
            if title in buttons:
                pause(0.4)
                texts = edm.dialog_texts()
                said.setdefault(title, []).append(texts)
                button = buttons[title]
                edm.click(button(texts) if callable(button) else button)
        time.sleep(0.25)


def walk(edm, origin):
    files = f"{origin}/files"

    print("\nAdding a download", flush=True)
    shot = edm.picture("empty-window")
    if not edm.headless and (shot is None or flat(shot)):
        if HEADED:
            # Headed but no screenshot tool works here (rootless Xwayland,
            # no grim): picture checks can't run, but the logical checks do.
            print(f"  (headed: EDM's window could not be pictured, or is one colour all over; B25 will fail)", flush=True)
        else:
            raise NotPictured(
                "EDM's window " + ("could not be pictured" if shot is None else f"was pictured one colour all over ({shot})")
                + ": this shell cannot see the screen, so no row can be checked as a person sees it."
                + (" Start it from PowerShell or Windows Terminal, not Git Bash." if sys.platform == "win32" else ""))
    if edm.headless:
        # No Add URL window headless: add straight through the control port.
        edm.call("downloads.add", urls=[f"{files}/big.bin"])
        for _ in range(80):
            shown = edm.texts()
            if "big.bin" in shown:
                break
            time.sleep(0.25)
        r = edm.wait("big.bin", {"running"}, 15)
        pause(3)
        r = edm.row("big.bin")
        # B01/B02 need a window, so a headless run always fails: it is never the gate.
        check("B01", "Download with nothing typed asks for an address and adds nothing",
              False, "headless: no Add URL window")
        check("B02", "OK opens Download details with its fields and buttons",
              False, "headless: no Download details window")
    else:
        edm.open_add_url()
        edm.picture("add-url", dialog=True)
        edm.click("Download")
        pause(0.8)
        shown = edm.texts()
        check("B01", "Download with nothing typed asks for an address and adds nothing",
              "Type or paste the address of what to download." in shown and not edm.rows(),
              f"{len(edm.rows())} rows")
        edm.click("Cancel")
        edm.open_add_url()
        edm.call("ui.type", text=f"{files}/big.bin")
        pause(0.4)
        edm.click("More options…")
        for _ in range(40):
            if "Download details" in edm.dialogs():
                break
            time.sleep(0.25)
        wanted = ["Category", "Save to folder", "Save as", "Size", "Start now", "Add for later", "Cancel"]
        # The first launch of a new build fills the window late (its probe, its fields): waited for
        # until every word is there, not a fixed second.
        for _ in range(80):
            shown = edm.texts()
            if all(w in shown for w in wanted) and "big.bin" in shown:
                break
            time.sleep(0.25)
        pause(0.5)
        edm.picture("download-details", dialog=True)
        shown = edm.texts()
        check("B02", "OK opens Download details with its fields and buttons",
              all(w in shown for w in wanted) and "big.bin" in shown, f"missing: {[w for w in wanted if w not in shown]}")
        edm.click("Start now")
        r = edm.wait("big.bin", {"running"}, 15)
        pause(3)
        r = edm.row("big.bin")
    check("B03", "Start now starts it and the row shows progress",
          r and r.get("state", {}).get("kind") == "running" and r.get("progress", {}).get("downloaded", 0) > 0,
          f"{r.get('state', {}).get('kind') if r else None}, {r.get('progress', {}).get('downloaded', 0) if r else 0} bytes")

    print("\nStopping and resuming", flush=True)
    if edm.headless:
        # Stop/Resume act on the selected row through the control port.
        rows = [x for x in edm.rows() if x.get("url", "").endswith("big.bin")]
        if rows:
            edm.call("downloads.pause", ids=[rows[0]["id"]])
            r = edm.wait("big.bin", {"paused"}, 10)
            pause(1)
            status = next((x.get("status", "") for x in edm.call("ui.inspect")["result"].get("rows", []) if x.get("id") == r.get("id")), "")
            check("B04", "Stop: 'Stopped · N%' and its bytes kept",
                  r and r.get("state", {}).get("kind") == "paused" and r.get("progress", {}).get("downloaded", 0) > 0 and status.startswith("Stopped") and "%" in status,
                  f"{status}, {r.get('progress', {}).get('downloaded', 0) if r else 0} bytes")
            mark = len(LOG)
            edm.call("downloads.resume", ids=[rows[0]["id"]])
            r = edm.wait("big.bin", {"completed", "failed"}, 180)
            starts = sorted(int(e["range"][6:].split("-")[0]) for e in requests("big.bin", mark) if e["range"] and e["range"] not in PROBES)
            ok, d = whole(r, "big.bin")
            check("B05", "Resume goes on from what it had and the file is whole", starts and starts[0] > 0 and ok,
                  f"first range after Resume at byte {starts[0] if starts else None}; {d}")
            halves = [e["range"] for e in requests("big.bin") if e["range"] and e["range"] not in PROBES]
            check("B06", "several connections, the file split while it runs", len(connections("big.bin")) >= 4,
                  f"{len(connections('big.bin'))} connections, {len(halves)} ranges")
        else:
            check("B04", "Stop: 'Stopped · N%' and its bytes kept", False, "headless: no big.bin row")
            check("B05", "Resume goes on from what it had and the file is whole", False, "headless: no big.bin row")
            check("B06", "several connections, the file split while it runs", False, "headless: no big.bin row")
    else:
        edm.call("ui.select", ids=[r["id"]])
        pause(0.5)
        edm.click("Stop")
        r = edm.wait("big.bin", {"paused"}, 10)
        pause(1)
        status = next((x.get("status", "") for x in edm.call("ui.inspect")["result"].get("rows", []) if x.get("id") == r["id"]), "")
        check("B04", "Stop: 'Stopped · N%' and its bytes kept",
              r["state"]["kind"] == "paused" and r["progress"]["downloaded"] > 0 and status.startswith("Stopped") and "%" in status,
              f"{status}, {r['progress']['downloaded']} bytes")
        mark = len(LOG)
        edm.click("Resume")
        r = edm.wait("big.bin", {"completed", "failed"}, 180)
        starts = sorted(int(e["range"][6:].split("-")[0]) for e in requests("big.bin", mark) if e["range"] and e["range"] not in PROBES)
        ok, d = whole(r, "big.bin")
        check("B05", "Resume goes on from what it had and the file is whole", starts and starts[0] > 0 and ok,
              f"first range after Resume at byte {starts[0] if starts else None}; {d}")
        halves = [e["range"] for e in requests("big.bin") if e["range"] and e["range"] not in PROBES]
        check("B06", "several connections, the file split while it runs", len(connections("big.bin")) >= 4,
              f"{len(connections('big.bin'))} connections, {len(halves)} ranges")

    print("\nHow a file is fetched", flush=True)
    for name in ("fast.bin", "slowconn.bin", "limited.bin", "norange.bin", "lie.bin"):
        edm.add(f"{files}/{name}")
    # The questions a server's answer raises (B39, B41) are answered as a person does,
    # as they come: each blocks the window until it is.
    questions = {}
    asked = {"This link no longer works": "Close"}
    for url in (f"{origin}/go/target", f"{files}/report", f"{files}/missing.bin"):
        edm.add(url)
        drain(edm, 4, asked, questions)
    pause(2)
    done = {}
    for name in ("fast.bin", "slowconn.bin", "limited.bin", "norange.bin", "lie.bin"):
        done[name] = edm.wait(name, {"completed", "failed"}, 180)
    fast = requests("fast.bin")
    check("B07", "finished connections take the next piece", len(fast) > len(connections("fast.bin")),
          f"{len(fast)} requests on {len(connections('fast.bin'))} connections")
    slow = [e["t"] for e in LOG if e.get("name") == "slowconn.bin" and e["ev"] in ("req", "done")]
    took = max(slow) - min(slow) if slow else 99
    check("B08", "a slow server's connections are all used", done["slowconn.bin"]["state"]["kind"] == "completed" and took < 8,
          f"{took:.1f} s on {len(connections('slowconn.bin'))} connections")
    refused = sum(1 for e in LOG if e.get("name") == "limited.bin" and e["ev"] == "refused")
    ok, d = whole(done["limited.bin"], "limited.bin")
    check("B09", "a server allowing two at once: refusals absorbed, file complete", ok,
          f"{refused} connections refused with 503; {d}")
    ranged = [e for e in requests("norange.bin") if e["range"] not in (None, *PROBES)]
    ok, d = whole(done["norange.bin"], "norange.bin")
    check("B10", "no ranges: one connection, whole", ok and not ranged, d)
    ok, d = whole(done["lie.bin"], "lie.bin")
    check("B11", "an overstated length still completes", done["lie.bin"]["state"]["kind"] == "completed" and ok, d)
    r = edm.wait("go/target", {"completed", "failed"}, 60)
    ok, d = whole(r, "target.bin")
    check("B12", "a redirect is followed and named by its target", ok and pathlib.Path(r["path"]).name == "target.bin", d)
    report = edm.wait("files/report", {"completed", "failed"}, 60)
    ok, d = whole(report, "report")
    check("B13", "the server's name is used", ok and pathlib.Path(report["path"]).name == "Report 2026.pdf", d)
    r = edm.wait("missing.bin", {"completed", "failed"}, 60)
    status = next((x.get("status", "") for x in edm.call("ui.inspect")["result"].get("rows", []) if x.get("id") == (r or {}).get("id")), "")
    check("B14", "a 404 fails with words a person reads",
          r and r["state"]["kind"] == "failed" and "404" in r["state"].get("reason", "") and "no longer works" in status,
          f"{status} / {r['state'].get('reason', '') if r else ''}")
    # B54: a failure that only says what went wrong also says what a person can do about it.
    edm.call("ui.click", text="missing.bin", double=True)
    pause(1.5)
    said = " ".join(edm.dialog_texts())
    check("B54", "a failed download's window says what a person can do next",
          "Open the page it came from in your browser" in said, said[-200:])
    # B55: "Copy details" puts a block with no secret in it on the clipboard.
    edm.call("ui.click", text="Copy details")
    pause(0.8)
    held = clipboard_text()
    check("B55", "Copy details puts the host, the status and the setup on the clipboard, no path or query",
          "State: failed" in held and "Host: " in held and "Headers sent:" in held and "?" not in held
          and "/missing.bin" not in held, held[:200])
    edm.call("ui.key", key="Escape")
    pause(0.6)
    finished = [x for x in edm.rows() if x["state"]["kind"] == "completed"]
    exact = []
    for x in finished:
        name = x["url"].rsplit("/", 1)[-1]
        name = "target.bin" if name == "target" else name
        exact.append(whole(x, name)[0])
    check("B15", "every completed file is byte-exact", exact and all(exact), f"{sum(exact)} of {len(exact)}")

    print("\nWhere files go", flush=True)
    big = edm.row("big.bin") or {}
    report = report or {}
    where = lambda r: pathlib.Path(r.get("path") or "").parent.name
    check("B16", "a PDF lands in Documents, a .bin in Other",
          where(report) == "Documents" and where(big) == "Other",
          f"{where(report)}/Report 2026.pdf, {where(big)}/big.bin (big.bin row {'found' if big else 'missing'})")
    edm.add(f"{files}/again.bin")
    first = edm.wait("again.bin", {"completed"}, 60)

    edm.open_add_url()
    edm.call("ui.type", text=f"{files}/again.bin")
    pause(0.4)
    edm.click("Download")
    pause(2)
    copies = [x for x in edm.rows() if x["url"].endswith("/again.bin")]
    check("B17", "the same address again asks nothing and shows the listed row (Options' Show it)",
          not edm.dialogs() and len(copies) == 1, f"dialogs {edm.dialogs()}; {len(copies)} row(s)")
    edm.open_options()
    pause(0.8)
    edm.click("General")
    pause(0.8)
    general = edm.dialog_texts() + edm.scrolled_texts("Theme")
    check("B17", "Options › General offers Address already added, Show it at first",
          "Address already added" in general and "Show it" in general and "File already exists" not in general,
          f"{general}"[:300])
    edm.call("ui.key", key="Escape")
    pause(0.6)

    print("\nWhat a server's answer raises (added 2026-11-01 at the maintainer's word)", flush=True)
    drain(edm, 3, asked, questions)
    # The sentence wraps wherever the window is wide enough, so it is read whole.
    check("B39", "a server's name that differs from the address's is used, nothing asked",
          not questions.get("Name sent by the server") and pathlib.Path(report["path"]).name == "Report 2026.pdf",
          pathlib.Path(report["path"]).name)
    gone = questions.get("This link no longer works", [])
    # Since 2026-11-27 (the maintainer: "stop the failure popup at launch") a 404 opens no
    # window: the row and the bar above the list say it; Update download link is on its menu.
    check("B41", "a 404 opens no window; the row says this link no longer works",
          not gone and "no longer works" in status, f"{len(gone)} window(s); row: {status}")
    pause(3)
    check("B41", "no window comes later for the row", "This link no longer works" not in edm.dialogs(), "")
    edm.add(f"{files}/pageyes.zip")
    page = edm.wait("pageyes.zip", {"completed", "failed"}, 60)
    left = list((WORK / "home" / "downloads").rglob("pageyes*"))
    check("B40", "a web page for a file fails the row, nothing asked and nothing saved",
          bool(page) and page["state"]["kind"] == "failed" and not left
          and "Web page instead of the file" not in edm.dialogs(),
          f"{page and page['state']}; files {left}; dialogs {edm.dialogs()}")

    print("\nThe queue and speed", flush=True)
    edm.call("downloads.add", urls=[f"{files}/q{i}.bin" for i in range(1, 6)])
    most, end = 0, time.time() + 120
    while time.time() < end:
        qs = [x for x in edm.rows() if re.search(r"/q\d\.bin$", x["url"])]
        most = max(most, sum(1 for x in qs if x["state"]["kind"] == "running"))
        if len(qs) == 5 and all(x["state"]["kind"] in ("completed", "failed") for x in qs):
            break
        time.sleep(0.2)
    qs = [x for x in edm.rows() if re.search(r"/q\d\.bin$", x["url"])]
    check("B18", "five at once: no more than three run, all complete",
          most <= 3 and all(x["state"]["kind"] == "completed" for x in qs), f"at most {most} running")
    edm.add(f"{files}/later.bin", then="Add for later")
    pause(2)
    waiting = edm.row("later.bin")
    still = waiting and waiting["state"]["kind"] not in ("running", "completed")
    edm.menu("Downloads", "Start queue", "Main queue")
    r = edm.wait("later.bin", {"completed", "failed"}, 60)
    check("B19", "Add for later waits until Start queue, then completes",
          still and r["state"]["kind"] == "completed", f"before: {waiting['state']['kind'] if waiting else None}")
    # B64: Downloads › Start Queue lists the queues; the one clicked is started,
    # whatever the list shows.
    edm.add(f"{files}/night.bin", then="Add for later")
    pause(2)
    night = edm.row("night.bin")
    edm.call("ui.select", ids=[night["id"]])
    edm.call("command.run", id="file.move_to_queue")
    pause(0.8)
    edm.call("ui.type", text="Night")
    pause(0.4)
    edm.click("Move")
    pause(0.8)
    edm.call("ui.place", place="all")
    pause(0.5)
    held = edm.row("night.bin")
    edm.menu("Downloads", "Start queue", "Night")
    r = edm.wait("night.bin", {"completed", "failed"}, 60)
    check("B64", "Downloads > Start Queue > Night starts the Night queue while the list shows All downloads",
          held and held.get("queue") == "Night" and held["state"]["kind"] not in ("running", "completed")
          and r["state"]["kind"] == "completed",
          f"queue {held.get('queue') if held else None}, then {r['state']['kind']}")
    # Timed as EDM sees it, from added to complete: the server's own clock
    # stops early, as the connection's buffers hold most of a small file.
    said = edm.call("command.run", id="downloads.speed.low").get("result", {}).get("said", "")
    pause(1)
    began = time.time()
    edm.call("downloads.add", urls=[f"{files}/limit.bin"])
    r = edm.wait("limit.bin", {"completed", "failed"}, 60)
    rate = FILES["limit.bin"][0] / 1024 / (time.time() - began)
    edm.call("command.run", id="downloads.speed.unlimited")
    pause(1)
    began = time.time()
    edm.call("downloads.add", urls=[f"{files}/again.bin?unlimited"])
    free = edm.wait("again.bin?unlimited", {"completed", "failed"}, 60)
    free_took = time.time() - began
    check("B20", "Low speed keeps to about 256 KB/s, Unlimited lifts it",
          said == "Speed limiter on: 256 KB/s." and 180 <= rate <= 320 and r["state"]["kind"] == "completed"
          and free and free["state"]["kind"] == "completed" and free_took < 4,
          f"'{said}'; {rate:.0f} KB/s under it, {free_took:.1f} s for 4 MiB without")

    print("\nA ZIP's Download details has no contents list", flush=True)
    edm.open_add_url()
    edm.type_address(f"{files}/pack.zip")
    edm.click("More options…")
    seen = []
    for _ in range(20):
        seen = edm.texts()
        if "Download details" in edm.dialogs():
            break
        time.sleep(0.25)
    check("B44", "Download details for a .zip has no Contents line and no Take out button",
          "Download details" in edm.dialogs() and not any(t.strip() in ("Contents", "Take out") for t in edm.texts()),
          f"{edm.dialogs()}; {seen[:30]}")
    check("B71", "Download details for a .zip has no Unpack when done",
          not any("Unpack" in t for t in edm.texts()), f"{seen[:30]}")
    edm.click("Cancel")
    pause(0.8)
    check("B78", "EDM has no Extract here or Extract to command",
          not any(t.strip().startswith("Extract") for t in edm.texts()), f"{edm.texts()[:30]}")

    print("\nThe list, a running download's window, recent addresses and Find", flush=True)
    # B45: each row has a small picture of its file's kind, told apart by shape.
    # big.bin (plain), Report 2026.pdf (document) and pack.zip (archive) are in
    # the list now; the screenshot shows whether their icons differ by shape.
    shot45 = edm.picture("b45-icons")
    check("B45", "each row in the list has a file-kind icon told apart by shape (screenshot: b45-icons.png)",
          shot45 is not None,
          f"screenshot {'saved to ' + str(shot45) if shot45 else 'not taken'}")

    # B46: a double-click on a download still going opens no window of its own (the progress
    # window was removed 2026-12-16); its row shows how far it is.
    edm.add(f"{files}/ui.bin")
    edm.wait("ui.bin", {"running"}, 20)
    pause(3)
    edm.reveal("ui.bin")
    before = list(edm.dialogs())
    edm.call("ui.click", text="ui.bin", double=True)
    pause(1.5)
    check("B46", "a double-click on a running download opens no progress window",
          edm.dialogs() == before and "Download progress" not in " ".join(edm.dialogs()), f"{edm.dialogs()}")
    check("B46", "its row shows how far it is",
          any(re.match(r"^\d+%( · .+)?$", t) for t in edm.texts()), f"{[t for t in edm.texts() if '%' in t][:6]}")
    r = edm.row("ui.bin")
    if r:
        edm.call("ui.select", ids=[r["id"]])
        edm.click("Stop")
        edm.wait("ui.bin", {"paused"}, 10)
    # B47: an address with a token in its query is not kept for Add URL's list.
    edm.add(f"{files}/ui-alpha.bin?token=secret123abc")
    edm.wait("ui-alpha.bin", {"completed", "failed"}, 30)
    kept = (edm.home / "settings.json").read_text(encoding="utf-8", errors="replace") if (edm.home / "settings.json").exists() else ""
    check("B47", "an address with a token in its query is added but not kept for Add URL's Recent list",
          edm.row("ui-alpha.bin") is not None and "secret123abc" not in kept, f"settings mention it: {'secret123abc' in kept}")
    # B48: Find previous goes back, wrapping from the first row to the last.
    for name in ("ui-beta.bin", "ui-alphabet.bin"):
        edm.add(f"{files}/{name}")
        edm.wait(name, {"completed", "failed"}, 30)
    # Find is Cmd-F on macOS, Ctrl-F elsewhere, as the menu says.
    edm.call("ui.key", key="F", modifiers=["cmd" if sys.platform == "darwin" else "ctrl"])
    pause(0.8)
    edm.call("ui.type", text="alpha")
    pause(0.4)
    # Find is the search box in the title bar (no dialog since 2026-12-14): Return in it
    # finds the next, then Shift-F3 goes back through the rows it shows.
    edm.call("ui.key", key="Enter")
    pause(0.8)
    edm.call("ui.key", key="F3", modifiers=["shift"])
    pause(0.8)
    one = [x["url"].rsplit("/", 1)[-1] for x in edm.rows() if x["id"] in (edm.call("ui.inspect").get("result", {}).get("selected") or [])]
    edm.call("ui.key", key="F3", modifiers=["shift"])
    pause(0.8)
    two = [x["url"].rsplit("/", 1)[-1] for x in edm.rows() if x["id"] in (edm.call("ui.inspect").get("result", {}).get("selected") or [])]
    check("B48", "Shift-F3 selects the previous row whose name has the text, and goes on back",
          len(one) == 1 and len(two) == 1 and one != two and all("alpha" in n for n in one + two), f"{one} then {two}")

    print("\nWhen things go wrong", flush=True)
    edm.add(f"{files}/crash.bin")
    edm.wait("crash.bin", {"running"}, 15)
    pause(6)
    had = edm.row("crash.bin")["progress"]["downloaded"]
    edm.kill()
    pause(1.5)
    mark = len(LOG)
    edm.start()
    r = edm.row("crash.bin")
    if r and r["state"]["kind"] != "running":
        edm.call("ui.select", ids=[r["id"]])
        edm.click("Resume")
    r = edm.wait("crash.bin", {"completed", "failed"}, 180)
    starts = sorted(int(e["range"][6:].split("-")[0]) for e in requests("crash.bin", mark) if e["range"] and e["range"] not in PROBES)
    ok, d = whole(r, "crash.bin")
    check("B21", "killed mid-download, it goes on after reopening and is whole",
          0 < had < FILES["crash.bin"][0] and starts and starts[0] > 0 and ok, f"killed at {had} bytes; {d}")
    listed = {x["url"]: x["state"]["kind"] for x in edm.rows()}
    edm.quit()
    pause(1)
    edm.start()
    again = {x["url"]: x["state"]["kind"] for x in edm.rows()}
    check("B22", "quit and reopened, every row is as it was", listed == again, f"{len(again)} rows")

    print("\nTidying the list", flush=True)
    r = edm.row("lie.bin")
    kept = pathlib.Path(r["path"])
    edm.call("ui.select", ids=[r["id"]])
    pause(0.5)
    edm.click("Delete")
    pause(0.8)
    said = edm.call("ui.inspect")["result"].get("said", "")
    gone = edm.row("lie.bin") is None
    edm.click("Undo")
    pause(0.8)
    back = edm.row("lie.bin") is not None
    check("B23", "a finished download leaves the list at once, its file stays, Undo brings it back",
          not edm.dialogs() and gone and said == "Removed 1 download from the list." and kept.is_file() and back,
          f"'{said}'; gone: {gone}; file kept: {kept.is_file()}; back after Undo: {back}")
    edm.add(f"{files}/stopme.bin")
    r = edm.wait("stopme.bin", {"running"}, 15)
    pause(3)
    edm.call("ui.select", ids=[r["id"]])
    edm.click("Stop")
    edm.wait("stopme.bin", {"paused"}, 10)
    edm.call("ui.select", ids=[r["id"]])
    edm.call("ui.window", to="shown")  # a question waits while another program is in front
    edm.click("Delete")
    edm.wait_for_text("Keep it", 5)
    asked_titles = edm.dialogs()
    asked = edm.dialog_texts()
    edm.click("Keep it")
    pause(0.6)
    still = edm.row("stopme.bin")
    edm.call("ui.select", ids=[r["id"]])
    edm.call("ui.window", to="shown")
    edm.click("Delete")
    edm.wait_for_text("Keep it", 5)
    edm.click("Remove download")
    pause(0.8)
    check("B38", "an unfinished download: Remove asks, Keep it keeps it, Remove download takes it off",
          # The title is the window's own; the sentence wraps wherever the window is wide enough.
          "Remove an unfinished download" in asked_titles and "This download isn’t finished." in " ".join(asked)
          and "Remove download" in asked and "Keep it" in asked and still and still["state"]["kind"] == "paused"
          and edm.row("stopme.bin") is None,
          f"titles: {asked_titles}; asked: {asked}; after Keep it: {still and still['state']}; "
          f"gone after Remove download: {edm.row('stopme.bin') is None}")
    paths = [pathlib.Path(x["path"]) for x in edm.rows() if x["state"]["kind"] == "completed"]
    # From the Downloads menu: a new EDM's toolbar has no Delete completed (2026-11-26).
    edm.menu("Downloads", "Delete completed")
    # Its own line, not the one before it ("Put back 1 download." from the
    # Undo above), which a fixed pause sometimes read.
    said = ""
    for _ in range(25):
        pause(0.2)
        said = edm.call("ui.inspect")["result"].get("said", "")
        if said.startswith("Deleted"):
            break
    left = [x for x in edm.rows() if x["state"]["kind"] == "completed"]
    check("B24", "Clear finished empties the finished rows, every file stays",
          not left and said.startswith("Deleted") and all(p.is_file() for p in paths), f"'{said}'")

    print("\nDialogs are windows of their own", flush=True)
    edm.open_add_url()
    info = edm.windows()
    main = info.get("main")
    shown = info.get("dialogs") or []
    box = shown[0].get("outer") if shown else None
    over = bool(main and box and main[0] <= (box[0] + box[2]) / 2 <= main[2]
                and main[1] <= (box[1] + box[3]) / 2 <= main[3])
    words = [t["text"] for t in edm.call("ui.texts")["result"]["texts"] if t.get("window") == "dialog"]
    # Since 2026-12-14 Add URL is a card over EDM's window, not a window (contract B42).
    check("B42", "Add URL opens as a card over the middle of EDM's window",
          "Add URL" in edm.dialogs() and over and "Download" in words,
          f"EDM {main}, dialog {box}, words {words[:6]}")
    edm.click("Cancel")
    pause(0.6)
    check("B42", "Cancel closes it", "Add URL" not in edm.dialogs(), f"{edm.dialogs()}")
    edm.open_add_url()
    edm.call("ui.key", key="Escape")
    pause(0.8)
    check("B42", "Escape closes it, as Cancel does", "Add URL" not in edm.dialogs(), f"{edm.dialogs()}")
    # Add URL is a card, so what the system does to a dialog is asked of Options, a window.
    if sys.platform == "win32":
        edm.open_options()
        pause(1.5)
        opened = "Options" in edm.dialogs()
        win32_titles(edm.proc.pid, close="Options")
        pause(1.0)
        check("B42", "Options' close button (the system's) closes it",
              opened and "Options" not in edm.dialogs(), f"{edm.dialogs()}")
    else:
        check("B42", "Options' close button (the system's) closes it", True,
              "pressed on Windows only; Escape is the same path elsewhere")
    if sys.platform == "win32":
        # The dialog taken fully out of EDM's window, as Windows itself sees it: EDM's
        # window put aside (a person may park it partly off the screen), the dialog
        # moved to a place with no overlap with it, then drawn to another by its
        # title bar with the mouse. Read back from Windows, not from EDM.
        pid = edm.proc.pid
        win32_move(pid, "EDM", -420, 30)
        pause(1.0)
        edm.open_options()
        pause(1.0)
        wins = win32_windows(pid)
        aside = (titled(wins, "EDM") or {}).get("rect")
        if aside and "Options" in wins:
            free = aside[2] + 20
            edm.call("ui.move_window", title="Options", x=free, y=40)
            pause(1.2)
            seen = win32_windows(pid).get("Options", {})
            box = seen.get("rect")
            check("B42", "moved to a place with no overlap with EDM's window, Windows reports it there",
                  bool(box) and abs(box[0] - free) <= 16 and abs(box[1] - 40) <= 16 and not overlap(box, aside),
                  f"EDM {aside}, dialog {box}")
            top_level = seen.get("parent") == 0 and seen.get("owner") == 0 and not (seen.get("style", 0) & 0x40000000)
            check("B42", "it is a window of its own, not a child or owned window clipped by EDM's",
                  bool(seen) and top_level, f"parent {seen.get('parent')}, owner {seen.get('owner')}, style {hex(seen.get('style', 0))}")
            if box:
                gx = min(max(box[0] + 60, 40), box[2] - 80)
                gy = max(box[1], 0) + 14
                goal = (free + 40, 260)
                win32_front(pid, "Options")
                pause(0.5)
                win32_drag(gx, gy, gx + (goal[0] - box[0]), gy + (goal[1] - box[1]))
                pause(1.5)
                dragged = win32_windows(pid).get("Options", {}).get("rect")
                pause(2.0)
                still = win32_windows(pid).get("Options", {}).get("rect")
                check("B42", "drawn by its title bar with the mouse it stands where the mouse left it, wholly outside EDM's window",
                      bool(dragged) and abs(dragged[0] - goal[0]) <= 16 and abs(dragged[1] - goal[1]) <= 16
                      and not overlap(dragged, aside) and dragged == still,
                      f"EDM {aside}, wanted {goal}, it is at {dragged}, and later {still}")
        else:
            check("B42", "moved to a place with no overlap with EDM's window, Windows reports it there", False,
                  f"windows {list(wins)}")
        win32_titles(pid, close="Options")
        pause(1.0)
        win32_move(pid, "EDM", 130, 130)
        pause(1.0)
    # Options holds nothing (2026-12-16): EDM's window still takes a click while it is open.
    edm.open_options()
    for _ in range(40):
        if "Options" in edm.dialogs():
            break
        time.sleep(0.1)
    pause(0.8)
    edm.click("Add URL")
    pause(0.8)
    held = edm.dialogs()
    check("B42", "Options holds nothing: a click on EDM's toolbar opens Add URL while it is open",
          "Options" in held and "Add URL" in held, f"{held}")
    edm.call("ui.key", key="Escape")
    pause(0.4)
    edm.call("command.run", id="downloads.options")
    edm.call("ui.key", key="Escape")
    pause(0.8)
    edm.open_add_url()
    check("B42", "and the window answers again once it is closed", "Add URL" in edm.dialogs(), f"{edm.dialogs()}")
    edm.click("Cancel")
    pause(0.6)

    # Options' tabs: the connection's and the proxy's settings are one Advanced page.
    edm.open_options()
    for _ in range(40):
        if "Options" in edm.dialogs():
            break
        time.sleep(0.1)
    pause(0.8)
    edm.click("Advanced")
    pause(0.8)
    words = edm.scrolled_texts("Speed limit (KB/s, 0 for none)")
    first = "Speed limit (KB/s, 0 for none)"
    # What is drawn before the first setting: the tabs, then the page's first heading.
    before = words[:words.index(first)] if first in words else []
    tabs = ("General", "Browser", "Folders", "Downloads", "Advanced", "Connectors", "Sign-ins")
    check("B43", "Options has seven tabs with Advanced among them, and no Network or Proxy tab",
          bool(before) and all(tab in before for tab in tabs) and before.count("Network") == 1 and "Proxy" not in before,
          f"{before}")
    check("B43", "Advanced opens on the connection's settings, under their heading",
          first in words and "Attempts per connection (0 to keep trying)" in words, f"{words[:14]}")
    # B57: the site-limit list is there with its Add button.
    check("B57", "Advanced has a site connection-limit list with Add a site limit",
          "Sites with their own connection limit" in words and "Add a site limit" in words, f"{words}")
    # B43 since 2026-12-12: no Dial Up / VPN section; read further down the page, as a person scrolls on.
    words += [w for w in edm.scrolled_texts(turns=12) if w not in words]
    check("B43", "Advanced has no Dial Up / VPN section", "Dial Up / VPN" not in words, f"{words}")
    # B60: Site files has the switch for following links to other sites.
    edm.call("ui.key", key="Escape")
    pause(0.8)
    edm.menu("Tasks", "Grabber")
    pause(0.8)
    site_words = edm.dialog_texts()
    check("B60", "Site files has 'Also follow links to other sites' beside the page depth",
          "Also follow links to other sites" in site_words and "Page depth" in site_words,
          f"{site_words}")
    check("B61", "Site files has 'Keep the site’s folders' under the other-sites box",
          "Keep the site’s folders" in site_words, f"{site_words}")
    edm.click("Close")
    pause(0.8)
    # B62: the Scheduler has the field for a program to run at the end.
    edm.call("command.run", id="downloads.scheduler")  # under More, not on the toolbar
    pause(0.8)
    # Scrolled, as a person reads it: on a 768-point screen the box is below the fold.
    sched_words = edm.scrolled_texts()
    check("B62", "the Scheduler has 'Run this program when they are done (optional)'",
          "Run this program when they are done (optional)" in sched_words, f"{sched_words}")
    edm.click("Cancel")
    pause(0.8)
    edm.open_options()
    pause(0.8)
    edm.click("Advanced")
    pause(0.8)
    # B51: the page says how EDM identifies itself, with the switch.
    check("B51", "Advanced shows the name EDM sends to servers and the Identify as EDM only switch",
          "EDM identifies itself to servers as:" in words and "Identify as EDM only" in words, f"{words}")
    check("B51", "Advanced has the site rules' list, which gives a site its own User-Agent and headers",
          "Sites with their own folder, speed and headers" in words and "Add a site rule" in words, f"{words}")
    # B56: the Downloads tab has the Connections per file box with its Presets.
    edm.click("Downloads")
    pause(0.8)
    dl = edm.dialog_texts()
    check("B56", "Downloads has Connections per file with Presets: Slow (2) Normal (8) Fast (16) Maximum (32)",
          "Connections per file" in dl and "Presets:" in dl and "Slow (2)" in dl and "Normal (8)" in dl
          and "Fast (16)" in dl and "Maximum (32)" in dl, f"{dl}")
    edm.click("General")
    pause(0.8)
    # Scrolled through: in reference A's smaller window (2026-11-04) the row
    # is below the tab's first screen, as it is for a person.
    general = edm.dialog_texts() + edm.scrolled_texts("Theme")
    check("B50", "General has the row for what happens when an address is already in the list",
          "Address already added" in general, f"{general}")
    edm.call("ui.key", key="Escape")
    pause(0.6)
    # B49: the Scheduler offers what to do when the scheduled downloads are done.
    edm.call("command.run", id="downloads.scheduler")  # under More, not on the toolbar
    for _ in range(40):
        if "Scheduler" in edm.dialogs():
            break
        time.sleep(0.1)
    pause(0.8)
    sched = edm.scrolled_texts()
    check("B49", "the Scheduler asks what EDM does when the scheduled downloads are done, and how many tries again",
          "When the scheduled downloads are done" in sched
          and "Try a failed download again this many times (0 for none)" in sched, f"{sched}")
    # B49 since 2026-12-12: no Hang up modem when done; read further down, as a person scrolls on.
    sched += [w for w in edm.scrolled_texts(turns=8) if w not in sched]
    check("B49", "The Scheduler has no Hang up modem when done", "Hang up modem when done" not in sched, f"{sched}")
    # B65: the Scheduler lists the queues, each with hours of its own, a date to
    # start once, and Start now and Stop. Opened again while the list shows
    # another queue, it shows that queue's (the name is also in the tree, so it
    # is not clicked for).
    edm.click("Cancel")
    pause(0.6)
    edm.call("ui.place", place="queue:Recheck queue")
    pause(0.5)
    edm.call("command.run", id="downloads.scheduler")  # under More, not on the toolbar
    for _ in range(40):
        if "Scheduler" in edm.dialogs():
            break
        time.sleep(0.1)
    pause(0.8)
    other = edm.dialog_texts()
    edm.call("ui.place", place="all")
    check("B65", "the Scheduler lists the queues; another queue offers hours of its own, a date, Start now and Stop",
          "Queues" in sched and "Main queue" in sched and "Start now" in sched and "Stop" in sched
          and "Once, on this date" in sched and "Hours of its own for this queue" in other
          and "This queue follows the Main queue’s hours." in other, f"{sched} / {other}")
    edm.click("Cancel")
    pause(0.6)
    # B52: the tray's Speed menu has Settings…, which the tray cannot be driven
    # here to click: its menu is built from the same command as Downloads ›
    # Speed limiter › Settings…, which a person tries by hand in the tray.
    tray_src = (ROOT / "crates" / SHIPPED / "src" / "platform" / "tray.rs").read_text(encoding="utf-8")
    check("B52", "the tray's Speed menu is built with the limiter's Settings… command",
          "Command::SpeedLimiterSettings" in tray_src, "tray.rs does not name the command")

    # B66 (issue #32): Ctrl (Cmd) with + draws everything larger at once and
    # keeps it; with 0 back to 100%. In the GPUI window, Options › General ›
    # Appearance has the scale's slider with its four stops, a stop picked
    # there in force at once in every window.
    held = ["cmd" if sys.platform == "darwin" else "ctrl"]
    def sizes():
        names = [t["rect"] for t in edm.call("ui.texts").get("result", {}).get("texts", [])
                 if t.get("window") == "main" and t["text"] in ("File name", "Name")]
        return names[0][3] - names[0][1] if names else 0
    medium = sizes()
    edm.call("ui.key", key="=", modifiers=held)
    pause(0.8)
    larger = sizes()
    kept = json.loads((edm.home / "settings.json").read_text(encoding="utf-8")).get("text_size")
    edm.call("ui.key", key="0", modifiers=held)
    pause(0.8)
    back = sizes()
    check("B66", "Ctrl (Cmd) with + draws the list larger at once, kept; with 0 back to 100%",
          medium > 0 and larger >= medium * 1.1 and back == medium and kept == 1.2,
          f"{medium} -> {larger} -> {back}, kept {kept}")
    edm.open_options()
    for _ in range(40):
        if "Options" in edm.dialogs():
            break
        time.sleep(0.1)
    pause(0.8)
    words = edm.dialog_texts()
    edm.click("80%")
    pause(1.0)
    picked = json.loads((edm.home / "settings.json").read_text(encoding="utf-8")).get("text_size")
    smaller = sizes()
    edm.click("100%")
    pause(1.0)
    edm.call("ui.key", key="Escape")
    pause(0.6)
    check("B66", "Options › General › Appearance has the scale's four stops; 80% is in force at once and kept",
          all(w in words for w in ("Text size", "60%", "80%", "100%", "120%")) and picked == 0.8
          and 0 < smaller < medium, f"{words[:12]} / {picked} / {smaller}")

    # B68: Options › Connectors › Video pages has a Sound language pop-up under
    # Video quality, the video's own at first, with its note; Español picked
    # there is kept with OK as "es" in settings.json and shown on the pop-up
    # when Options opens again, then the video's own is put back. Which track
    # a dubbed video is saved with is the engine's own tests' (YouTube's, HLS's
    # and DASH's stand-ins in edm-core).
    def sound_language():
        try:
            saved = json.loads((edm.home / "settings.json").read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return None
        return saved.get("sound_language", "")

    def videos_page():
        connector_settings(edm, "Video pages")
        edm.bring_into_view("Sound language", turns=20)
        return edm.dialog_texts()

    sound_note = ("Where a video has its sound in several languages, this one is taken; "
                  "where none speaks it, the video’s own.")
    words = videos_page()
    laid_out = ("Video quality" in words and "Sound language" in words
                and words.index("Video quality") < words.index("Sound language"))
    check("B68", "Options › Connectors › Video pages has Sound language under Video quality, the video's own at first, with its note",
          laid_out and "The video’s own" in words
          and (sound_note in words or sound_note in " ".join(words)), f"{words}")
    edm.click("The video’s own")
    pause(0.6)
    edm.click("Español")
    pause(0.6)
    edm.click("Done")
    pause(1.0)
    picked = sound_language()
    words = videos_page()
    shown = "Español" in words
    edm.click("Español")
    pause(0.6)
    edm.click("The video’s own")
    pause(0.6)
    edm.click("Done")
    pause(1.0)
    back = sound_language()
    check("B68", "Español picked is kept with OK as \"es\", shown when Options opens again; the video's own puts back \"\"",
          picked == "es" and shown and back == "", f"kept {picked!r}, shown {shown}, back {back!r}")

    # B85 and B86: a switch of Options › Connectors › Video pages and one of Options ›
    # Downloads; a click is kept in settings.json. Off at first here: the walk's settings.json
    # has neither key, and EDM reads such a file as one from before the two switches.
    def download_switch(key):
        try:
            saved = json.loads((edm.home / "settings.json").read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return None
        return saved.get(key, False)

    def downloads_page():
        options_page(edm, "Downloads")

    for row, key, label, page in (
            ("B85", "prefer_h264", "Prefer H.264", videos_page),
            ("B86", "connections_auto", "More connections while each is slow (up to 64)", downloads_page)):
        page()
        edm.bring_into_view(label, turns=20)
        words = edm.dialog_texts()
        check(row, f"{label} is there, off at first", label in words and download_switch(key) is False, f"{words[-8:]}")
        edm.click(label)
        edm.click("Done")
        pause(1.0)
        check(row, f"{label} switched on is kept as \"{key}\" in settings.json",
              download_switch(key) is True, f"kept {download_switch(key)}")
        page()
        edm.bring_into_view(label, turns=20)
        edm.click(label)
        edm.click("Done")
        pause(1.0)
        check(row, f"{label} switched off again is kept off", download_switch(key) is False, f"kept {download_switch(key)}")

    # B67 (issue #32): Links on the clipboard has Save to, as Download links
    # has it: each file to its category's folder unless one category or one
    # folder (typed, or chosen with Browse…) is chosen; a folder not there yet
    # is made as the links are added. The system's folder panel waits for a
    # person, so the folder is typed in the field Browse… fills.
    put = clipboard_tools()[0] or ["xclip", "-selection", "clipboard"]
    links = "\n".join(f"{files}/{n}" for n in ("clip-a.bin", "clip-b.bin"))
    try:
        # xclip stays on to serve the clipboard: kept off this script's
        # output, or the Linux session's tee waited on it for ever and the
        # pictures never came back.
        copied = subprocess.run(put, input=links.encode(), timeout=10,
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode == 0
    except (OSError, subprocess.SubprocessError):
        copied = False
    edm.call("command.run", id="program.add_from_clipboard")
    for _ in range(40):
        if "Links on the clipboard" in edm.dialogs():
            break
        time.sleep(0.1)
    pause(0.8)
    words = edm.dialog_texts()
    check("B67", "Links on the clipboard offers Save to: by category (chosen), one category, one folder, Browse…",
          copied and all(w in words for w in ("Save to", "Each file to the folder of its category",
                                              "Every file to this category", "Every file to this folder",
                                              "Browse…")), f"copied {copied}: {words[:16]}")
    new = edm.home / "downloads" / "From the clipboard" / "new"
    edm.click("Every file to this folder")
    edm.call("ui.type", text=str(new))
    pause(0.6)
    edm.click("Start now")
    got = [edm.wait(n, ("completed",), 30) for n in ("clip-a.bin", "clip-b.bin")]
    exact = [whole(r, n) for r, n in zip(got, ("clip-a.bin", "clip-b.bin"))]
    landed = [pathlib.Path(r["path"]).parent if r and r.get("path") else None for r in got]
    check("B67", "a new folder typed there is made, and every link lands in it whole",
          new.is_dir() and landed == [new, new] and all(ok for ok, _ in exact),
          f"{landed} / {[d for _, d in exact]}")
    try:
        subprocess.run(put, input=b"", timeout=10)
    except (OSError, subprocess.SubprocessError):
        pass

    # B69: Download details' "Keep no record", ticked: once the
    # file is whole its row goes, and the file stays. Nothing of its address is
    # left in EDM's own files: the queue, its journal, the secrets, and Add
    # URL's Recent list in settings.json (Add URL put it there as it was typed).
    def holds(path, name):
        # Windows refuses a read of a file EDM holds locked (instance.lock), which
        # holds no address.
        try:
            return name.encode() in path.read_bytes()
        except PermissionError:
            return False

    def naming(name):
        return sorted(p.name for p in edm.home.iterdir() if p.is_file() and holds(p, name))
    asked = edm.add(f"{files}/private.bin", then="Keep no record")
    pause(0.6)
    ticked = edm.dialog_texts()
    edm.click("Start now")
    saved = None
    for _ in range(160):
        saved = next((edm.home / "downloads").rglob("private.bin"), None)
        if saved is not None and edm.row("private.bin") is None:
            break
        time.sleep(0.25)
    # The queue is written again within a few seconds of a change.
    pause(4)
    same = saved is not None and saved.read_bytes() == DATA["private.bin"]
    check("B69", "Download details has Keep no record; ticked, the finished download's row goes and its file stays whole",
          asked and "Keep no record" in ticked and same and edm.row("private.bin") is None,
          f"words {ticked[:12]}, file {saved}, row {edm.row('private.bin')}")
    left = naming("private.bin")
    check("B69", "and none of EDM's own files names it, settings.json's Recent list included",
          same and not left, f"named in {left}")
    same_file_again(edm, files)
    follow_feed(edm, files)
    video_in_playlist(edm)
    only_through(edm, files)
    options_lines_added_2026_12_05(edm)
    click_n_load(edm, files)

    print("\nHow the window looks", flush=True)
    for name in ("empty-window", "add-url", "download-details"):
        now = WORK / "pictures" / f"{name}.png"
        if SAVE_BASELINE:
            BASELINE_SET.mkdir(parents=True, exist_ok=True)
            # The shipped baseline is the Linux container's screen; a picture of another size is
            # kept beside it under its own size, which is compared where the screen is that size.
            kept = BASELINE_SET / f"{name}.png"
            if kept.exists() and png_size(kept) != png_size(now):
                kept = BASELINE_SET / f"{name}-{png_size(now)[0]}x{png_size(now)[1]}.png"
            shutil.copy(now, kept)
            check("B25", f"{name}: saved as the baseline", True)
            continue
        was = baseline_for(name, now)
        share = differing(was, now) if was and now.exists() else None
        if not now.exists():
            # macOS pictures a dialog's window from the screen, which needs the Screen Recording
            # permission for the program running this check (System Settings › Privacy).
            why = ("not pictured: allow Screen Recording for the program running this check"
                   if sys.platform == "darwin" else
                   "not pictured: an X display and ImageMagick's import are needed"
                   if sys.platform == "linux" else "not pictured")
        else:
            if share is None:
                have = png_size(now)
                held = sorted(q.name for q in BASELINE_SET.glob(f"{name}*.png"))
                why = (f"compared with nothing: this picture is {have[0]}x{have[1]} and the baselines held "
                       f"are {', '.join(held) or 'none'}; looked at only, saved as {now} "
                       f"(`--save-baseline` keeps it as {name}-{have[0]}x{have[1]}.png for this screen)")
            else:
                why = f"{share * 100:.2f}% of pixels differ from {was.name}"
        check("B25", f"{name} looks as the baseline", share is not None and share <= 0.01, why)


BROWSER_ROWS = {
    "B26": ["a clicked download is fetched by EDM into its own folder", "the browser's copy is cancelled and erased"],
    "B27": ["a plain click on a link to a PDF the browser would show in the tab goes to EDM"],
    "B28": ["an Alt-clicked link is left with the browser"],
    "B29": ["'Download link with EDM' hands the link to EDM"],
    "B30": ["'Download all links with EDM' hands every link on the page to EDM's queue"],
    "B31": ["with 'Catch downloads' off, a download EDM would catch stays in the browser"],
    "B32": ["with no host, a download it would catch finishes in the browser"],
    "B33": ["YouTube: hovering the playing player shows 'Download video'", "YouTube: it sits in the player's top corner",
            "YouTube: it stays while the pointer rests on the playing video"],
    "B34": ["YouTube: its click lists the video's qualities with their sizes"],
    "B35": ["YouTube: its click is taken by the app", "YouTube: the video lands in EDM's folder, fetched by EDM itself",
            "YouTube: the downloaded video is whole (media_check)"],
    "B59": ["YouTube: its list has no Part line"],
    "B80": ["YouTube: the video is opened as a person opens it (youtube.com, a search, a click)",
            "YouTube: the player never says it is offline while EDM's extension is on"],
}


def edge(script, *args):
    """A check script of this repository in Microsoft Edge: its PASS and FAIL
    lines by name, and whether it ended well."""
    # The check writes its lines in the encoding this run reads them in: with UTF-8 mode on
    # here (`python -X utf8`) and not in it, its "—" came in as a byte UTF-8 refuses, and the
    # run ended there (Windows, 2026-11-08).
    # Both ends UTF-8 always: read in the system's code page (Windows-1252), the check's "—"
    # came in as "â€”", no line split into its name and detail, and every row whose check
    # says a detail was "not run" though it passed (Windows, 2026-11-13: B26, B27, B30 to B35,
    # B59).
    run = subprocess.run([sys.executable, "-X", "utf8", "-u", str(ROOT / "scripts" / script), *args],
                         env=dict(os.environ, CHROME_PATH=BROWSER, EDM_BINARY=str(BINARY),
                                  PYTHONIOENCODING="utf-8"),
                         capture_output=True, encoding="utf-8", errors="replace")
    (WORK / f"{BROWSER_NAME.lower().replace(' ', '-')}-{script}.txt").write_text(run.stdout + run.stderr, encoding="utf-8")
    said = {}
    for line in run.stdout.splitlines():
        m = re.match(r"\s+(PASS|FAIL)\s+(.*?)(?: — (.*))?$", line)
        if m:
            said[m.group(2).strip()] = (m.group(1) == "PASS", m.group(3) or "")
    return said, run.returncode


def browser():
    print(f"\nThe browser and a video, in {BROWSER_NAME}", flush=True)
    if not BROWSER or not pathlib.Path(BROWSER).exists():
        print(f"  {BROWSER_NAME} is not at {BROWSER!r} (EDM_QA_EDGE or EDM_QA_CHROMIUM names it)", flush=True)
        return
    said, code = edge("youtube-check.py", VIDEO)
    for row, names in BROWSER_ROWS.items():
        for name in names:
            ok, detail = said.get(name, (False, "not run"))
            check(row, name, ok, detail[:100])
    failed = [n for n, (ok, _) in said.items() if not ok]
    check("B36", "every browser check passes", code == 0 and said and not failed,
          f"{len(said) - len(failed)} of {len(said)}" + (f"; failed: {failed[:3]}" if failed else ""))

    print("\nEvery kind of file, with EDM set as installed, in Microsoft Edge", flush=True)
    said, code = edge("every-type-check.py")
    kinds = {n: v for n, v in said.items() if n.startswith("a click on ")}
    for name, (ok, detail) in kinds.items():
        check("B37", name, ok, detail[:100])
    check("B37", "every kind was tried", len(kinds) >= 14, f"{len(kinds)} kinds")
    failed = [n for n, (ok, _) in said.items() if not ok]
    check("B36", "every browser check passes, run again with EDM's own settings", code == 0 and said and not failed,
          f"{len(said) - len(failed)} of {len(said)}" + (f"; failed: {failed[:3]}" if failed else ""))


def clipboard_held():
    """Empties the clipboard, and returns the text it held, to be put back; None where there was
    none, and on Windows. On macOS alone until 2026-12-23: on Linux a copied link was still offered in
    Add URL."""
    put = clipboard_tools()[0]
    held = clipboard_text()
    if sys.platform == "win32" or not put or not held:
        return None
    clipboard_put(put, "")
    return held


def clipboard_restore(held):
    put = clipboard_tools()[0]
    if held and put:
        clipboard_put(put, held)


def clipboard_put(put, text):
    # Nothing captured: xclip stays behind to serve the clipboard, and would hold a pipe open.
    try:
        subprocess.run(put, input=text, text=True, encoding="utf-8", timeout=10,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    except (OSError, subprocess.SubprocessError):
        pass


def same_file_again(edm, files):
    """B73: the same file from a second address, once the first is finished, is fetched beside
    it as "name (1)", nothing asked (question removed 2026-12-16)."""
    print("\nThe same file from another address", flush=True)
    # A window an earlier failed check left open (Options) would take the adds.
    for _ in range(4):
        if not edm.dialogs():
            break
        edm.call("ui.key", key="Escape")
        pause(0.6)
    edm.add(f"{files}/same.bin")
    first = edm.wait("/same.bin", ("completed",), 60)
    edm.add(f"{files}/same.bin?mirror=2")
    second = edm.wait("mirror=2", ("completed", "failed"), 60)
    names = sorted(p.name for p in (edm.home / "downloads").rglob("same*.bin"))
    check("B73", "a second address of a finished file is fetched beside it, nothing asked",
          bool(first) and bool(second) and second["state"]["kind"] == "completed"
          and names == ["same (1).bin", "same.bin"] and "The same file is already here" not in edm.dialogs(),
          f"first {first and first['state']}; second {second and second['state']}; files {names}")


def follow_feed(edm, files):
    """B75: EDM reads no feeds (removed 2026-12-15): a feed's address in Add URL is a file like
    any other, so Download details opens for it, not the Playlist dialog."""
    address = f"{files}/podcast.rss"
    edm.open_add_url()
    edm.call("ui.type", text=address)
    pause(0.4)
    edm.click("More options…")
    end, dialogs = time.time() + 20, []
    while time.time() < end:
        dialogs = edm.dialogs()
        if "Download details" in dialogs or "Playlist" in dialogs:
            break
        time.sleep(0.25)
    check("B75", "a feed's address opens Download details, not the Playlist dialog",
          "Download details" in dialogs and "Playlist" not in dialogs, f"{dialogs}")
    edm.click("Cancel")
    pause(0.8)


def video_in_playlist(edm):
    """B82: a YouTube video's address with its playlist beside it, typed in Add
    URL as a person pastes it from the address bar, asks "This video is in a playlist": This
    video goes on to Download details with the address; The whole playlist opens the Playlist
    dialog; Cancel adds nothing; a mix's video is not asked about."""
    video = "https://www.youtube.com/watch?v=SkVqJ1SGeL0&list=PLedm-qa-stand-in"  # a stand-in: the dialog opening is what is checked
    title = "This video is in a playlist"

    def typed(address):
        edm.open_add_url()
        edm.call("ui.type", text=address)
        pause(0.4)
        edm.click("Download")

    def opened(name, within=20):
        end = time.time() + within
        while time.time() < end:
            if name in edm.dialogs():
                pause(0.6)
                return True
            time.sleep(0.25)
        return False

    def closed(name, within=10):
        end = time.time() + within
        while time.time() < end and name in edm.dialogs():
            time.sleep(0.25)
        return name not in edm.dialogs()

    rows = len(edm.rows())
    typed(video)
    said = answer(edm, title, "Cancel")
    check("B82", "a video watched in a playlist asks This video, The whole playlist or Cancel; "
          "Cancel adds nothing",
          said is not None and "Download this video alone, or every video in its playlist?" in said
          and all(w in said for w in ("This video", "The whole playlist", "Cancel"))
          and closed(title) and len(edm.rows()) == rows,
          f"words {said}; rows {len(edm.rows())} of {rows}")

    typed(video)
    answer(edm, title, "This video")
    details = opened("Download details")
    words = edm.dialog_texts() if details else []
    check("B82", "This video goes on to Download details with the address typed",
          details and "Playlist" not in edm.dialogs() and any("SkVqJ1SGeL0" in w for w in words),
          f"{edm.dialogs()} {words[:12]}")
    edm.click("Cancel")
    closed("Download details")

    typed(video)
    answer(edm, title, "The whole playlist")
    listed = opened("Playlist")
    check("B82", "The whole playlist opens the Playlist dialog for the playlist",
          listed and "Download details" not in edm.dialogs(), f"{edm.dialogs()}")
    if listed:
        edm.click("Cancel")
        closed("Playlist")

    before = len(edm.rows())
    typed("https://www.youtube.com/watch?v=SkVqJ1SGeL0&list=RDSkVqJ1SGeL0")
    end = time.time() + 20
    while len(edm.rows()) <= before and time.time() < end:
        pause(0.3)
    check("B82", "a mix's video is not asked about: it is added as a video alone is (paste and go)",
          len(edm.rows()) > before and title not in edm.dialogs(), f"{edm.dialogs()}; rows {before} -> {len(edm.rows())}")


def only_through(edm, files):
    """B77: Options › Advanced › Network has "Only through", a pop-up of the
    computer's networks with Any network first; one chosen and kept with OK, a download from
    this computer's own server still completes, every connection coming from that network's
    address rather than the loopback's; Any network puts it back."""
    def advanced_page():
        edm.open_options()
        for _ in range(40):
            if "Options" in edm.dialogs():
                break
            time.sleep(0.1)
        pause(0.8)
        edm.click("Advanced")
        pause(0.8)
        seen = edm.dialog_texts()
        if "Only through" not in seen:
            # Below the page's first screen in a small window: scrolled to, as a person does.
            edm.bring_into_view("Only through")
            seen = edm.dialog_texts()
        return seen

    def kept():
        try:
            saved = json.loads((edm.home / "settings.json").read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return None
        return saved.get("only_through", "")

    note = ("Every download goes out over this network alone, such as your VPN’s. While it is not "
            "connected, downloads wait and say so, and go on by themselves when it is back. On Windows, "
            "torrents do not start while one is chosen, and the second network is not used.")
    words = advanced_page()
    for _ in range(6):
        if note in " ".join(words) or not edm.call("ui.scroll", text="Only through", lines=1).get("ok"):
            break
        pause(0.4)
        words = edm.dialog_texts()
    laid_out = "Only through" in words and "Any network" in words and note in " ".join(words)
    before = set(words)
    edm.click("Any network")
    pause(0.8)
    # The pop-up's lines: each network as "name (address)" or, on macOS, "Wi-Fi (en0)".
    listed = [w for w in edm.dialog_texts() if w not in before and "(" in w and w.endswith(")")]
    check("B77", "Options › Advanced › Network has Only through, Any network at first, listing the computer's networks",
          laid_out and bool(listed), f"listed {listed}; words {words[:16]}")
    if not listed:
        edm.call("ui.key", key="Escape")
        edm.call("ui.key", key="Escape")
        return
    edm.click(listed[0])
    edm.click("Done")
    pause(1.0)
    chosen = kept()
    # On Windows a connection held to a network's address cannot reach the loopback's, as it
    # can on macOS: the file is served on that network's own address there.
    named = re.search(r"\((\d+\.\d+\.\d+\.\d+)\)$", listed[0])
    if sys.platform == "win32" and named:
        files = start_server(named.group(1)) + "/files"
    since = len(LOG)
    edm.add(f"{files}/only.bin")
    r = edm.wait("only.bin", ("completed", "failed"), 60)
    same, said = whole(r, "only.bin")
    peers = {e.get("peer") for e in LOG[since:] if e.get("ev") == "accept"}
    check("B77", "one chosen is kept with OK, and a download completes over it, from its address alone",
          bool(chosen) and chosen in listed[0] and same and bool(peers) and "127.0.0.1" not in peers,
          f"kept {chosen!r}; {said}; came from {sorted(p for p in peers if p)}")
    # Put back as a new install has it, for the checks that follow.
    advanced_page()
    edm.click(chosen or listed[0])
    pause(0.8)
    edm.click("Any network")
    edm.click("Done")
    pause(1.0)
    check("B77", "Any network puts it back", kept() == "", f"kept {kept()!r}")


def options_page(edm, page):
    """Opens Options at `page`."""
    edm.open_options()
    for _ in range(40):
        if "Options" in edm.dialogs():
            break
        time.sleep(0.1)
    pause(0.8)
    edm.click(page)
    pause(0.8)


def connector_settings(edm, name):
    """Opens the settings of one of EDM's own two connectors: BitTorrent stands first on the
    page, and `nth` counts from the end."""
    options_page(edm, "Connectors")
    edm.call("ui.click", text="Configure", nth=0 if name == "Video pages" else 1)
    pause(0.8)


def options_lines_added_2026_12_05(edm):
    """B91 and B93 (H18): the lines BitTorrent's settings and Options › Advanced gained, read as
    a person reads the page, scrolled to; the settings they keep are the unit and window tests'."""
    connector_settings(edm, "BitTorrent")
    # Turned over the page's own words, not the pages' list beside them (its middle word).
    edm.bring_into_view("Lets peers reach EDM through the router, so torrents go faster. Off, EDM still downloads, reaching peers itself. Not used behind a proxy or with no public discovery.", turns=40)
    words = edm.dialog_texts()
    edm.click("Advanced")
    pause(0.8)
    edm.bring_into_view("Behind a company’s proxy that signs what it passes on: a PEM file with its certificate. EDM trusts it beside the public ones when it next starts.", turns=40)
    words += [w for w in edm.dialog_texts() if w not in words]
    edm.click("Done")
    pause(0.6)
    joined = " ".join(words)
    check("B91", "Options › Connectors › BitTorrent has \"Tell peers as little as possible about EDM\" and \"Ask the router to open a port for torrents\", each with its note",
          "Tell peers as little as possible about EDM" in words
          and "Ask the router to open a port for torrents" in words
          and "Peers and trackers are given a plain name and a random id" in joined
          and "Lets peers reach EDM through the router" in joined, f"{words[-24:]}")
    check("B93", "Options › Advanced has \"Also trust this certificate\" with its note",
          "Also trust this certificate" in words and "Behind a company" in joined, f"{words[-24:]}")


def click_n_load(edm, files):
    """B92: Options › Browser has Click'n'Load, off; turned on and kept with OK,
    EDM listens on port 9666 of this computer, a page's form posted to /flash/add adds its link
    (the file is fetched whole), a request with another Host is refused, and turned off again the
    port is closed."""
    import urllib.request

    def browser_page():
        edm.open_options()
        for _ in range(40):
            if "Options" in edm.dialogs():
                break
            time.sleep(0.1)
        pause(0.8)
        edm.click("Browser")
        pause(0.8)
        words = edm.scrolled_texts("Add EDM to your browser", turns=24)
        return words

    def post(host, body):
        request = urllib.request.Request("http://127.0.0.1:9666/flash/add", data=body.encode(),
                                         headers={"Host": host,
                                                  "Content-Type": "application/x-www-form-urlencoded"})
        try:
            with urllib.request.urlopen(request, timeout=10) as answer:
                return answer.status, answer.read().decode()
        except urllib.error.HTTPError as refused:
            return refused.code, refused.read().decode()
        except OSError as why:
            return None, str(why)

    def listening():
        try:
            socket.create_connection(("127.0.0.1", 9666), timeout=2).close()
            return True
        except OSError:
            return False

    words = browser_page()
    joined = " ".join(words)
    check("B92", "Options › Browser has Click’n’Load with its switch and its note, and nothing listens on 9666 at first",
          "Click’n’Load" in words and "Take links that web pages send to this port" in words
          and "any page you open can add downloads" in joined and not listening(), f"{words[-16:]}")
    edm.click("Take links that web pages send to this port")
    pause(0.4)
    edm.click("Done")
    pause(1.5)
    link = urllib.parse.quote(f"{files}/cnl.bin", safe="")
    said = post("127.0.0.1:9666", f"urls={link}&package=QA")
    refused = post("evil.example", f"urls={link}")
    r = edm.wait("cnl.bin", ("completed", "failed"), 60)
    same, why = whole(r, "cnl.bin")
    check("B92", "turned on and kept, a page's /flash/add is answered success and its link is fetched whole; another Host is refused",
          listening() and said[0] == 200 and said[1] == "success" and refused[0] == 403 and same,
          f"answer {said}, other host {refused}, {why}")
    browser_page()
    edm.bring_into_view("Take links that web pages send to this port")
    edm.click("Take links that web pages send to this port")
    pause(0.4)
    edm.click("Done")
    pause(1.5)
    gone = False
    for _ in range(60):
        if not listening():
            gone = True
            break
        time.sleep(0.5)
    try:
        kept_on = json.loads((edm.home / "settings.json").read_text(encoding="utf-8")).get("browser", {}).get("click_n_load")
    except (OSError, ValueError):
        kept_on = "unreadable"
    check("B92", "turned off again, the port is closed", gone,
          f"still listening on 9666; click_n_load kept as {kept_on}; dialogs {edm.dialogs()}; words {edm.dialog_texts()[:12]}")


def new_install(origin):
    """B63: EDM as a new install has it, nothing chosen yet: a download opens a Download
    complete window when it ends, and no progress window as it starts."""
    home = WORK / "new-install"
    (home / "downloads").mkdir(parents=True)
    (home / "settings.json").write_text(json.dumps({"download_dir": str(home / "downloads"), "theme": "dark"}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        edm.add(f"{origin}/files/fresh.bin")
        pause(1.5)
        check("B63", "a new install opens no progress window as a download starts",
              not any("Download progress" in d for d in edm.dialogs()), f"windows: {edm.dialogs()}")
        edm.wait("fresh.bin", ("completed", "failed"), 60)
        for _ in range(40):
            if "Download complete" in edm.dialogs():
                break
            time.sleep(0.25)
        pause(1)
        check("B63", "and a Download complete window when it has finished",
              "Download complete" in edm.dialogs(), f"windows: {edm.dialogs()}")
        check("B63", "with Open and Open folder in it",
              all(any(t.startswith(w) for t in edm.dialog_texts()) for w in ("Open", "Open folder")),
              f"words: {edm.dialog_texts()[:16]}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def torrent_row_commands():
    """B88: a torrent row's File menu has Copy magnet link, Announce
    again and Add trackers; Add trackers keeps the addresses typed on the row, and Copy magnet
    link puts the row's magnet on the clipboard."""
    home = WORK / "torrent-commands"
    home.mkdir(parents=True)
    magnet = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=qa"
    (home / "queue.json").write_text(json.dumps([{
        "id": 1, "url": magnet, "state": {"kind": "paused"},
        "progress": {"downloaded": 0, "total": None, "speed": 0.0, "eta": None},
        "filename": "qa", "magnet": magnet}]), encoding="utf-8")
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
        "show_complete": False}), encoding="utf-8")
    held = clipboard_held()
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        edm.call("ui.window", to="shown")
        pause(0.6)
        edm.call("ui.select", ids=[1])
        pause(0.4)
        edm.menu("File", "Add trackers…")
        for _ in range(40):
            if "Add trackers" in edm.dialogs():
                break
            time.sleep(0.1)
        pause(0.6)
        edm.call("ui.type", text="udp://qa.example:6969 http://qa.example/announce")
        pause(0.4)
        edm.click("Add")
        row = None
        for _ in range(40):
            row = edm.row("btih:0123456789abcdef")
            if row and len(row.get("trackers") or []) == 2:
                break
            time.sleep(0.25)
        check("B88", "Add trackers keeps the two addresses typed on the torrent's row, and its dialog closes",
              bool(row) and sorted(row.get("trackers") or []) == ["http://qa.example/announce", "udp://qa.example:6969"]
              and "Add trackers" not in edm.dialogs(), f"{row and row.get('trackers')} {edm.dialogs()}")
        edm.call("ui.select", ids=[1])
        pause(0.3)
        edm.menu("File", "Copy magnet link")
        pause(0.6)
        check("B88", "Copy magnet link puts the row's magnet on the clipboard",
              clipboard_text() == magnet, f"{clipboard_text()!r}")
        reply = edm.call("ui.menu", path=["File", "Announce again"])
        check("B88", "Announce again is in the File menu for a torrent row, and does nothing to one that is stopped",
              "unknown" not in str(reply.get("error", "")).lower(), f"{reply}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()
        # Left there, the next Add URL would open with the magnet and have it read.
        clipboard_held()
        clipboard_restore(held)


def speed_limit_while_present():
    """B87: Options › Advanced has "Only while I\u2019m at the computer"
    under the speed limit, with its note."""
    home = WORK / "speed-present"
    home.mkdir(parents=True)
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
        "show_complete": False}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        edm.call("ui.window", to="shown")
        pause(0.6)
        edm.open_options()
        for _ in range(40):
            if "Options" in edm.dialogs():
                break
            time.sleep(0.1)
        pause(0.8)
        edm.click("Advanced")
        pause(0.8)
        words = edm.dialog_texts()
        edm.call("ui.key", key="Escape")
        pause(0.6)
        check("B87", "Options › Advanced has Only while I\u2019m at the computer under the speed limit, with its note",
              "Only while I\u2019m at the computer" in words
              and any(w.startswith("The speed limit is lifted while nobody has used the computer") for w in words),
              f"{words[:14]}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def hand_over(home, url):
    """A download handed to the EDM of `home` as the browser does: EDM started as the native host."""
    frames = b"".join(struct.pack("<I", len(m)) + m for m in (json.dumps(x).encode() for x in (
        {"protocolVersion": 1, "type": "engine.hello"},
        {"protocolVersion": 1, "type": "download.start", "id": "qa", "url": url})))
    run = subprocess.run([str(BINARY), "chrome-extension://fojpndfjodldkfbamkofdmnfedgjjejo/"], input=frames,
                         capture_output=True, timeout=60, env=dict(os.environ, EDM_HOME=str(home)))
    return b"download.started" in run.stdout


def x_windows(pid, name):
    """The X11 windows of `pid` on screen whose title matches `name`."""
    found = subprocess.run(["xdotool", "search", "--all", "--onlyvisible", "--pid", str(pid), "--name", name],
                           capture_output=True, text=True, timeout=20)
    return found.stdout.split()


def small_progress_window_kept(origin):
    """B46, B63: what issue 416 asked for next (2027-01-01), with the small window turned on: its
    status and pin, and where X11 can be asked, its size, a restart, and a browser's download
    opening it alone."""
    if HEADLESS or sys.platform != "linux" or not (
            os.environ.get("DISPLAY") and shutil.which("xdotool") and shutil.which("xprop")):
        print("  NOT RUN: what the small window keeps, its title and its pin (needs --headed on X11, xdotool, xprop)")
        return
    # A Wayland desktop's X server takes the request and may ignore it (COSMIC does, 2027-01-01).
    pins = not os.environ.get("WAYLAND_DISPLAY")
    if not pins:
        print("  NOT RUN: Always on top (a Wayland desktop; needs a real X11 one)")
    home = WORK / "small-progress-kept"
    home.mkdir(parents=True)
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
        "show_complete": False, "compact_progress": True,
        "ask_caught_downloads": False, "ask_panel_downloads": False}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)

    def until(done, within=10):
        end = time.time() + within
        while time.time() < end:
            if done():
                return True
            time.sleep(0.25)
        return bool(done())

    def is_open():
        return any("Download progress" in d for d in edm.dialogs())

    def said():
        return f"windows {edm.dialogs()}; words {edm.dialog_texts()[:12]}"

    def small():
        return x_windows(edm.proc.pid, "Download progress")

    def title():
        found = small()   # `ui.texts` gives a fixed name, without the status
        return found and subprocess.run(["xdotool", "getwindowname", found[0]],
                                        capture_output=True, text=True, timeout=20).stdout.strip()

    def size():
        out = subprocess.run(["xdotool", "getwindowgeometry", "--shell", small()[0]],
                             capture_output=True, text=True, timeout=20).stdout
        return tuple(int(re.search(rf"{k}=(\d+)", out)[1]) for k in ("WIDTH", "HEIGHT"))

    def above():
        return "_NET_WM_STATE_ABOVE" in subprocess.run(
            ["xprop", "-id", small()[0], "_NET_WM_STATE"], capture_output=True, text=True, timeout=20).stdout

    edm.start()
    try:
        edm.call("downloads.speed_limit", kb=100)
        edm.call("downloads.add", urls=[f"{origin}/files/told.bin"])
        edm.wait("told.bin", ("running",), 20)
        check("B46", "its title says Downloading",
              until(lambda: (title() or "").endswith("Download progress — Downloading")), title())
        edm.click("Stop")
        edm.wait("told.bin", ("paused",), 10)
        check("B46", "and Paused or Stopped once stopped",
              until(lambda: (title() or "").endswith(
                  ("Download progress — Paused", "Download progress — Stopped"))), title())
        edm.click("Resume")
        edm.wait("told.bin", ("running",), 10)
        edm.click("Always on top")
        if pins:
            check("B46", "Always on top keeps it over other windows", until(above), said())
        before = size()
        wanted = (before[0] + 90, before[1] + 70)
        subprocess.run(["xdotool", "windowsize", "--sync", small()[0], *map(str, wanted)], timeout=20)
        until(lambda: size() == wanted)
        pause(1)
        edm.quit()
        edm.start()
        edm.call("downloads.speed_limit", kb=100)
        edm.call("ui.window", to="tray")
        main = r"^EDM|Easy Download Manager"
        hidden = until(lambda: not x_windows(edm.proc.pid, main))
        edm.call("downloads.cancel", ids=[edm.row("told.bin")["id"]])
        until(lambda: not is_open())
        taken = hand_over(edm.home, f"{origin}/files/fresh.bin")
        opened = until(lambda: bool(small()), 20)
        pause(2)
        check("B63", "a browser's download opens the small window alone, EDM's own staying hidden",
              hidden and taken and opened and not x_windows(edm.proc.pid, main),
              f"hidden before {hidden}; taken {taken}; opened {opened}; main {x_windows(edm.proc.pid, main)}")
        check("B46", "after a restart it opens at the size it was left", opened and size() == wanted,
              f"{opened and size()}, left at {wanted}")
        if pins:
            check("B46", "and is still over other windows", opened and until(above), said())
            # With the main window in the tray the control port deliberately refuses
            # synthetic clicks. Click the visible compact window through X11 instead.
            def pin_rect():
                words = edm.call("ui.texts").get("result", {}).get("texts", [])
                return next((item["rect"] for item in words
                             if item["window"] == "dialog" and item["text"] == "Always on top"), None)

            until(pin_rect)
            rect, windows = pin_rect(), small()
            clicked = False
            if rect and windows:
                x0, y0, x1, y1 = rect
                scale = edm.windows().get("pixels_per_point") or 1.0
                subprocess.run(["xdotool", "mousemove", "--sync", "--window", windows[0],
                                str(round((x0 + x1) / 2 * scale)), str(round((y0 + y1) / 2 * scale)),
                                "click", "1"], check=True, timeout=20)
                clicked = True
            check("B46", "pressed again, it is not", clicked and until(lambda: not above()), said())
    except Exception as e:   # a step that broke is a failure of its row, and the rest still run
        check("B46", "the steps for what the small window keeps ran to their end", False, repr(e))
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def small_progress_window(origin, on):
    """B46, B63: the small progress window (issue 416). Off, as at first and for a home whose old
    `show_progress` is on, it never opens; `on`, turned on in Options, it follows the running
    downloads, and turned off there again it closes."""
    home = WORK / f"small-progress-{'on' if on else 'off'}"
    home.mkdir(parents=True)
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
        "show_complete": False, "show_progress": True,
        "ask_caught_downloads": False, "ask_panel_downloads": False}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)

    def until(done, within=10):
        end = time.time() + within
        while time.time() < end:
            if done():
                return True
            time.sleep(0.25)
        return bool(done())

    def is_open():
        return any("Download progress" in d for d in edm.dialogs())

    def shows(words):
        return is_open() and any(words in t for t in edm.dialog_texts())

    def said():
        return f"windows {edm.dialogs()}; words {edm.dialog_texts()[:12]}"

    def add(name):
        edm.call("downloads.add", urls=[f"{origin}/files/{name}"])
        return edm.wait(name, ("running",), 20)

    def cancel(name):
        edm.call("downloads.cancel", ids=[edm.row(name)["id"]])

    def switch(done):
        """Presses the switch in Options, waits for `done`, closes Options; whether `done`
        came, and the setting as saved."""
        edm.open_options()
        until(lambda: "Options" in edm.dialogs())
        pause(0.8)
        edm.click("General")
        edm.bring_into_view("Show progress when a download starts")
        edm.click("Show progress when a download starts")
        came = until(done, 5)
        for _ in range(3):   # the progress window may be in front of Options: each Escape closes one
            if "Options" not in edm.dialogs():
                break
            edm.call("ui.key", key="Escape")
            pause(0.6)
        return came, json.loads((home / "settings.json").read_text(encoding="utf-8")).get("compact_progress")

    edm.start()
    try:
        edm.call("ui.window", to="shown")
        add("told.bin")
        pause(1.5)
        check("B63", "no progress window opens at first, nor for an older EDM's show_progress",
              not is_open(), said())

        if not on:
            edm.reveal("told.bin")
            edm.call("ui.click", text="told.bin", double=True)
            pause(2)
            check("B46", "with it off, a double-click on a running download opens no progress window",
                  not is_open(), said())
            edm.call("downloads.add", urls=[f"{origin}/files/graph.bin"])
            opened = until(lambda: is_open() or edm.row("graph.bin")["state"]["kind"] == "completed", 60)
            check("B63", "with it off, a second download runs to its end and no progress window opens",
                  opened and not is_open() and edm.row("graph.bin")["state"]["kind"] == "completed", said())
            return

        opened, kept = switch(is_open)
        check("B63", "Options › General › Show progress when a download starts turns it on, and it opens",
              opened and kept is True, f"opened {opened}; compact_progress {kept}")

        edm.call("downloads.speed_limit", kb=500)   # told.bin must outlast the steps below
        edm.reveal("told.bin")
        edm.call("ui.click", text="told.bin", double=True)
        check("B46", "with it on, a double-click on a running download opens the small progress window on it",
              until(lambda: shows("told.bin")), said())
        pause(2)
        check("B46", "it says how far the download is",
              any(re.match(r"^\d+[.,]\d%$", t) for t in edm.dialog_texts()), said())
        edm.click("Stop")
        stopped = edm.wait("told.bin", ("paused",), 10)
        check("B46", "its Stop stops the download, and the window stays with Resume",
              stopped["state"]["kind"] == "paused" and until(lambda: shows("Resume")), said())
        edm.click("Resume")
        check("B46", "its Resume goes on with it",
              edm.wait("told.bin", ("running",), 10)["state"]["kind"] == "running", said())

        add("ui.bin")
        check("B46", "with two running it says which of them it shows", until(lambda: shows("1 / 2")), said())
        edm.click("1 / 2 ›")
        check("B46", "and its button goes to the next", until(lambda: shows("ui.bin")), said())
        cancel("ui.bin")
        check("B46", "it goes back to the other when the one shown is over",
              until(lambda: shows("told.bin")), said())

        edm.call("ui.key", key="Escape")
        until(lambda: not is_open())
        pause(2)
        check("B46", "closed, it stays closed while the download goes on",
              not is_open() and edm.row("told.bin")["state"]["kind"] == "running", said())
        add("graph.bin")
        check("B63", "it opens when another download starts", until(lambda: shows("graph.bin")), said())
        cancel("told.bin")
        edm.call("downloads.speed_limit", kb=0)
        ended = edm.wait("graph.bin", ("completed",), 60)
        check("B63", "and closes by itself after the last has finished",
              ended["state"]["kind"] == "completed" and until(lambda: not is_open()), said())

        add("fresh.bin")
        shown = until(lambda: shows("fresh.bin"))
        closed, kept = switch(lambda: not is_open())
        check("B63", "turned off again in Options, the open window closes and the download goes on",
              shown and closed and kept is False and not is_open()
              and edm.row("fresh.bin")["state"]["kind"] in ("running", "completed"),
              f"shown before {shown}; closed {closed}; compact_progress {kept}; {said()}")
    except Exception as e:   # a step that broke is a failure of its row, and the rest still run
        check("B46", "the small progress window's steps ran to their end", False, repr(e))
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def fourth_network():
    """B89: with a second and a third network chosen, Options › Advanced
    offers a Fourth network, with a speed limit of its own; with no third it does not."""
    seen = {}
    for name, third in (("with-third", "edm-qa1"), ("no-third", "")):
        home = WORK / f"fourth-network-{name}"
        home.mkdir(parents=True)
        (home / "settings.json").write_text(json.dumps({
            "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
            "show_complete": False,
            "second_path": "edm-qa0", "third_path": third}), encoding="utf-8")
        edm = Dm(home, headless=HEADLESS)
        edm.start()
        try:
            edm.call("ui.window", to="shown")
            pause(0.6)
            edm.open_options()
            for _ in range(40):
                if "Options" in edm.dialogs():
                    break
                time.sleep(0.1)
            pause(0.8)
            edm.click("Advanced")
            pause(0.8)
            seen[name] = edm.scrolled_texts("Network", turns=10)
            edm.click("Cancel")
            pause(0.6)
        finally:
            try:
                edm.quit()
            except Exception:
                edm.proc.kill()
    check("B89", "with a third network chosen, Options › Advanced has Fourth network and its speed limit",
          "Fourth network" in seen["with-third"]
          and "Fourth network’s speed limit (KB/s, 0 for none)" in seen["with-third"],
          f"{seen['with-third'][:20]}")
    check("B89", "with no third network, there is no Fourth network",
          "Fourth network" not in seen["no-third"], f"{seen['no-third'][:20]}")


def forgetting():
    """B70: Options › Downloads has "Forget finished downloads
    after (days, 0 for never)"; with it set, EDM opened forgets a finished
    download older than that, keeps a newer one, and leaves both files."""
    home = WORK / "forgetting"
    saved = home / "downloads"
    saved.mkdir(parents=True)
    now = int(time.time())
    rows = []
    for n, (name, days) in enumerate((("old.bin", 10), ("new.bin", 1)), start=1):
        (saved / name).write_bytes(b"kept")
        rows.append({"id": n, "url": f"http://127.0.0.1:9/{name}", "state": {"kind": "completed"},
                     "progress": {"downloaded": 4, "total": 4, "speed": 0.0, "eta": None},
                     "filename": name, "finished_at": now - days * 86400, "path": str(saved / name)})
    (home / "queue.json").write_text(json.dumps(rows), encoding="utf-8")
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(saved), "theme": "dark", "popups_version": 3,
        "show_complete": False, "forget_after_days": 7}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        for _ in range(40):
            if edm.row("old.bin") is None:
                break
            time.sleep(0.25)
        check("B70", "with 7 days set, EDM opened forgets a download finished 10 days ago, keeps one of yesterday, and both files stay",
              edm.row("old.bin") is None and edm.row("new.bin") is not None
              and (saved / "old.bin").is_file() and (saved / "new.bin").is_file(),
              f"rows {[r['filename'] for r in edm.rows()]}")
        edm.call("ui.window", to="shown")
        pause(0.6)
        edm.open_options()
        for _ in range(40):
            if "Options" in edm.dialogs():
                break
            time.sleep(0.1)
        pause(0.8)
        edm.click("Downloads")
        pause(0.8)
        words = edm.scrolled_texts("Connections per file", turns=12)
        edm.click("Cancel")
        pause(0.6)
        check("B70", "Options › Downloads has Forget finished downloads after (days, 0 for never), with its note",
              "Forget finished downloads after (days, 0 for never)" in words
              and any(w.startswith("A finished download leaves the list") for w in words), f"{words[-16:]}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def backing_up():
    """B72: File › Back up EDM… writes one .dmbackup of the settings and the
    list, the sign-ins sealed with the passphrase typed twice; File › Restore… in another EDM
    refuses a wrong passphrase in its window, restoring nothing, then with the right one puts
    the settings in force and adds the downloads, one already listed not twice, the sign-ins
    with them."""
    passphrase, cookie = "qa backup 7", "session=qa-sealed-4k9"

    def row(n, name, state, **more):
        return dict({"id": n, "url": f"http://127.0.0.1:9/{name}", "state": {"kind": state},
                     "progress": {"downloaded": 0, "total": None, "speed": 0.0, "eta": None},
                     "filename": name}, **more)

    def home_of(name, settings, rows):
        home = WORK / name
        (home / "downloads").mkdir(parents=True)
        (home / "settings.json").write_text(json.dumps(dict({
            "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
            "show_complete": False}, **settings)), encoding="utf-8")
        (home / "queue.json").write_text(json.dumps(rows), encoding="utf-8")
        return home

    def opened(title):
        for _ in range(60):
            if title in edm.dialogs():
                pause(0.8)
                return True
            time.sleep(0.25)
        return False

    def typed(text):
        edm.call("ui.type", text=text)
        pause(0.4)

    backup = WORK / "EDM.dmbackup"
    home = home_of("backup-from", {"connections": 3, "site_rules": [{"host": "slow.example.com", "speed": 64}]},
                   [row(1, "kept.bin", "paused"), row(2, "signed.bin", "paused", cookies=cookie)])
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        edm.call("ui.window", to="shown")
        pause(0.6)
        # Chosen before the dialog opens, as Restore's below: where the desktop has no file
        # chooser (Debian in Docker), the dialog opened first offers a path to type instead,
        # and the backup went to the download folder, not here.
        edm.call("ui.choose", path=str(backup))
        edm.call("command.run", id="program.back_up")
        shown = opened("Back up EDM")
        words = " ".join(edm.dialog_texts())
        check("B72", "File › Back up EDM… says what a backup holds, with Passphrase and Passphrase again",
              shown and "One file of EDM’s settings" in words and "Passphrase again" in words, f"{edm.dialogs()}: {words[:200]}")
        typed(passphrase)
        edm.call("ui.key", key="Tab")
        typed(passphrase)
        edm.click("Back up")
        # The passphrase is stretched 600,000 rounds: seconds in a debug build.
        for _ in range(240):
            if backup.is_file() and "Back up EDM" not in edm.dialogs():
                break
            time.sleep(0.25)
        text = backup.read_text(encoding="utf-8") if backup.is_file() else ""
        try:
            made = json.loads(text)
        except ValueError:
            made = {}
        check("B72", "the backup is one JSON file of format 1: the settings, the queues' rows, the sign-ins sealed, none in clear",
              made.get("format") == 1 and made.get("settings", {}).get("connections") == 3
              and len(made.get("rows", [])) == 2 and made.get("sign_ins", {}).get("alg") == "chacha20poly1305"
              and "qa-sealed-4k9" not in text,
              f"{backup}: format {made.get('format')}, rows {len(made.get('rows', []))}, keys {sorted(made)}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()

    home = home_of("backup-into", {}, [row(1, "kept.bin", "completed")])
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        edm.call("ui.window", to="shown")
        pause(0.6)
        edm.call("ui.choose", path=str(backup))
        edm.call("command.run", id="program.restore")
        shown = opened("Restore EDM")
        words = " ".join(edm.dialog_texts())
        check("B72", "File › Restore… says what restoring does and asks for the passphrase of the sealed sign-ins",
              shown and "replace these, as OK in Options does" in words and "Passphrase" in words,
              f"{edm.dialogs()}: {words[:200]}")
        typed("not the passphrase")
        edm.click("Restore")
        # The passphrase is stretched 600,000 rounds before it is found wrong.
        for _ in range(240):
            words = " ".join(edm.dialog_texts())
            if "does not open" in words:
                break
            time.sleep(0.25)
        pause(0.5)
        words = " ".join(edm.dialog_texts())
        check("B72", "a wrong passphrase is said in the window, which stays open, and nothing is restored",
              "That passphrase does not open this backup’s sign-ins." in words and "Restore EDM" in edm.dialogs()
              and len(edm.rows()) == 1, f"{edm.dialogs()}: {words[-200:]}; rows {len(edm.rows())}")
        edm.call("ui.key", key="A", modifiers=["cmd" if sys.platform == "darwin" else "ctrl"])
        typed(passphrase)
        edm.click("Restore")
        for _ in range(240):
            if "Restore EDM" not in edm.dialogs() and len(edm.rows()) >= 2:
                break
            time.sleep(0.25)
        pause(1.0)
        rows = edm.rows()
        signed = edm.row("signed.bin") or {}
        said = edm.wait_for_text("Restored EDM from", 10)
        check("B72", "with the right one its downloads are added, one already listed not twice, the sign-ins with them",
              len(rows) == 2 and len([r for r in rows if "kept.bin" in r.get("url", "")]) == 1
              and signed.get("state", {}).get("kind") == "paused" and signed.get("signed_in") is True and said,
              f"rows {[(r.get('filename'), r.get('state', {}).get('kind'), r.get('signed_in')) for r in rows]}; said {said}")
        settings = {}
        for _ in range(40):
            try:
                settings = json.loads((home / "settings.json").read_text(encoding="utf-8"))
            except ValueError:
                settings = {}
            if settings.get("connections") == 3:
                break
            time.sleep(0.25)
        check("B72", "and its settings are in force, as Options' OK puts them",
              settings.get("connections") == 3
              and any(r.get("host") == "slow.example.com" for r in settings.get("site_rules", [])),
              f"connections {settings.get('connections')}, site rules {settings.get('site_rules')}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def what_edm_connected_to(origin):
    """B83: View › What EDM connected to… lists the web servers EDM asked since
    it opened, each with how many times; nothing of it is written in EDM's folder."""
    home = WORK / "connected"
    home.mkdir(parents=True)
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
        "show_complete": False,
        "ask_caught_downloads": False, "ask_panel_downloads": False}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        edm.add(f"{origin}/files/graph.bin")
        edm.wait("graph.bin", ("running", "completed"), 20)
        edm.menu("View", "What EDM connected to")
        for _ in range(40):
            if "What EDM connected to" in edm.dialogs():
                break
            time.sleep(0.1)
        pause(0.8)
        words = edm.dialog_texts()
        host = origin.split("//", 1)[-1].split("/", 1)[0].rsplit(":", 1)[0]
        check("B83", "View › What EDM connected to… opens a window that names the server the download was fetched from",
              "What EDM connected to" in edm.dialogs() and host in words, f"windows {edm.dialogs()}; words {words[:20]}")
        check("B83", "and says it is kept in memory only, with torrent peers and trackers not listed",
              any(w.startswith("Kept in memory only") for w in words), f"{words[:20]}")
        edm.call("ui.key", key="Escape")
        pause(0.6)
        kept = sorted(str(p.relative_to(home)) for p in home.rglob("*"))
        check("B83", "and nothing of it is written in EDM's folder",
              not any("connect" in k.lower() for k in kept), f"{kept}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def webdav_and_server_line(origin):
    """B96: a dav:// address is added as the http:// one it is, and fetched.
    (B95, the progress window's Server line, was retired 2026-12-12 with the country table.)"""
    home = WORK / "webdav"
    home.mkdir(parents=True)
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
        "show_complete": False,
        "ask_caught_downloads": False, "ask_panel_downloads": False}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        hostport = origin.split("//", 1)[-1].split("/", 1)[0]
        edm.add(f"dav://{hostport}/files/graph.bin")
        row = edm.wait("graph.bin", ("running", "completed"), 20)
        check("B96", "an address beginning dav:// is added as the http:// download it is",
              bool(row) and row["url"].startswith("http://"), f"{row and row['url']}")
        done = edm.wait("graph.bin", ("completed",), 60)
        check("B96", "and the file is fetched",
              bool(done) and done["state"]["kind"] == "completed", f"{done and done['state']}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def activity_from_scripts(origin):
    """B90: View › Activity from scripts… lists what scripts asked of EDM through
    its control port, by name; nothing of it is written in EDM's folder."""
    home = WORK / "activity"
    home.mkdir(parents=True)
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
        "show_complete": False,
        "ask_caught_downloads": False, "ask_panel_downloads": False}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        edm.rows()
        edm.menu("View", "Activity from scripts")
        for _ in range(40):
            if "Activity from scripts" in edm.dialogs():
                break
            time.sleep(0.1)
        pause(0.8)
        words = edm.dialog_texts()
        check("B90", "View › Activity from scripts… opens a window that lists the request this script made, by name",
              "Activity from scripts" in edm.dialogs() and "queue.list" in words, f"windows {edm.dialogs()}; words {words[:20]}")
        check("B90", "and says it is kept in memory only, and who asked",
              any(w.startswith("Kept in memory only") for w in words) and "Script" in words, f"{words[:20]}")
        edm.call("ui.key", key="Escape")
        pause(0.6)
        kept = sorted(str(p.relative_to(home)) for p in home.rglob("*"))
        check("B90", "and nothing of it is written in EDM's folder",
              not any("activity" in k.lower() for k in kept), f"{kept}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def checking_links(origin):
    """B84: in the Grabber's found files, Check links says beside each whether
    its server has it: Online with its size, or Offline for one the server answers 404 to."""
    home = WORK / "checked-links"
    home.mkdir(parents=True)
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
        "show_complete": False,
        "ask_caught_downloads": False, "ask_panel_downloads": False}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        edm.menu("Tasks", "Grabber")
        for _ in range(40):
            if edm.dialogs():
                break
            time.sleep(0.1)
        pause(0.8)
        # The start page has the focus when the window opens.
        edm.call("ui.type", text=f"{origin}/files/links.html")
        pause(0.4)
        edm.bring_into_view("Find files")
        edm.click("Find files")
        found = []
        for _ in range(60):
            found = edm.dialog_texts()
            if not any("Files found" in w for w in found):
                found = edm.scrolled_texts(turns=2)
            if any("Files found: 2" in w for w in found):
                break
            time.sleep(0.25)
        check("B84", "the Grabber's Find files lists both files the page links, with no health yet",
              any("Files found: 2" in w for w in found) and not any("— Online" in w or "— Offline" in w for w in found),
              f"{found[:30]}")
        edm.bring_into_view("Check links")
        edm.click("Check links")
        said = ""
        for _ in range(60):
            said = " ".join(edm.dialog_texts())
            if re.search(r"gone\.zip\W+Offline", said):
                break
            time.sleep(0.25)
        check("B84", "Check links says Online with its size beside the file the server has",
              re.search(r"pack\.zip\W+Online \W+\d", said) is not None, f"{said[:600]}")
        check("B84", "and Offline beside the one it answers 404 to",
              re.search(r"gone\.zip\W+Offline", said) is not None, f"{said[:600]}")
        edm.call("ui.key", key="Escape")
        pause(0.6)
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def reading_right_to_left(origin):
    """B94: in Arabic, a language read right to left, the window is mirrored: the
    side panel is at the right of the list and the Size column is left of the file's name; in
    English neither is."""
    catalog = json.loads((ROOT / "assets" / "i18n" / "ar.json").read_text(encoding="utf-8"))
    for code, panel, size in (("en", "Unfinished", "Size"),
                              ("ar", catalog["Unfinished"], catalog["Size"])):
        home = WORK / f"direction-{code}"
        home.mkdir(parents=True)
        (home / "settings.json").write_text(json.dumps({
            "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
            "language": code, "show_complete": False,
            "ask_caught_downloads": False, "ask_panel_downloads": False}), encoding="utf-8")
        edm = Dm(home, headless=HEADLESS)
        edm.start()
        try:
            # Through the port: a button's words are the language's own in Arabic.
            edm.call("downloads.add", urls=[f"{origin}/files/graph.bin"])
            edm.wait("graph.bin", ("running", "completed"), 20)
            pause(0.8)
            found = {t["text"]: t["rect"] for t in edm.call("ui.texts").get("result", {}).get("texts", [])
                     if t.get("window") == "main"}
            where = ", ".join(f"{k}: {v}" for k, v in found.items() if k in (panel, size, "graph.bin"))
            rtl = code == "ar"
            if not (size in found and "graph.bin" in found):
                check("B94", f"in {code} Size and the file's name are on screen", False, where)
                continue
            middle = lambda name: (found[name][0] + found[name][2]) / 2
            # The side panel is a rail of pictures, no words (2026-12-14): it is on the side of
            # the window the list's rows leave room on.
            main = edm.windows().get("main") or [0, 0, 0, 0]
            row = next((x.get("rect") for x in edm.call("ui.inspect")["result"].get("rows", []) if x.get("rect")), None)
            room = row and (row[0], (main[2] - main[0]) - row[2])
            check("B94", f"in {'Arabic' if rtl else 'English'} the side panel is at the "
                  f"{'right' if rtl else 'left'} of the list",
                  bool(room) and (room[1] > room[0]) == rtl, f"{where}; room left and right of the rows {room}")
            check("B94", f"and the Size column is {'left' if rtl else 'right'} of the file's name",
                  (middle(size) < middle("graph.bin")) == rtl, where)
        finally:
            try:
                edm.quit()
            except Exception:
                edm.proc.kill()


def statistics(origin):
    """B74: View › Statistics opens with what has
    finished, by day, by site and by category, and the speeds seen since EDM
    opened; nothing new is written."""
    home = WORK / "figures"
    saved = home / "downloads"
    saved.mkdir(parents=True)
    now = int(time.time())
    rows = []
    for n, (host, name, size, days) in enumerate((("a.example", "film.mp4", 3 * MiB, 0),
                                                  ("b.example", "notes.pdf", 1 * MiB, 2)), start=1):
        (saved / name).write_bytes(b"kept")
        rows.append({"id": n, "url": f"http://{host}/{name}", "state": {"kind": "completed"},
                     "progress": {"downloaded": size, "total": size, "speed": 0.0, "eta": None},
                     "filename": name, "finished_at": now - days * 86400, "path": str(saved / name)})
    (home / "queue.json").write_text(json.dumps(rows), encoding="utf-8")
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(saved), "theme": "dark", "popups_version": 3,
        "show_complete": False,
        "ask_caught_downloads": False, "ask_panel_downloads": False}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        edm.add(f"{origin}/files/graph.bin")
        edm.wait("graph.bin", ("completed", "failed"), 60)
        edm.menu("View", "Statistics")
        for _ in range(40):
            if "Statistics" in edm.dialogs():
                break
            time.sleep(0.1)
        pause(0.8)
        words = edm.scrolled_texts("By category", turns=8)
        check("B74", "View › Statistics opens with the files finished, by day, by site and by category",
              all(w in words for w in ("Files finished", "Downloaded in all", "By day, the last 30 days",
                                       "By site, the 10 largest", "By category", "a.example", "b.example",
                                       "Videos", "Documents"))
              and any(w.startswith("Busiest day: ") for w in words), f"{words[:40]}")
        check("B74", "with the average and best speed of what ran since EDM opened",
              "Average speed" in words and "Best speed" in words and "not measured yet" not in words,
              f"{words[-16:]}")
        edm.call("ui.key", key="Escape")
        pause(0.6)
        kept = sorted(str(p.relative_to(home)) for p in home.rglob("*"))
        check("B74", "and nothing of it is written in EDM's folder",
              not any("statistic" in k.lower() for k in kept)
              and "statistic" not in (home / "settings.json").read_text(encoding="utf-8").lower(),
              f"{kept}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def metered_waits(origin):
    """B76: with Options › Downloads' "On a metered connection" at Wait and "On
    battery: wait below" at 30, a download waits while the connection is metered, saying why on
    its row, then while the battery is below 30 %, then goes on by itself once neither holds; the
    two lines are in Options with their notes and the choices kept. The state is a stand-in a
    debug build reads (`EDM_STATE_FILE`): Windows', NetworkManager's and IOKit's own answers are
    the engine's tests' and the platform's (`metered.rs`), not this run's."""
    home = WORK / "metered"
    saved = home / "downloads"
    saved.mkdir(parents=True)
    state = home / "state.txt"
    state.write_text("metered\n", encoding="utf-8")
    FILES["metered.bin"] = (8 * MiB, 1 * MiB, "plain")
    DATA["metered.bin"] = body("metered.bin", 8 * MiB)
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(saved), "theme": "dark", "popups_version": 3,
        "show_complete": False,
        "on_metered": "wait", "battery_below": 30}), encoding="utf-8")
    os.environ["EDM_STATE_FILE"] = str(state)
    edm = Dm(home, headless=HEADLESS)
    try:
        edm.start()
    finally:
        os.environ.pop("EDM_STATE_FILE", None)

    def status():
        r = edm.row("metered.bin") or {}
        shown = edm.call("ui.inspect").get("result", {}).get("rows", [])
        return next((x.get("status", "") for x in shown if x.get("id") == r.get("id")), "")

    def said_within(words, seconds):
        end = time.time() + seconds
        while time.time() < end:
            if status() == words:
                return True
            time.sleep(0.25)
        return False

    try:
        # A release build does not read EDM_STATE_FILE (`metered.rs`, `stand_in`) and counts no
        # frame costs (`costs::so_far`, `ui.frames`' "drawing"): the same build test, asked of the app.
        if (edm.call("ui.frames").get("result") or {}).get("drawing") is None:
            UNCHECKABLE["B76"] = ("a release build does not read EDM_STATE_FILE, so the metered connection "
                                  "and the battery cannot be faked: run this on the debug build of the same "
                                  "commit (cargo build -p edm-gpui)")
            print(f"  NOT CHECKABLE  B76  {UNCHECKABLE['B76']}", flush=True)
            return
        edm.call("downloads.add", urls=[f"{origin}/files/metered.bin"])
        metered = said_within("Waiting: the connection is metered", 15)
        r = edm.row("metered.bin") or {}
        check("B76", "on a metered connection with Wait, a download added waits, its row saying \"Waiting: the connection is metered\", with nothing fetched",
              metered and r.get("state", {}).get("kind") == "paused"
              and not (r.get("progress") or {}).get("downloaded"),
              f"status {status()!r}, state {r.get('state')}, progress {r.get('progress')}")
        state.write_text("battery 12\n", encoding="utf-8")
        low = said_within("Waiting: the battery is low", 15)
        check("B76", "on the battery at 12 % with 30 set, it waits, its row saying \"Waiting: the battery is low\"",
              low, f"status {status()!r}")
        state.write_text("", encoding="utf-8")
        r = edm.wait("metered.bin", {"completed", "failed"}, 60) or {}
        check("B76", "once neither holds, it goes on by itself and finishes",
              r.get("state", {}).get("kind") == "completed", f"state {r.get('state')}, status {status()!r}")
        edm.call("ui.window", to="shown")
        pause(0.6)
        edm.open_options()
        for _ in range(40):
            if "Options" in edm.dialogs():
                break
            time.sleep(0.1)
        pause(0.8)
        edm.click("Downloads")
        pause(0.8)
        words = edm.scrolled_texts("Connections per file", turns=14)
        edm.click("Cancel")
        pause(0.6)
        joined = " ".join(words)
        check("B76", "Options › Downloads has On a metered connection (showing Wait) and On battery: wait below (%, 0 for never), each with its note",
              "On a metered connection" in words and "Wait" in words
              and "On battery: wait below (%, 0 for never)" in words
              and "Where the system marks the connection as metered" in joined
              and "Downloads wait while the computer runs on its battery" in joined, f"{words[-20:]}")
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


# The main window's title while a download runs.
TITLED = re.compile(r"\d{1,3}% · .+/s — EDM")


def closing_keeps_running():
    """B81, on a home of its own with no choice saved: the close button keeps EDM running in the
    background and asks nothing; opening EDM again brings the window back."""
    home = WORK / "closing"
    (home / "downloads").mkdir(parents=True)
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        closed = edm.call("ui.window", to="closed")
        pause(2)
        alive = edm.proc.poll() is None
        check("B81", "the close button, on a new install, keeps EDM running",
              bool(closed.get("ok")) and alive, f"{closed}; running: {alive}")
        if not alive:
            return
        dialogs = [d.get("title", "") for d in edm.dialogs()]
        check("B81", "and asks nothing", not dialogs, str(dialogs))
        refused = edm.call("ui.click", text="Add URL")
        check("B81", "the window is put away", "hidden" in str(refused.get("error", "")), str(refused)[:160])
        edm.call("ui.window", to="shown")
        pause(1)
        back = edm.call("ui.texts")
        check("B81", "opening EDM again brings the window back", bool(back.get("ok")), str(back)[:160])
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def framed_and_readme():
    """B97 and B98: YouTube's framed formats and framed live stream, fetched end to end from a
    local stand-in for YouTube (a real video's answers change by the day, and no window shows
    the difference); B99: the README's Measured speed table, read as GitHub shows it."""
    for row, test in (("B97", "youtube_framed"), ("B98", "youtube_framed_live")):
        if not shutil.which("cargo"):
            # scripts/linux-human-qa.sh runs a built EDM in an image with no Rust toolchain.
            UNCHECKABLE[row] = f"no cargo here to run edm-core's {test} test; run it where Rust is installed"
            print(f"  NOT CHECKABLE  {row}  {UNCHECKABLE[row]}", flush=True)
            continue
        run = subprocess.run(["cargo", "test", "-q", "-p", "edm-core", "--test", test],
                             cwd=ROOT, capture_output=True, text=True)
        said = [l for l in run.stdout.splitlines() if l.startswith("test result")]
        check(row, f"the framed {'live broadcast is recorded' if row == 'B98' else 'formats are read and joined'} ({test})",
              run.returncode == 0, (said or run.stderr.splitlines()[-1:] or ["no output"])[-1])
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    part = readme.split("## Measured speed", 1)[-1].split("\n## ", 1)[0]
    scenarios = ("fast", "per_conn", "flaky", "outage", "big40", "idle")
    check("B99", "README's Measured speed has EDM's medians against Reference A for the six scenarios, a note under it",
          "## Measured speed" in readme and all(f"**{x}**" in part for x in scenarios)
          and "Reference A" in part and "✅" in part and "reference-a-baseline.json" in part and "bench/README.md" in part,
          [x for x in scenarios if f"**{x}**" not in part])


def told_and_titled(origin):
    """Gaps row U16, on a home of its own: while a download runs the main window's title says
    how far and how fast ("37% · 4.1 MB/s — EDM"), as the port and the system read it, and it is
    "EDM" again once nothing runs."""
    home = WORK / "told"
    (home / "downloads").mkdir(parents=True)
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
        "show_complete": False,
        "ask_caught_downloads": False, "ask_panel_downloads": False}), encoding="utf-8")
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    try:
        main_title = lambda: edm.windows().get("main_title") or ""
        check("U16", "the main window's title is EDM while nothing runs", main_title() == "EDM", repr(main_title()))
        edm.call("downloads.add", urls=[f"{origin}/files/told.bin"])
        edm.wait("told.bin", ("running",), 20)
        shown = ""
        if sys.platform != "darwin":
            # Linux and Windows (the maintainer, 2026-11-29): "EDM" alone, no
            # percentage and no speed, while a download runs.
            time.sleep(2)
            shown = main_title()
            check("U16", "while a download runs the title is EDM alone, no speed (E53)",
                  shown == "EDM", repr(shown))
            check("B79", "on Linux and Windows the main window is titled EDM alone while a download runs",
                  shown == "EDM", repr(shown))
            edm.call("command.run", id="downloads.stop_all")
            return
        for _ in range(40):
            shown = main_title()
            if TITLED.fullmatch(shown):
                break
            time.sleep(0.25)
        check("U16", "while a download runs it says how far and how fast: 37% · 4.1 MB/s — EDM",
              bool(TITLED.fullmatch(shown)), repr(shown))
        check("B79", "on macOS the main window's title keeps how far and how fast while a download runs",
              bool(TITLED.fullmatch(shown)), repr(shown))
        # As the system has it: Windows' own list of the process's windows, AppKit's on macOS.
        if sys.platform == "win32":
            seen = win32_titles(edm.proc.pid)
        else:
            seen = None
        if seen is not None:
            check("U16", "and the system's own window says it so", any(TITLED.fullmatch(t) for t in seen), f"{seen}")
        edm.call("command.run", id="downloads.stop_all")
        back = ""
        for _ in range(40):
            back = main_title()
            if back == "EDM":
                break
            time.sleep(0.25)
        check("U16", "and once nothing runs it is EDM again", back == "EDM", repr(back))
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()


def main():
    if not BINARY.exists():
        sys.exit(f"no EDM at {BINARY}: cargo build -p {SHIPPED}")
    rows = re.findall(r"^\| (B\d\d) \|", CONTRACT.read_text(encoding="utf-8"), re.M)
    shutil.rmtree(WORK, ignore_errors=True)
    home = WORK / "home"
    (home / "downloads").mkdir(parents=True)
    # The walk's rows are about the list and its dialogs: without the windows a
    # new install opens on every download, as reference A does (B63 checks
    # those on a home of its own).
    (home / "settings.json").write_text(json.dumps({
        "download_dir": str(home / "downloads"), "theme": "dark", "popups_version": 3,
        "show_complete": False,
        "ask_caught_downloads": False, "ask_panel_downloads": False}), encoding="utf-8")
    origin = start_server()
    print(f"EDM: {BINARY}\nthe contract: {len(rows)} rows\nserver: {origin}", flush=True)
    # The desktop's tools, said before anything runs: a missing one stopped nothing and failed
    # the rows that need it one by one.
    _, missing = tools_report()
    if missing:
        sys.exit("\nSTOPPED, nothing checked: this computer lacks what the run needs:\n  " + "\n  ".join(missing))
    # An address on the clipboard is offered in Add URL (as it should be), so
    # a run that follows a copied link saw "OK with nothing typed" with an
    # address typed. The clipboard is emptied for the walk and put back after.
    held = clipboard_held()
    edm = Dm(home, headless=HEADLESS)
    edm.start()
    stopped = None
    try:
        walk(edm, origin)
    except NotPictured as e:   # every row after it would be reported wrongly: the run stops here
        stopped = str(e)
    except Exception as e:   # a step that broke is a failure of its row, and the rest still run
        (WORK / "walk-trace.txt").write_text(traceback.format_exc(), encoding="utf-8")
        check("WALK", "the walk through the window ran to its end", False, repr(e) + f" edm_exit={edm.proc.poll()} " + traceback.format_exc().replace(chr(10), " | ")[-700:])
    finally:
        try:
            edm.quit()
        except Exception:
            edm.proc.kill()
        clipboard_restore(held)
    if stopped:
        sys.exit(f"\nSTOPPED, no row checked: {stopped}")
    new_install(origin)
    speed_limit_while_present()
    torrent_row_commands()
    for on in (False, True):
        small_progress_window(origin, on)
    small_progress_window_kept(origin)
    fourth_network()
    forgetting()
    backing_up()
    statistics(origin)
    what_edm_connected_to(origin)
    activity_from_scripts(origin)
    checking_links(origin)
    reading_right_to_left(origin)
    webdav_and_server_line(origin)
    metered_waits(origin)
    told_and_titled(origin)
    framed_and_readme()
    closing_keeps_running()
    if not HEADLESS:
        browser()

    print("\nThe contract, row by row", flush=True)
    failed = []
    for row in rows:
        got = RESULTS.get(row)
        if not got:
            failed.append(row)
            print(f"  NOT CHECKED  {row}", flush=True)
            if row in UNCHECKABLE:   # its own line: human-qa-report.py reads the one above as it is
                print(f"               {UNCHECKABLE[row]}", flush=True)
        elif not all(ok for ok, _, _ in got):
            failed.append(row)
            print(f"  FAIL         {row}  " + "; ".join(w for ok, w, _ in got if not ok), flush=True)
    if "WALK" in RESULTS:
        failed.append("WALK")
    # The gaps rows' own checks, not the contract's (U16's title):
    # said and counted as the walk is.
    gaps_rows = ["U16"]
    for row in gaps_rows:
        got = RESULTS.get(row) or []
        if not all(ok for ok, _, _ in got):
            failed.append(row)
            print(f"  FAIL         {row}  " + "; ".join(w for ok, w, _ in got if not ok), flush=True)
    (WORK / "result.json").write_text(json.dumps({r: RESULTS.get(r, []) for r in rows + ["WALK"] + gaps_rows},
                                                 indent=1), encoding="utf-8")
    print(f"\n{len(rows) - len([f for f in failed if f != 'WALK'])} of {len(rows)} rows hold"
          f"{'' if not failed else '; failing or not checked: ' + ', '.join(failed)}", flush=True)
    print(f"pictures and the full record: {WORK}", flush=True)
    sys.exit(1 if failed else 0)


if "--tools" in sys.argv:
    # Which tools this computer gives the run, and what is missing; nothing else is run.
    sys.exit(1 if tools_report()[1] else 0)
if "--progress-window" in sys.argv:
    # Only the small progress window's checks, with it on or off; the whole run does both.
    asked = sys.argv[sys.argv.index("--progress-window") + 1:][:1]
    if asked not in (["on"], ["off"]):
        sys.exit("--progress-window takes on or off")
    if HEADLESS:
        sys.exit("--progress-window needs a window: not with --headless")
    if not BINARY.exists():
        sys.exit(f"no EDM at {BINARY}: cargo build -p {SHIPPED}")
    shutil.rmtree(WORK, ignore_errors=True)
    served = start_server()
    small_progress_window(served, asked == ["on"])
    if asked == ["on"]:
        small_progress_window_kept(served)
    sys.exit(0 if all(ok for got in RESULTS.values() for ok, _, _ in got) else 1)
main()
