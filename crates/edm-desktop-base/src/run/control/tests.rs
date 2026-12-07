// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use super::*;

/// A new token takes away the port file a crash left, so the two are never read as a pair
/// that sends the new token to an old port (security audit).
#[test]
fn a_new_token_takes_away_a_port_file_left_behind() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join("control.port"), "41234").unwrap();
    let token = fresh_token(home.path()).unwrap();
    assert!(!home.path().join("control.port").exists());
    assert_eq!(
        std::fs::read_to_string(home.path().join("control.token")).unwrap(),
        token
    );
    // And with none there, as at a first start.
    fresh_token(home.path()).unwrap();
}

#[test]
fn the_port_file_goes_as_edm_quits_unless_another_edm_wrote_it() {
    let home = tempfile::tempdir().unwrap();
    write_port(home.path(), 4711).unwrap();
    forget_port(home.path());
    assert!(!home.path().join("control.port").exists());

    write_port(home.path(), 4711).unwrap();
    std::fs::write(home.path().join("control.port"), "4712").unwrap();
    forget_port(home.path());
    assert!(home.path().join("control.port").exists(), "another EDM's");
}

#[test]
fn a_token_is_made_once_kept_and_private() {
    let home = tempfile::tempdir().unwrap();
    let first = token(home.path()).unwrap();
    assert_eq!(first.len(), 64);
    assert_eq!(
        token(home.path()).unwrap(),
        first,
        "a second start made a new token"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(home.path().join("control.token"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}

#[test]
fn nothing_is_answered_before_the_token() {
    let home = tempfile::tempdir().unwrap();
    let (to_window, from_net) = mpsc::channel();
    let port = listen(0, "a".repeat(64), home.path(), to_window, || {}).unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .write_all(b"{\"id\":1,\"method\":\"commands.list\"}\n")
        .unwrap();
    let mut reply = String::new();
    BufReader::new(stream.try_clone().unwrap())
        .read_line(&mut reply)
        .unwrap();
    assert!(reply.contains("authenticate first"), "{reply}");
    assert!(
        from_net.try_recv().is_err(),
        "a request got through unauthenticated"
    );

    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .write_all(b"{\"id\":1,\"method\":\"auth\",\"params\":{\"token\":\"wrong\"}}\n")
        .unwrap();
    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply).unwrap();
    assert!(reply.contains("\"ok\":false"), "{reply}");
}

fn auth(port: u16, token: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let line = json!({ "id": 1, "method": "auth", "params": { "token": token } });
    stream.write_all(format!("{line}\n").as_bytes()).unwrap();
    let mut reply = String::new();
    let _ = BufReader::new(stream).read_line(&mut reply);
    reply
}

#[test]
fn idle_connections_without_the_token_do_not_keep_the_owner_out() {
    /* Sixteen connections that said nothing held every slot for the
     * five-minute read timeout, and the owner's was closed unanswered. */
    let home = tempfile::tempdir().unwrap();
    let token = "b".repeat(64);
    let (to_window, _from_net) = mpsc::channel();
    let port = listen(0, token.clone(), home.path(), to_window, || {}).unwrap();
    let idle: Vec<TcpStream> = (0..MAX_WAITING + 4)
        .map(|_| TcpStream::connect(("127.0.0.1", port)).unwrap())
        .collect();
    std::thread::sleep(Duration::from_millis(200));
    let reply = auth(port, &token);
    assert!(reply.contains("\"authenticated\":true"), "{reply:?}");
    drop(idle);
}

#[test]
fn a_connection_that_does_not_authenticate_in_time_is_closed() {
    let home = tempfile::tempdir().unwrap();
    let (to_window, _from_net) = mpsc::channel();
    let port = listen(0, "c".repeat(64), home.path(), to_window, || {}).unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(AUTH_WITHIN * 3)).unwrap();
    let started = Instant::now();
    // A byte now and then, never a whole line: each read is quick, so
    // only a deadline for the whole of it ends this.
    let mut writer = stream.try_clone().unwrap();
    std::thread::spawn(move || {
        for _ in 0..40 {
            if writer.write_all(b"{").is_err() {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
    let mut rest = Vec::new();
    let _ = stream.read_to_end(&mut rest);
    let took = started.elapsed();
    assert!(
        took < AUTH_WITHIN + Duration::from_secs(3),
        "held for {took:?}"
    );
}

#[test]
fn a_line_that_is_not_json_before_the_token_ends_the_connection() {
    let home = tempfile::tempdir().unwrap();
    let (to_window, _from_net) = mpsc::channel();
    let port = listen(0, "d".repeat(64), home.path(), to_window, || {}).unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    stream.write_all(b"garbage\n").unwrap();
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut reply = String::new();
    reader.read_line(&mut reply).unwrap();
    assert!(reply.contains("not JSON"), "{reply}");
    let _ = stream.write_all(b"garbage\n");
    let mut more = String::new();
    assert_eq!(
        reader.read_line(&mut more).unwrap_or(0),
        0,
        "answered again: {more}"
    );
}

/// What only reads is answered on the connection's thread, the window
/// neither woken nor handed it; anything else still goes to the window.
#[test]
fn a_reading_is_answered_on_the_port_without_the_window() {
    let home = tempfile::tempdir().unwrap();
    let token = "c".repeat(64);
    let (to_window, from_net) = mpsc::channel();
    let woken = Arc::new(AtomicUsize::new(0));
    let reads: Reads =
        Arc::new(|method, _, _| (method == "queue.list").then(|| Ok(json!([{ "id": 7 }]))));
    let port = {
        let woken = Arc::clone(&woken);
        listen_reading(
            0,
            token.clone(),
            home.path(),
            to_window,
            move || {
                woken.fetch_add(1, Ordering::SeqCst);
            },
            Some(reads),
        )
        .unwrap()
    };
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut replies = BufReader::new(stream.try_clone().unwrap());
    let mut ask = |line: Value| {
        stream.write_all(format!("{line}\n").as_bytes()).unwrap();
        let mut reply = String::new();
        replies.read_line(&mut reply).unwrap();
        reply
    };
    let said = ask(json!({ "id": 1, "method": "auth", "params": { "token": token } }));
    assert!(said.contains("\"ok\":true"), "{said}");

    let said = ask(json!({ "id": 2, "method": "queue.list" }));
    assert!(said.contains("\"id\":7"), "{said}");
    assert_eq!(woken.load(Ordering::SeqCst), 0, "the window was woken");
    assert!(from_net.try_recv().is_err(), "the window was handed it");

    // Anything else: the window's, woken for it.
    let window = std::thread::spawn(move || {
        let request = from_net.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(request.method, "commands.list");
        request.reply.send(Ok(json!("the window's"))).unwrap();
    });
    let said = ask(json!({ "id": 3, "method": "commands.list" }));
    window.join().unwrap();
    assert!(said.contains("the window's"), "{said}");
    assert_eq!(woken.load(Ordering::SeqCst), 1);
}

#[test]
fn a_request_waiting_as_edm_quits_is_told_edm_is_closing() {
    let (_reply, answered) = mpsc::channel();
    let closing = AtomicBool::new(true);
    let started = Instant::now();
    let answer = wait_for(&answered, &closing, Duration::from_secs(30));
    assert_eq!(answer, Err("EDM is closing".to_string()));
    assert!(started.elapsed() < Duration::from_secs(5));

    // And when the window that would have answered is gone.
    let (reply, answered) = mpsc::channel::<Result<Value, String>>();
    drop(reply);
    let closing = AtomicBool::new(false);
    let answer = wait_for(&answered, &closing, Duration::from_secs(30));
    assert_eq!(answer, Err("EDM is closing".to_string()));
}

#[test]
fn what_a_client_asked_is_kept_in_memory_and_can_be_read_back() {
    let home = tempfile::tempdir().unwrap();
    let token = "c".repeat(64);
    let (to_window, from_net) = mpsc::channel::<Request>();
    // Answers whatever the window is asked, so the request reaches the log.
    std::thread::spawn(move || {
        for request in from_net {
            let _ = request.reply.send(Ok(json!({})));
        }
    });
    let port = listen(0, token.clone(), home.path(), to_window, || {}).unwrap();
    let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut out = stream.try_clone().unwrap();
    let mut reader = BufReader::new(stream);
    let mut ask = |line: Value| {
        out.write_all(format!("{line}\n").as_bytes()).unwrap();
        let mut reply = String::new();
        reader.read_line(&mut reply).unwrap();
        reply
    };
    ask(json!({ "id": 1, "method": "auth", "params": { "token": token } }));
    ask(json!({ "id": 2, "method": "some.activity_probe", "params": { "url": "http://secret/" } }));
    let reply = ask(json!({ "id": 3, "method": "control.activity" }));
    assert!(reply.contains("some.activity_probe"), "{reply}");
    assert!(reply.contains("\"client\":\"script\""), "{reply}");
    assert!(!reply.contains("secret"), "a parameter was kept: {reply}");
}

#[test]
fn the_read_only_token_looks_and_does_not_touch() {
    let home = tempfile::tempdir().unwrap();
    let token = fresh_token(home.path()).unwrap();
    let read = std::fs::read_to_string(home.path().join("control.read.token")).unwrap();
    assert_ne!(read, token);
    let (to_window, from_net) = mpsc::channel::<Request>();
    std::thread::spawn(move || {
        for request in from_net {
            let _ = request.reply.send(Ok(json!({"reached": request.method})));
        }
    });
    let reads: Reads =
        Arc::new(|method, _, _| (method == "queue.list").then(|| Ok(json!([{ "id": 7 }]))));
    let port =
        listen_reading(0, token.clone(), home.path(), to_window, || {}, Some(reads)).unwrap();
    let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut out = stream.try_clone().unwrap();
    let mut reader = BufReader::new(stream);
    let mut ask = |line: Value| {
        out.write_all(format!("{line}\n").as_bytes()).unwrap();
        let mut reply = String::new();
        reader.read_line(&mut reply).unwrap();
        reply
    };
    let said = ask(json!({ "id": 1, "method": "auth", "params": { "token": read.trim() } }));
    assert!(said.contains("\"authenticated\":true"), "{said}");
    assert!(ask(json!({ "id": 2, "method": "queue.list" })).contains("\"id\":7"));
    let refused = ask(json!({ "id": 3, "method": "downloads.cancel", "params": {} }));
    assert!(refused.contains("may only read"), "{refused}");
}

#[test]
fn the_hosts_edm_asked_are_listed_from_memory_by_name_alone() {
    let home = tempfile::tempdir().unwrap();
    edm_core::contacted::note("listed-host.example.test");
    let token = "d".repeat(64);
    let (to_window, _from_net) = mpsc::channel::<Request>();
    let port = listen(0, token.clone(), home.path(), to_window, || {}).unwrap();
    let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut out = stream.try_clone().unwrap();
    let mut reader = BufReader::new(stream);
    let mut ask = |line: Value| {
        out.write_all(format!("{line}\n").as_bytes()).unwrap();
        let mut reply = String::new();
        reader.read_line(&mut reply).unwrap();
        reply
    };
    ask(json!({ "id": 1, "method": "auth", "params": { "token": token } }));
    let reply = ask(json!({ "id": 2, "method": "connections.recent" }));
    assert!(reply.contains("listed-host.example.test"), "{reply}");
    assert!(reply.contains("\"reasons\":[\"download\"]"), "{reply}");
}

#[test]
fn the_add_token_reads_and_adds_downloads_and_nothing_else() {
    let home = tempfile::tempdir().unwrap();
    let token = fresh_token(home.path()).unwrap();
    let add = std::fs::read_to_string(home.path().join("control.add.token")).unwrap();
    let read = std::fs::read_to_string(home.path().join("control.read.token")).unwrap();
    assert_ne!(add, token);
    assert_ne!(add, read);
    let (to_window, from_net) = mpsc::channel::<Request>();
    std::thread::spawn(move || {
        for request in from_net {
            let _ = request.reply.send(Ok(json!({"reached": request.method})));
        }
    });
    let reads: Reads =
        Arc::new(|method, _, _| (method == "queue.list").then(|| Ok(json!([{ "id": 7 }]))));
    let port =
        listen_reading(0, token.clone(), home.path(), to_window, || {}, Some(reads)).unwrap();
    let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut out = stream.try_clone().unwrap();
    let mut reader = BufReader::new(stream);
    let mut ask = |line: Value| {
        out.write_all(format!("{line}\n").as_bytes()).unwrap();
        let mut reply = String::new();
        reader.read_line(&mut reply).unwrap();
        reply
    };
    let said = ask(json!({ "id": 1, "method": "auth", "params": { "token": add.trim() } }));
    assert!(said.contains("\"authenticated\":true"), "{said}");
    assert!(ask(json!({ "id": 2, "method": "queue.list" })).contains("\"id\":7"));
    let added =
        ask(json!({ "id": 3, "method": "downloads.add", "params": { "url": "http://x/" } }));
    assert!(added.contains("downloads.add"), "{added}");
    for method in ["downloads.cancel", "settings.set", "downloads.pause"] {
        let refused = ask(json!({ "id": 4, "method": method, "params": {} }));
        assert!(
            refused.contains("may only read and add"),
            "{method}: {refused}"
        );
    }
}

#[test]
fn a_client_with_only_add_rights_cannot_change_settings() {
    use super::{Clients, Rights};
    let home = tempfile::tempdir().unwrap();
    let mut clients = Clients::load(home.path()).unwrap();
    let plain = clients
        .add("a script", Rights::Add)
        .expect("a client is added");
    let found = clients
        .clients
        .iter()
        .find(|c| c.name == "a script")
        .expect("the client is kept");
    // The stored token is a hash, never the plain token.
    assert_ne!(found.token, plain);
    // Hashed from the plain token.
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(plain.as_bytes());
    assert_eq!(found.token, edm_core::hex::encode(hash.finalize()));
    assert_eq!(found.rights, Rights::Add);
    assert!(found.last_used.is_none());

    // It can add downloads.
    assert!(found.rights.allows("downloads.add"));
    // It cannot change settings.
    assert!(!found.rights.allows("settings.set"));
    // It can read.
    assert!(found.rights.allows("queue.list"));
}

#[test]
fn authenticating_a_client_updates_its_last_used() {
    use super::{Clients, Rights};
    let home = tempfile::tempdir().unwrap();
    let mut clients = Clients::load(home.path()).unwrap();
    let plain = clients
        .add("a script", Rights::Read)
        .expect("a client is added");
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    std::thread::sleep(std::time::Duration::from_millis(10));
    let rights = clients.authenticate(&plain).expect("the client is found");
    assert_eq!(rights, Rights::Read);
    let client = clients
        .clients
        .iter()
        .find(|c| c.name == "a script")
        .expect("the client is kept");
    let last_used = client.last_used.expect("last_used is set");
    assert!(last_used >= before, "{last_used} < {before}");
}

#[test]
fn a_client_token_authenticates_through_the_port() {
    use super::{Clients, Rights};
    let home = tempfile::tempdir().unwrap();
    let token = fresh_token(home.path()).unwrap();
    // Add a per-client token with only read rights.
    let mut clients = Clients::load(home.path()).unwrap();
    let client_plain = clients
        .add("a client", Rights::Read)
        .expect("a client is added");
    clients.save().expect("clients saved");
    drop(clients);

    let (to_window, from_net) = mpsc::channel::<Request>();
    std::thread::spawn(move || {
        for request in from_net {
            let _ = request.reply.send(Ok(json!({"reached": request.method})));
        }
    });
    let reads: Reads =
        Arc::new(|method, _, _| (method == "queue.list").then(|| Ok(json!([{ "id": 7 }]))));
    let port =
        listen_reading(0, token.clone(), home.path(), to_window, || {}, Some(reads)).unwrap();
    let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut out = stream.try_clone().unwrap();
    let mut reader = BufReader::new(stream);
    let mut ask = |line: Value| {
        out.write_all(format!("{line}\n").as_bytes()).unwrap();
        let mut reply = String::new();
        reader.read_line(&mut reply).unwrap();
        reply
    };
    // The per-client token authenticates with read rights.
    let said =
        ask(json!({ "id": 1, "method": "auth", "params": { "token": client_plain.trim() } }));
    assert!(said.contains("\"authenticated\":true"), "{said}");
    assert!(ask(json!({ "id": 2, "method": "queue.list" })).contains("\"id\":7"));
    // It cannot add downloads.
    let refused =
        ask(json!({ "id": 3, "method": "downloads.add", "params": { "url": "http://x/" } }));
    assert!(refused.contains("may only read"), "{refused}");
    // The legacy full token still works, on a new connection.
    let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut out = stream.try_clone().unwrap();
    let mut reader = BufReader::new(stream);
    let mut ask = |line: Value| {
        out.write_all(format!("{line}\n").as_bytes()).unwrap();
        let mut reply = String::new();
        reader.read_line(&mut reply).unwrap();
        reply
    };
    let said = ask(json!({ "id": 4, "method": "auth", "params": { "token": token.trim() } }));
    assert!(said.contains("\"authenticated\":true"), "{said}");
    assert!(
        ask(json!({ "id": 5, "method": "downloads.add", "params": { "url": "http://x/" } }))
            .contains("reached")
    );
}
