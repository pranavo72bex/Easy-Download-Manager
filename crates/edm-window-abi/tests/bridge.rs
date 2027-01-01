// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Blood window's calls, in the order it makes them, against a real engine.

use std::io::{Read, Write};
use std::time::{Duration, Instant};

use edm_window_abi::{
    edm_window_act, edm_window_add, edm_window_close, edm_window_frame_read,
    edm_window_frame_stands, edm_window_hours_read, edm_window_hours_write,
    edm_window_keep_properties, edm_window_open, edm_window_places, edm_window_properties,
    edm_window_queue_run, edm_window_row_answer, edm_window_row_menu, edm_window_row_run,
    edm_window_rows, edm_window_run, edm_window_settings_read, edm_window_settings_write,
    edm_window_status, edm_window_words,
};

const BODY: &[u8] = b"what the file holds";

/// A server on this computer that answers every request with [`BODY`].
fn serve() -> String {
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}/a%09b.bin", server.local_addr().unwrap());
    std::thread::spawn(move || {
        for client in server.incoming() {
            let mut client = client.unwrap();
            let _ = client.read(&mut [0; 4096]);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                BODY.len()
            );
            let _ = client.write_all(&[head.as_bytes(), BODY].concat());
        }
    });
    at
}

/// The first row's parts, once there is one.
fn row() -> Option<Vec<String>> {
    let mut out = vec![0; 65536];
    let needed = edm_window_rows(out.as_mut_ptr(), out.len()) as usize;
    let text = String::from_utf8(out[..needed].to_vec()).unwrap();
    text.lines()
        .next()
        .map(|line| line.split('\t').map(str::to_string).collect())
}

/// The side panel's places that are the person's own.
fn places() -> String {
    let mut out = vec![0; 512];
    let needed = edm_window_places(out.as_mut_ptr(), out.len()) as usize;
    String::from_utf8(out[..needed].to_vec()).unwrap()
}

/// The status bar's parts.
fn said() -> Vec<String> {
    let mut out = vec![0; 512];
    let needed = edm_window_status(out.as_mut_ptr(), out.len()) as usize;
    let text = String::from_utf8(out[..needed].to_vec()).unwrap();
    text.split('\t').map(str::to_string).collect()
}

/// What Properties says of `id`, each line's parts, with `against` to check the file with.
fn properties(id: u64, against: &str) -> Vec<Vec<String>> {
    let mut out = vec![0; 65536];
    let (text, room) = (out.as_mut_ptr(), against.len());
    let needed = edm_window_properties(id, against.as_ptr(), room, text, 65536) as usize;
    let text = String::from_utf8(out[..needed].to_vec()).unwrap();
    text.lines()
        .map(|line| line.split('\t').map(str::to_string).collect())
        .collect()
}

/// Asks for Properties' line `name` until it says something but "Working it out…".
fn told(id: u64, against: &str, name: &str) -> Vec<String> {
    let began = Instant::now();
    loop {
        let lines = properties(id, against);
        if let Some(line) = lines
            .iter()
            .find(|l| l[0] == name && l.last().unwrap() != "Working it out…")
        {
            return line[1..].to_vec();
        }
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "no {name}: {lines:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn save(id: u64, text: &str) -> i32 {
    edm_window_keep_properties(id, text.as_ptr(), text.len())
}

/// Properties of a finished download, and of one that waits.
fn properties_are_told_and_kept(done: u64, link: &str) {
    let sha = "0da18e4d10d6ac7b0a1ffaac4f1bbfa6a5fd4ffe2f0e6b6ea1c30e5b1a7fd8d2";
    assert_eq!(edm_window_act(done, 7), 0);
    assert_eq!(told(done, "", "status"), ["Complete"]);
    let digest = told(done, "", "sha");
    assert_eq!((digest[0].as_str(), digest[1].len()), ("digest", 64));
    assert_eq!(told(done, &digest[1], "check"), ["good", "It matches."]);
    assert_eq!(told(done, sha, "check"), ["warning", "It does not match."]);
    assert!(!properties(done, "").iter().any(|l| l[0] == "editable"));
    // A note alone: nothing else of it changes.
    assert_eq!(save(done, "note\tkeep me\ndelete\t2"), 0);
    assert_eq!(told(done, "", "kept"), [""]);
    assert_eq!(told(done, "", "note"), ["keep me"]);
    assert_eq!(told(done, "", "delete"), ["2"]);
    assert_eq!(told(done, "", "address"), [link]);
    // How it went is said once.
    assert!(!properties(done, "").iter().any(|l| l[0] == "kept"));

    assert_eq!(edm_window_run(3, 0), 0);
    let waits = link.replace("a%09b.bin", "waits.zip");
    assert_eq!(edm_window_add(waits.as_ptr(), waits.len()), 0);
    let id = row().unwrap()[0].parse().unwrap();
    assert_eq!(edm_window_act(id, 1), 0);
    assert_eq!(told(id, "", "editable"), ["1"]);
    let given = "login\tme\npassword\tp@ss\nagent\tMine/1\nheaders\tX-A: 1 | X-B: 2";
    assert_eq!(save(id, given), 0);
    assert_eq!(told(id, "", "kept"), [""]);
    for (name, value) in [
        ("address", &*waits),
        ("login", "me"),
        ("password", "p@ss"),
        ("agent", "Mine/1"),
        ("headers", "X-A: 1 | X-B: 2"),
    ] {
        assert_eq!(told(id, "", name), [value], "{name}");
    }
    // Refused, with why, and as it was.
    assert_eq!(save(id, "address\tnot an address"), 0);
    assert!(!told(id, "", "refused")[0].is_empty());
    assert_eq!(told(id, "", "address"), [waits]);
    assert_eq!(edm_window_act(id, 5), 0);
    assert!(properties(id, "").is_empty());
    assert_eq!(save(id, "note\tgone"), 1);
    assert_eq!(edm_window_run(2, 0), 0);
}

fn row_menu(ids: &str) -> String {
    let mut out = vec![0; 8192];
    let needed = edm_window_row_menu(ids.as_ptr(), ids.len(), out.as_mut_ptr(), out.len()) as usize;
    String::from_utf8(out[..needed].to_vec()).unwrap()
}

/// Runs an item and waits for its answer, without the download and the command in front.
fn run_item(id: u64, command: &str, given: &str) -> String {
    let text = format!("command\t{command}\n{given}");
    assert_eq!(edm_window_row_run(id, text.as_ptr(), text.len()), 0);
    let began = Instant::now();
    loop {
        let mut out = vec![0; 8192];
        let needed = edm_window_row_answer(out.as_mut_ptr(), out.len()) as usize;
        if needed > 0 {
            let text = String::from_utf8(out[..needed].to_vec()).unwrap();
            let head = format!("{id}\t{command}\t");
            return text.strip_prefix(&head).expect(&text).to_string();
        }
        assert!(began.elapsed() < Duration::from_secs(20), "no answer");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The right-click menu of a finished download, and of one that waits.
fn row_menu_is_told_and_run(done: u64, link: &str) {
    let refused = |id, text: &str| assert_eq!(edm_window_row_run(id, text.as_ptr(), text.len()), 1);
    let one = done.to_string();
    let menu = row_menu(&one);
    assert!(menu.contains("item\tfile.remove\tDelete\t1"), "{menu}");
    assert!(menu.contains("time\t2\t1 hour\t1"), "{menu}");
    let later = "command\tdelete-after\ntime\t0";
    assert_eq!(edm_window_row_run(done, later.as_ptr(), later.len()), 0);
    assert!(row_menu(&one).contains("time\t0\tNever\t1"));
    refused(done, "command\tdelete-after\ntime\t9");
    refused(done, "command\tno.such");
    refused(done, "command\tfile.properties");
    refused(u64::MAX, "command\tfile.remove");
    assert_eq!(row_menu(&u64::MAX.to_string()), "");
    let ask = run_item(done, "file.move_rename", "");
    assert!(ask.starts_with("ask\ntitle\tMove/Rename\n"), "{ask}");
    let folder = ask
        .lines()
        .find(|l| l.starts_with("field\tfolder"))
        .unwrap();
    let folder = folder.rsplit('\t').next().unwrap();
    let went = run_item(
        done,
        "file.move_rename",
        &format!("go\t1\nname\tmoved.bin\nfolder\t{folder}"),
    );
    assert!(went.starts_with("done\t"), "{went}");
    assert!(
        std::path::Path::new(folder).join("moved.bin").is_file(),
        "{went}"
    );

    assert_eq!(edm_window_run(3, 0), 0);
    let waits = link.replace("a%09b.bin", "asked.zip");
    assert_eq!(edm_window_add(waits.as_ptr(), waits.len()), 0);
    let id = row().unwrap()[0].parse().unwrap();
    assert_eq!(edm_window_act(id, 1), 0);
    assert!(!told(id, "", "editable").is_empty());
    let link = run_item(id, "file.update_link", "go\t1\naddress\tnot an address");
    assert!(link.starts_with("refused\t"), "{link}");
    assert_eq!(
        run_item(id, "file.move_to_queue", "go\t1\nnew\tNight"),
        "done\t"
    );
    assert!(run_item(id, "file.move_to_queue", "").contains("choice\tqueue\tNight\t0"));
    let ask = run_item(id, "file.remove", "");
    assert!(
        ask.starts_with("ask\n") && ask.contains("careful\t1"),
        "{ask}"
    );
    assert_eq!(row().unwrap()[0], id.to_string(), "only asked");
    several_rows_are_told_and_run(done, id);
    // The queue it went to is the person's own: named, and run by that name.
    assert_eq!(places(), "category\tWork\nqueue\tShared");
    let run = |name: &str, start| edm_window_queue_run(name.as_ptr(), name.len(), start);
    assert_eq!((run("Shared", 0), run("Nowhere", 1), run("", 1)), (0, 1, 1));
    assert_ne!(row().unwrap()[1], "3");
    assert_eq!(run("Shared", 1), 0);
    let began = Instant::now();
    while row().unwrap()[1] != "3" {
        assert!(began.elapsed() < Duration::from_secs(20), "not started");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(run_item(id, "file.remove", "go\t1").starts_with("done\t"));
    assert_eq!(row_menu(&id.to_string()), "");
    assert_eq!(edm_window_run(2, 0), 0);
}

/// The menu of a finished download and one that waits, chosen together.
fn several_rows_are_told_and_run(done: u64, waits: u64) {
    let both = format!("{waits} {done}");
    let menu = row_menu(&both);
    assert!(menu.contains("item\tfile.remove\tDelete\t1"), "{menu}");
    // For one row only, or for finished ones only.
    for command in ["file.open", "file.move_rename", "file.update_link"] {
        assert!(
            !menu.contains(&format!("item\t{command}\t"))
                || menu
                    .lines()
                    .any(|l| l.starts_with(&format!("item\t{command}\t")) && l.ends_with("\t0"))
        );
    }
    // Ticked only where both have one time.
    assert_eq!(
        row_menu(&format!("{done} {done}")),
        row_menu(&done.to_string())
    );
    let after = format!("command\tdelete-after\ntime\t2\nrows\t{both}");
    assert_eq!(edm_window_row_run(waits, after.as_ptr(), after.len()), 0);
    assert!(row_menu(&both).contains("time\t2\t1 hour\t1"));
    let after = "command\tdelete-after\ntime\t0";
    assert_eq!(edm_window_row_run(done, after.as_ptr(), after.len()), 0);
    let menu = row_menu(&both);
    let ticked = |l: &str| l.starts_with("time\t") && l.ends_with("\t1");
    assert!(!menu.lines().any(ticked), "{menu}");

    // A question names its rows, and acts on them all.
    let rows = format!("rows\t{both}");
    let ask = run_item(waits, "file.move_to_queue", &rows);
    assert!(ask.contains(&rows), "{ask}");
    let moved = format!("{rows}\ngo\t1\nnew\tShared");
    assert_eq!(run_item(waits, "file.move_to_queue", &moved), "done\t");
    let ask = run_item(waits, "file.remove", &rows);
    assert!(ask.starts_with("ask\n") && ask.contains(&rows), "{ask}");
    // One that is gone is left out; with none left it is refused.
    let gone = format!("command\tfile.remove\nrows\t{}", u64::MAX);
    assert_eq!(edm_window_row_run(waits, gone.as_ptr(), gone.len()), 1);
    assert!(!row_menu(&format!("{done} {}", u64::MAX)).is_empty());
}

/// The settings the window reads, as `name<TAB>value` lines.
fn settings() -> String {
    let mut out = vec![0u8; 4096];
    let needed = edm_window_settings_read(out.as_mut_ptr(), out.len()) as usize;
    String::from_utf8(out[..needed].to_vec()).unwrap()
}

fn settings_are_kept() {
    for value in ["0", "1"] {
        for name in ["menu_bar", "categorize", "video_panel"] {
            let line = format!("{name}\t{value}\n");
            assert_eq!(edm_window_settings_write(line.as_ptr(), line.len()), 0);
            assert!(settings().contains(&line), "{line}");
        }
    }
    let (saved, _) = edm_shell::settings::Settings::load();
    assert!(saved.general.menu_bar && saved.folders.categorize);
    assert_eq!(saved.general.theme, "system", "what was not sent is kept");
    the_language_changes_while_open();
    hours_are_kept();
}

/// The first line of the window's words: the language in force and how it reads.
fn words_head() -> String {
    let needed = edm_window_words(std::ptr::null_mut(), 0) as usize;
    let mut out = vec![0u8; needed];
    assert_eq!(
        edm_window_words(out.as_mut_ptr(), out.len()) as usize,
        needed
    );
    let text = String::from_utf8(out).unwrap();
    text.lines().next().unwrap().to_string()
}

fn the_language_changes_while_open() {
    // The last is not one EDM has, so the one before it stays.
    for (chosen, now, head) in [
        ("de", "de", "de\t0\t"),
        ("ar", "ar", "ar\t1\t"),
        ("xx", "ar", "ar\t1\t"),
        ("en", "en", "en\t0\t"),
    ] {
        let line = format!("language\t{chosen}\n");
        assert_eq!(edm_window_settings_write(line.as_ptr(), line.len()), 0);
        assert_eq!(said()[13], now);
        assert!(words_head().starts_with(head), "{chosen}");
    }
}

/// Sends the Scheduler's or the limiter's lines: the refusal's words, empty when saved.
fn save_hours(lines: &str) -> String {
    let mut out = vec![0u8; 1024];
    let said = edm_window_hours_write(lines.as_ptr(), lines.len(), out.as_mut_ptr(), out.len());
    assert!(said >= 0, "{lines}");
    String::from_utf8(out[..said as usize].to_vec()).unwrap()
}

fn hours_are_kept() {
    let load = || edm_shell::settings::Settings::load().0;
    let weekly = "hours_on\t1\nhours_from\t23:30\nhours_to\t06:15\nhours_days\t16\nhours_once\t0\nhours_after\thibernate\nhours_retries\t9\nhours_program\t/bin/echo done\n";
    assert_eq!(save_hours(weekly), "");
    let kept = load().schedule;
    assert!(kept.enabled && kept.once_at.is_none());
    assert_eq!((kept.from.as_str(), kept.to.as_str()), ("23:30", "06:15"));
    assert_eq!((kept.days, kept.retries), (vec![1, 6], 5));
    assert_eq!(kept.when_done, "hibernate");
    assert_eq!(kept.run_when_done, "/bin/echo done");

    assert_eq!(save_hours("hours_days\t\n"), "Tick at least one day.");
    assert_eq!(load().schedule.days, [1, 6], "a refusal changes nothing");

    assert_eq!(save_hours("hours_once\t1\nhours_date\t2099-02-28\n"), "");
    assert_eq!(load().schedule.once_at.as_deref(), Some("2099-02-28 23:30"));
    let mut out = vec![0u8; 4096];
    let needed = edm_window_hours_read(out.as_mut_ptr(), out.len()) as usize;
    let shown = String::from_utf8(out[..needed].to_vec()).unwrap();
    assert!(shown.contains("hours_once\t1\nhours_date\t2099-02-28\n"));

    let limits = "speed_limit\t99999999\nlimit_mb\tmany\nlimit_hours\t0\nslow_on\t1\nslow_from\t09:00\nslow_to\t17:00\nslow_limit\t64\n";
    let before = load();
    assert_eq!(save_hours(limits), "");
    let kept = load();
    assert_eq!(kept.advanced.speed_limit, 1024 * 1024);
    assert_eq!((kept.limit_mb, kept.limit_hours), (before.limit_mb, 1));
    assert!(kept.slow_hours.enabled && kept.slow_hours.limit == 64);
    assert_eq!(kept.schedule.once_at, before.schedule.once_at);
    assert!(!save_hours("slow_from\tnoon\n").is_empty());
    // Back to no hours and no limits, for the downloads that follow.
    assert_eq!(save_hours("hours_on\t0\nhours_once\t0\nhours_program\t\nhours_after\tnothing\nspeed_limit\t0\nslow_on\t0\n"), "");
}

#[test]
fn a_link_downloads_and_the_window_opens_twice() {
    let home = tempfile::tempdir().unwrap();
    // SAFETY: the one test in this binary; nothing else reads the environment yet.
    unsafe { std::env::set_var("EDM_HOME", home.path()) };
    edm_shell::settings::Settings {
        folders: edm_shell::settings::FolderSettings {
            download_dir: home.path().join("out"),
            ..Default::default()
        },
        custom_categories: vec![edm_core::Custom {
            name: " Work ".to_string(),
            extensions: vec!["zip".to_string()],
            ..Default::default()
        }],
        ..Default::default()
    }
    .save()
    .unwrap();

    // Kept, not posted: a test says nothing on the person's desktop.
    *edm_core::lock(&edm_window_abi::NOTES_KEPT) = Some(Vec::new());
    assert_eq!(edm_window_open(), 0);
    let link = serve();
    assert_eq!(edm_window_add(link.as_ptr(), link.len()), 0);
    let began = Instant::now();
    let done = loop {
        let row = row().expect("the added link has a row");
        if row[1] == "3" {
            break row;
        }
        assert!(began.elapsed() < Duration::from_secs(20), "stuck: {row:?}");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(done.len(), 12, "{done:?}");
    assert_eq!(done[10..], ["", "0"]);
    assert!(done[4].starts_with("Complete"), "{done:?}");

    #[cfg(not(windows))]
    loop {
        let said = edm_core::lock(&edm_window_abi::NOTES_KEPT).clone().unwrap();
        if !said.is_empty() {
            assert_eq!(said, ["Download finished"]);
            break;
        }
        assert!(began.elapsed() < Duration::from_secs(20), "nothing said");
        std::thread::sleep(Duration::from_millis(50));
    }

    // The newest on top, and a kind of its own.
    let second = link.replace("a%09b.bin", "newer.zip");
    assert_eq!(edm_window_add(second.as_ptr(), second.len()), 0);
    let newer = row().unwrap();
    assert_eq!((&*newer[2], &*newer[7]), ("newer.zip", "4"));
    assert_eq!(newer[9..], ["", "Work", "0"]);
    assert_eq!(edm_window_act(newer[0].parse().unwrap(), 5), 0);

    properties_are_told_and_kept(done[0].parse().unwrap(), &link);
    row_menu_is_told_and_run(done[0].parse().unwrap(), &link);

    // The menus, the side panel and the status bar's two buttons, each kept as it is said.
    assert_eq!(said()[4..12], ["0", "208", "0", "0", "0", "open", "", "0"]);
    for (what, value) in [
        (1, 0),
        (2, 0),
        (3, 1),
        (4, 1),
        (5, 9000),
        (6, 1),
        (7, 8),
        (8, 1),
    ] {
        assert_eq!(edm_window_run(what, value), 0, "{what}");
    }
    assert_eq!(said()[2], "8");
    assert_eq!(
        said()[4..12],
        ["1", "400", "256", "0", "2", "open", "", "0"]
    );
    for (what, value) in [(4, 0), (6, 1), (7, 0), (8, 0)] {
        assert_eq!(edm_window_run(what, value), 0, "{what}");
    }
    assert_eq!(said()[4..12], ["0", "400", "0", "1", "0", "open", "", "0"]);
    // On again, at the limit it had.
    assert_eq!(edm_window_run(8, 0), 0);
    assert_eq!(said()[6], "256");
    for (what, value) in [(0, 0), (6, 2), (8, 5), (9, 10), (10, 0)] {
        assert_eq!(edm_window_run(what, value), 1, "{what}");
    }
    // A header pressed again and again: up, down, then unsorted.
    let third = link.replace("a%09b.bin", "zz.zip");
    assert_eq!(edm_window_add(third.as_ptr(), third.len()), 0);
    let newest = row().unwrap();
    for (sort, first) in [
        (["0", "1"], &done),
        (["0", "0"], &newest),
        (["", "0"], &newest),
    ] {
        assert_eq!(edm_window_run(9, 0), 0);
        assert_eq!(said()[10..12], sort);
        assert_eq!(row().unwrap()[0], first[0], "{sort:?}");
    }
    assert_eq!(edm_window_act(newest[0].parse().unwrap(), 5), 0);

    settings_are_kept();

    // Too small a buffer is left alone, and says what it needs.
    let mut small = [7u8; 4];
    assert!(edm_window_rows(small.as_mut_ptr(), small.len()) > 4);
    assert_eq!(small, [7; 4]);

    let id = done[0].parse().unwrap();
    assert_eq!(edm_window_act(id, 99), 1);
    assert_eq!(edm_window_act(u64::MAX, 1), 1);
    let mut frame = [0.0; 4];
    assert_eq!(edm_window_frame_read(frame.as_mut_ptr(), 4), 0);
    let stands = [60.0, 40.0, 420.0, 410.0];
    edm_window_frame_stands(stands[0], stands[1], stands[2], stands[3]);
    edm_window_close();
    assert!(row().is_none());
    // 2 is the place too; Linux's desktop places the window itself.
    let place = if cfg!(target_os = "linux") { 1 } else { 2 };
    assert_eq!(edm_window_frame_read(frame.as_mut_ptr(), 4), place);
    assert_eq!(frame[2..], stands[2..]);
    assert!(place == 1 || frame[..2] == stands[..2], "{frame:?}");

    assert_eq!(edm_window_open(), 0);
    // Past the loop's first turns: it must not end by itself.
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(row().unwrap()[0], done[0], "the list is kept");
    assert_eq!(edm_window_act(id, 5), 0);
    assert!(row().is_none());
    // Asked to end (a signal, Exit): the window is told, and closes.
    edm_desktop_base::signals::SIGNALLED.store(true, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(edm_window_rows(std::ptr::null_mut(), 0), -1);
    edm_window_close();
}
