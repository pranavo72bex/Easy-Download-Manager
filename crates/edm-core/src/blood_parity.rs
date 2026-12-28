// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The Blood core's C ABI against this crate, answer for answer. Run by
//! `scripts/blood-parity.sh`, which builds the library and names it in `EDM_BLOOD_ABI`.

use crate::plan::{pieces_in_rust as pieces, plan_in_rust as plan, Segment, MIN_SEGMENT};
use crate::queue::State;
use crate::webdav::{as_web_in_rust, is_webdav_in_rust};
use crate::{category, checksum, disguise, ftp, metalink, naming, probe, retry, schedule};
use crate::{dash, download, stream};
use std::ffi::{c_char, c_int, c_void, CString};

const RTLD_NOW: c_int = 2;
const RESUMABLE: u32 = 1;
const SIZE_KNOWN: u32 = 2;
/// `MAX_PIECES`, the most ranges either call answers with.
const SLOTS: usize = 128;

extern "C" {
    fn dlopen(path: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

#[repr(C)]
struct Request {
    struct_size: u32,
    flags: u32,
    size: u64,
    connections: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Range {
    struct_size: u32,
    start: u64,
    end: u64,
    done: u64,
}

type Cut = unsafe extern "C" fn(
    *const Request,
    *mut Range,
    usize,
    *mut u64,
    *mut u8,
    usize,
    *mut u64,
) -> u32;
type IsWebdav = unsafe extern "C" fn(*const u8, usize) -> u32;
type AsWeb = unsafe extern "C" fn(*const u8, usize, *mut u8, usize, *mut u64) -> u32;
type TextRule =
    unsafe extern "C" fn(u32, *const u8, usize, *const u8, usize, *mut u8, usize, *mut u64) -> u32;
type Backoff = unsafe extern "C" fn(u32, u32, u64) -> u64;
type Disguised = unsafe extern "C" fn(*const u8, usize, *const u8, usize) -> u32;
type Asks = unsafe extern "C" fn(u32) -> u32;
type LeftUnwritten = unsafe extern "C" fn(u64, u64, u64) -> u64;

fn symbol(library: *mut c_void, name: &str) -> *mut c_void {
    let c_name = CString::new(name).unwrap();
    // SAFETY: `library` is a live handle from `dlopen`, `c_name` a C string that outlives the call.
    let found = unsafe { dlsym(library, c_name.as_ptr()) };
    assert!(!found.is_null(), "{name} is not exported");
    found
}

fn cut(with: Cut, size: Option<u64>, connections: u64, resumable: bool) -> Vec<Segment> {
    let request = Request {
        struct_size: size_of::<Request>() as u32,
        flags: if resumable { RESUMABLE } else { 0 } | if size.is_some() { SIZE_KNOWN } else { 0 },
        size: size.unwrap_or(0),
        connections,
    };
    let mut ranges = [Range::default(); SLOTS];
    let (mut count, mut said) = (0u64, 0u64);
    let mut why = [0u8; 128];
    // SAFETY: every pointer is to a live local, passed with its own length, and none overlap.
    let status = unsafe {
        with(
            &request,
            ranges.as_mut_ptr(),
            ranges.len(),
            &mut count,
            why.as_mut_ptr(),
            why.len(),
            &mut said,
        )
    };
    assert_eq!(status, 0, "size {size:?}, {connections} connections");
    ranges[..count as usize]
        .iter()
        .map(|r| Segment {
            start: r.start,
            end: r.end,
            done: r.done,
        })
        .collect()
}

#[test]
#[ignore = "needs the Blood library: scripts/blood-parity.sh"]
fn blood_answers_as_rust_does() {
    let path = std::env::var("EDM_BLOOD_ABI").expect("EDM_BLOOD_ABI names the built library");
    let path = CString::new(path).unwrap();
    // SAFETY: a C string naming the library the script has just built.
    let library = unsafe { dlopen(path.as_ptr(), RTLD_NOW) };
    assert!(!library.is_null(), "the library did not load");
    // SAFETY: the signatures are those of the generated header, `edm_abi.h`.
    let (blood_plan, blood_pieces, settled, clearable, is_dav, as_web) = unsafe {
        (
            std::mem::transmute::<*mut c_void, Cut>(symbol(library, "edm_plan")),
            std::mem::transmute::<*mut c_void, Cut>(symbol(library, "edm_pieces")),
            std::mem::transmute::<*mut c_void, Asks>(symbol(library, "edm_state_settled")),
            std::mem::transmute::<*mut c_void, Asks>(symbol(library, "edm_state_clearable")),
            std::mem::transmute::<*mut c_void, IsWebdav>(symbol(library, "edm_webdav_is_webdav")),
            std::mem::transmute::<*mut c_void, AsWeb>(symbol(library, "edm_webdav_as_web")),
        )
    };

    let mut sizes = vec![None, Some(0), Some(1), Some(u64::MAX - 1), Some(u64::MAX)];
    for near in [1, 2, 8, 20, 64, 127, 128, 129, 5_000].map(|n| n * MIN_SEGMENT) {
        sizes.extend([near - 1, near, near + 1, near + 4_099].map(Some));
    }
    for size in sizes {
        for connections in (0..=65).chain([1_000, u64::from(u32::MAX)]) {
            for resumable in [true, false] {
                let case = format!("size {size:?}, {connections} connections, {resumable}");
                let n = connections as usize;
                assert_eq!(
                    cut(blood_plan, size, connections, resumable),
                    plan(size, n, resumable),
                    "plan: {case}"
                );
                assert_eq!(
                    cut(blood_pieces, size, connections, resumable),
                    pieces(size, n, resumable),
                    "pieces: {case}"
                );
            }
        }
    }

    let states = [
        State::Queued,
        State::Running,
        State::Paused,
        State::Completed,
        State::Failed(String::new()),
        State::Cancelled,
    ];
    for (kind, state) in (0u32..).zip(&states) {
        // SAFETY: both take and return a plain number.
        let (is_settled, is_clearable) = unsafe { (settled(kind), clearable(kind)) };
        assert_eq!(
            is_settled != 0,
            state.settled_in_rust(),
            "settled: {state:?}"
        );
        assert_eq!(
            is_clearable != 0,
            state.clearable_in_rust(),
            "clearable: {state:?}"
        );
    }

    // Letters of two to four bytes are laid across every length a scheme is cut at.
    let mut urls: Vec<String> = ["", "dav:/host", "https://host/davs://x", "dávs://x"]
        .map(String::from)
        .to_vec();
    for scheme in ["dav", "DAVS", "WebDAV", "webdavs", "ftp"] {
        for rest in ["", "h", "nas.local/a b.zip?x=1#top", "höst/日本/🎬.mkv"] {
            urls.push(format!("{scheme}://{rest}"));
        }
    }
    for before in 0..12 {
        urls.extend(["é", "日", "🎬"].map(|c| format!("{}{c}{c}", "d".repeat(before))));
    }
    for url in urls {
        // SAFETY: a live string, passed with its own length and only read.
        let dav = unsafe { is_dav(url.as_ptr(), url.len()) };
        assert_eq!(dav != 0, is_webdav_in_rust(&url), "is_webdav: {url}");
        let mut out = vec![0u8; url.len() + 2];
        let mut said = 0u64;
        // SAFETY: every pointer is to a live local, passed with its own length.
        let status = unsafe {
            as_web(
                url.as_ptr(),
                url.len(),
                out.as_mut_ptr(),
                out.len(),
                &mut said,
            )
        };
        assert_eq!(status, 0, "as_web: {url}");
        assert_eq!(
            std::str::from_utf8(&out[..said as usize]).unwrap(),
            as_web_in_rust(&url),
            "as_web: {url}"
        );
    }

    // SAFETY: as above.
    let (rule, backoff, disguised) = unsafe {
        (
            std::mem::transmute::<*mut c_void, TextRule>(symbol(library, "edm_text")),
            std::mem::transmute::<*mut c_void, Backoff>(symbol(library, "edm_retry_backoff")),
            std::mem::transmute::<*mut c_void, Disguised>(symbol(library, "edm_disguised")),
        )
    };
    // SAFETY: as above.
    let left_unwritten = unsafe {
        std::mem::transmute::<*mut c_void, LeftUnwritten>(symbol(library, "edm_left_unwritten"))
    };
    let some = [0, 1, 4096, 1 << 20, u64::MAX - 1, u64::MAX];
    for a in some {
        for b in some {
            for c in some {
                // SAFETY: takes and returns plain numbers.
                let blood = unsafe { left_unwritten(a, b, c) };
                let rust = download::unwritten::left_unwritten_in_rust(a, b, c);
                assert_eq!(blood, rust, "left_unwritten: {a}, {b}, {c}");
            }
        }
    }

    text_rules_agree(rule);
    stream_rules_agree(rule, library);

    for attempt in (0..40).chain([u32::MAX]) {
        for asked in [
            None,
            Some(0),
            Some(1),
            Some(700),
            Some(20_000),
            Some(60_000),
        ] {
            // SAFETY: takes and returns plain numbers.
            let ms = unsafe { backoff(attempt, asked.is_some().into(), asked.unwrap_or(0)) };
            let wait = |ms| std::time::Duration::from_millis(ms);
            let rust = retry::backoff_in_rust(attempt, asked.map(wait));
            assert_eq!(wait(ms), rust, "backoff: {attempt}, {asked:?}");
        }
    }

    let kinds = [
        None,
        Some("a Windows program"),
        Some("a Linux program"),
        Some("a macOS program"),
        Some("an Android app’s code"),
        Some("a script"),
    ];
    let heads: [&[u8]; 9] = [
        b"",
        b"M",
        b"MZ\x90\xff",
        b"\x7fELF",
        &[0xfe, 0xed, 0xfa, 0xce],
        &[0xcf, 0xfa, 0xed, 0xfe, 7],
        &[0xca, 0xfe, 0xba, 0xbe],
        b"dex\n035",
        b"#!/bin/sh",
    ];
    for name in NAMES {
        for head in heads {
            // SAFETY: a live string and slice, passed with their own lengths and only read.
            let what = unsafe { disguised(name.as_ptr(), name.len(), head.as_ptr(), head.len()) };
            assert_eq!(
                kinds[what as usize],
                disguise::disguised_in_rust(name, head),
                "disguised: {name:?}, {head:?}"
            );
        }
    }
}

/// File names, titles and folder names; the endings lists are added to these.
const NAMES: &[&str] = &[
    "",
    " ",
    ".",
    "..",
    " .. ",
    ".bashrc",
    ".jpg",
    "a.",
    "a.JPG",
    "photo.jpg.exe",
    "a\\b.jpg",
    "x\\.pdf",
    "日本.mp4",
    "é.İ",
    "setup.bin",
    "My-Installer v2.bin",
    "uninstall.bin",
    "éinstall.bin",
    "CON",
    "con.tar.gz",
    " nul ",
    "NUL\u{a0}.txt",
    "com¹",
    "LPT9.",
    "Docs: work",
    "a\u{85}b",
    "a\u{7f}b",
    "\u{a0}work\u{3000}",
    "work. ",
    "a/b",
    "video.mp4",
    "VIDEO",
    "0123.mp4",
    "deadbeefdeadbeef.ts",
    "3f2504e0-4f89-11d3-9a0c-0305e82c3301.mp4",
    "aB3dE5gH7jK9.mp4",
    "aB3dE5gH7jK9é.mp4",
    "abcdefghijk1.mp4",
    "ABCDEFGHIJK1.mp4",
    "A film: part 1 / \"two\"",
    "  many   spaces  ... ",
    "?? .hidden",
    "\u{1}  lead",
    "a:",
    "tab\there\t",
    "aux.b",
];

/// FTP replies and listings, addresses, types, digests and times.
const LINES: &[&str] = &[
    "ftp://h/f",
    "FTPS://h",
    "ftp:/h",
    "ftpé://h",
    "ftps:/é",
    "230 ok",
    "230-more",
    "230",
    "23",
    "+23 x",
    "999 x",
    "099 x",
    "23é x",
    "230x",
    "213 1048576",
    "213 +5 ",
    "213 -5",
    "213\u{a0}7",
    "213 \u{a0}7\u{3000}",
    "213 18446744073709551616",
    "229 Entering Extended Passive Mode (|||6446|)",
    "229 (||| 6446 |)",
    "229 (|||+21|)",
    "229 (|||65536|)",
    "229 (éééé21é)",
    "229 (ééé21é)",
    "229 (日日日21日)",
    "229 ()",
    "229 (",
    "229 (|||21",
    "227 Entering Passive Mode (10,0,0,1,4,1)",
    "227 10,0,0,1,4,1",
    "227 (10,0,0,1,256,1)",
    "227 (10,0,0,1,4)",
    "227 (10,0,0,1,4,1,99999)",
    "227 (99999,0,0,1,4,1)",
    "22é1,2,3,4,5,6",
    "227 (é1,2,3,4,5,6)",
    "type=file;size=3; a b.txt\r\ntype=dir; sub\ntype=cdir; .\nType=DIR; é日",
    "type =dir; a\ntype= dir; b\n;type=dir; c\ntype=dir;",
    "type=a=b; x\nsize=1;type=file; y\n\ntype=file;  z",
    "drwxr-xr-x 2 u g 4096 Jan 1 00:00 sub\n-rw-r--r-- 1 u g 9 Jan 1 00:00 a  b.txt",
    "lrwxrwxrwx 1 u g 9 Jan 1 00:00 link -> target\ndrwxr-xr-x 2 u g 4096 Jan 1 00:00 ..",
    "-rw-r--r--\u{a0}1 u\u{3000}g 9 Jan 1 00:00 é\u{2003}x",
    "01-01-24  12:00AM  <DIR>  My Files\r\n01-01-24 12:00AM 12 f.txt\r\ntotal 8",
    "-rw-r--r-- 1 u g 9 Jan 1 00:00 ",
    "http://h/f.meta4?x#y",
    "http://h/f.METALINK",
    "http://h/f?a=.meta4",
    "application/Metalink4+xml; charset=utf-8",
    "metalink:file",
    "a:b:File",
    "Video/MP4 ; x=y",
    "audio",
    "image/png",
    "\u{a0}text/html\u{a0};",
    "sha-256",
    " SHA ",
    "md5",
    "sha-512",
    "1B2M2Y8AsgTpgAmY7PhCfg==",
    "1B2M2Y8AsgTpgAmY7PhCfh==",
    "1B2M2Y8AsgTpgAmY7PhCfg",
    "1B2M2Y8AsgTp\ngAmY7PhCfg==",
    "47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU=",
    "2jmj7l5rSw0yVb/vlWAYkK/YBwk=",
    "d41d8cd98f00b204e9800998ecf8427e",
    "MD5: D41D8CD98F00B204E9800998ECF8427E",
    "sha256=d41d8cd98f00b204e9800998ecf8427e",
    "crc:00000000",
    "crc32=0000000g",
    "x:00000000",
    "md5:\u{a0}d41d8cd98f00b204e9800998ecf8427e\u{3000}",
    ":00000000",
    "sha1=da39a3ee5e6b4b0d3255bfef95601890afd80709",
    "09:30",
    " 9 : 5 ",
    "+9:+5",
    "24:00",
    "23:60",
    "9",
    "9:5:1",
    "\u{3000}9:05",
    "-1:00",
    "0",
    "1700000000",
    "18446744073709551615",
    "+5",
    "-3",
    "-9223372036854774801",
    "-9223372036854775808",
];

/// Every ending either table of `category` or `disguise` could hold, and some neither does.
const ENDINGS: &str = "mp4 mkv avi mov wmv flv webm m4v mpg mpeg 3gp ts mp3 flac wav aac ogg m4a wma \
    opus aiff alac pdf doc docx xls xlsx ppt pptx txt rtf odt ods odp epub mobi csv md exe msi dmg \
    pkg deb rpm appimage apk run snap flatpak zip rar 7z tar gz bz2 xz zst iso tgz cab jpg jpeg png \
    gif bmp svg webp tif tiff heic avif ico bin php js torrent m3u8";

/// What `edm_text` says, with room for any answer these texts can have.
fn ask(blood: TextRule, rule: u32, a: &[u8], b: &str) -> Option<String> {
    let mut out = vec![0u8; 16 * (a.len() + b.len()) + 256];
    let mut said = 0u64;
    // SAFETY: every pointer is to a live local, passed with its own length, and none overlap.
    let status = unsafe {
        blood(
            rule,
            a.as_ptr(),
            a.len(),
            b.as_ptr(),
            b.len(),
            out.as_mut_ptr(),
            out.len(),
            &mut said,
        )
    };
    match status {
        0 => Some(String::from_utf8_lossy(&out[..said as usize]).into_owned()),
        3 => None,
        _ => Some(format!("status {status}")),
    }
}

/// Every rule behind `edm_text`, each text against each. The numbers are `Rule`'s, in `blood.rs`.
fn text_rules_agree(blood: TextRule) {
    let mut texts: Vec<String> = NAMES
        .iter()
        .chain(LINES)
        .map(|t| (*t).to_string())
        .collect();
    texts.extend(ENDINGS.split_whitespace().map(|e| format!("a.{e}")));
    // A long title, with letters of one to four bytes and a space around byte 120.
    for letter in ["x", "é", "日", "🎬"] {
        for before in 114..122 {
            let head = "a".repeat(before);
            texts.push(format!("{head}{}", letter.repeat(9)));
            texts.push(format!("{head} {}", letter.repeat(9)));
            texts.push(format!("one two. {head}{}", letter.repeat(9)));
        }
    }
    let seconds = [
        "",
        "mp4",
        "é",
        "video/mp4",
        "AUDIO/x;y",
        "image/png",
        "text/html",
        "application/metalink+xml",
    ];

    let yes = |answer: bool| answer.then(String::new);
    let digest = |found: Option<checksum::Checksum>| {
        found.map(|c| format!("{} {}", c.algorithm.name(), c.expected))
    };
    let listing = |entries: Vec<ftp::Listed>| {
        let line = |e: &ftp::Listed| format!("{}{}\n", if e.folder { 'd' } else { 'f' }, e.name);
        Some(entries.iter().map(line).collect::<String>())
    };
    let rust = |rule: u32, a: &str, b: &str| -> Option<String> {
        match rule {
            1 => yes(ftp::is_ftp_in_rust(a)),
            2 => ftp::reply_code_in_rust(a)
                .map(|(code, last)| format!("{code}{}", if last { ' ' } else { '-' })),
            3 => ftp::epsv_port_in_rust(a).map(|n| n.to_string()),
            4 => ftp::pasv_port_in_rust(a).map(|n| n.to_string()),
            5 => ftp::number_in_in_rust(a).map(|n| n.to_string()),
            6 => listing(ftp::parse_mlsd_in_rust(a)),
            7 => listing(ftp::parse_list_in_rust(a)),
            8 => Some(probe::mime_essence_in_rust(Some(a))),
            9 => yes(probe::reserved_on_windows_in_rust(a)),
            10 => yes(metalink::is_metalink_in_rust(a, Some(b))),
            11 => Some(metalink::local_name_in_rust(a)),
            12 => yes(naming::is_meaningless_in_rust(a)),
            13 => naming::title_name_in_rust(a, b),
            14 => Some(category::classify_in_rust(a, Some(b)).folder().to_string()),
            15 => category::by_name_in_rust(a).map(|c| c.folder().to_string()),
            16 => category::portable_folder_in_rust(a)
                .err()
                .map(str::to_string),
            17 => digest(checksum::Checksum::parse_in_rust(a)),
            18 => digest(checksum::header_digest_in_rust(a, b)),
            33 => yes(category::one_folder_in_rust(a)),
            34 => a.parse().ok().map(crate::motw::quarantine_text_in_rust),
            35 => yes(crate::saved::is_object_in_rust(a.as_bytes())),
            36 => crate::lookalike::written_host_in_rust(a).map(str::to_string),
            37 => Some(metalink::rank_from_in_rust(a, b).to_string()),
            38 => Some(match crate::clicknload::key_of_in_rust(a) {
                Ok(key) => key.iter().map(|b| format!("{:02x}", b)).collect(),
                Err(msg) => format!("!{}", msg),
            }),
            _ => schedule::minutes_in_rust(a).map(|n| n.to_string()),
        }
    };
    let mut wrong = Vec::new();
    let mut compare = |rule: u32, a: &str, b: &str| {
        let answer = ask(blood, rule, a.as_bytes(), b);
        let expected = rust(rule, a, b);
        if answer != expected {
            wrong.push(format!(
                "rule {rule}, {a:?}, {b:?}: Blood {answer:?}, Rust {expected:?}"
            ));
        }
    };
    for a in &texts {
        for rule in (1..=19).chain([33, 34, 35, 36, 37, 38]) {
            match rule {
                10 | 13 | 14 => seconds.iter().for_each(|b| compare(rule, a, b)),
                18 | 37 => LINES.iter().for_each(|b| compare(rule, a, b)),
                _ => compare(rule, a, ""),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The HLS, DASH, saved-list and ledger rules.
fn stream_rules_agree(blood: TextRule, library: *mut c_void) {
    let master = "#EXTM3U\n\
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"a\",LANGUAGE=\"en-US\",NAME=\"English\",DEFAULT=YES,URI=\"en.m3u8\"\n\
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"a\",LANGUAGE=\"fra\",NAME=\"Français, VF\",URI=\"fr.m3u8\"\n\
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"b\",LANGUAGE=\"de\",CHARACTERISTICS=\"public.accessibility.describes-video\",URI=\"de-ad.m3u8\"\n\
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"b\",LANGUAGE=\"de\",URI=\"de.m3u8\"\n\
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"c\",NAME=\"silent\"\n\
#EXT-X-STREAM-INF:BANDWIDTH=1,AUDIO=\"a\"\nv.m3u8\n";
    let playlists = [
        "",
        master,
        "#EXTM3U\n#EXT-X-ENDLIST",
        "#ext-x-playlist-type:vod",
        "  #EXT-X-TARGETDURATION: 10 \r\nx.ts",
        "#EXT-X-TARGETDURATION:0",
        "#EXT-X-TARGETDURATION:61",
        "#EXT-X-TARGETDURATION:+4",
        "#EXT-X-TARGETDURATION:x\n#EXT-X-TARGETDURATION:9",
    ];
    let wants = [
        None,
        Some("en"),
        Some("fr"),
        Some("de"),
        Some("ja"),
        Some(""),
    ];
    let short = [
        "",
        "identity",
        "IDENTITY",
        " com.apple.streamingkeydelivery ",
        "skd://k",
        "data:text/plain,x",
        "HTTPS://h/k",
        "key.bin",
        "/k?a=1",
        "avc1.64001f",
        "mp4a.40.2,avc1",
        "vp09.00,opus",
        "wvtt",
        "hvc1, ec-3",
        "vorbis",
        "stpp.ttml.im1t",
        "AVC1",
        ",",
        "0-99",
        " 5 - 9 ",
        "9-5",
        "+1-2",
        "0-18446744073709551615",
        "1-2-3",
        "PT1H2M3.5S",
        "P1DT12H",
        "P1W",
        "P1Y",
        "PT",
        "P",
        "T1S",
        "PT1.2.3S",
        "P-1D",
        " PT0S ",
        "PT1e3S",
        "en",
        "1",
        "00000000000000000042",
        " 7\n",
        "-1",
        "18446744073709551616",
        "http://u:p@h.example/x y?q=1#f",
        "http://u@h/é",
        "ftp://a%40b:c@h/",
        "https://xn--pple-43d.com/",
        "https://аpple.com/x",
        "magnet:?xt=urn:btih:ab",
        "not a url",
        "http://[::1]:8080/",
        "x.MPD?y",
        "a.m3u8#t",
        "a.m3u",
    ];
    let templates = [
        "",
        "a$$b",
        "$RepresentationID$/$Number%05d$.m4s",
        "$Time$_$Bandwidth$",
        "$Number%099d$",
        "$Number%5d$",
        "$Nope$",
        "$Number",
        "é$Number$é",
        "$RepresentationID$$RepresentationID$$RepresentationID$$RepresentationID$",
    ];
    let long_id = "i d".repeat(200);

    let same = |rule: u32, a: &str, b: &str, rust: Option<String>, wrong: &mut Vec<String>| {
        let said = ask(blood, rule, a.as_bytes(), b);
        if said != rust {
            wrong.push(format!(
                "rule {rule} {a:?} {b:?}: Rust {rust:?}, Blood {said:?}"
            ));
        }
    };
    let yes = |answer: bool| answer.then(String::new);
    let wish = |want: Option<&str>| want.map(|w| format!("={w}")).unwrap_or_default();
    let mut wrong = Vec::new();

    for text in playlists.iter().chain(&short) {
        same(22, text, "", yes(stream::is_live_in_rust(text)), &mut wrong);
        let target = stream::target_duration_in_rust(text).to_string();
        same(23, text, "", Some(target), &mut wrong);
        for want in wants {
            for group in ["a", "b", "c", "d"] {
                let b = format!("{group}\n{}", wish(want));
                let rust = stream::audio_uri_in_rust(text, group, want);
                same(26, text, &b, rust, &mut wrong);
            }
            let rust = stream::ungrouped_audio_uri_in_rust(text, want);
            same(27, text, &wish(want), rust, &mut wrong);
        }
    }
    for a in short {
        let kind = |k| match k {
            stream::Kind::Hls => "h".to_string(),
            stream::Kind::Dash => "d".to_string(),
        };
        for b in ["", "application/DASH+XML", "audio/x-mpegURL", "video/mp4"] {
            let rust = stream::kind_of_in_rust(a, Some(b)).map(kind);
            same(20, a, b, rust, &mut wrong);
        }
        for b in short {
            same(
                24,
                a,
                b,
                yes(stream::protected_key_in_rust(a, b)),
                &mut wrong,
            );
        }
        same(25, a, "", yes(stream::picture_only_in_rust(a)), &mut wrong);
        let range = dash::byte_range_in_rust(a).map(|(x, y)| format!("{x} {y}"));
        same(28, a, "", range, &mut wrong);
        for webm in [false, true] {
            let fits = dash::fits_in_rust(a, webm);
            let said = format!("{}{}", u8::from(fits.mp4), u8::from(fits.matroska));
            same(30, a, if webm { "w" } else { "" }, Some(said), &mut wrong);
        }
        let done = download::ledger_done_in_rust(a).map(|n| n.to_string());
        same(32, a, "", done, &mut wrong);
    }
    for template in templates {
        for id in ["v1", "", &long_id] {
            let rust = dash::fill_in_rust(template, id, 500, 7, u64::MAX);
            let b = format!("500 7 {} {id}", u64::MAX);
            same(29, template, &b, rust, &mut wrong);
        }
    }
    for done in [0, 1, 42, u64::MAX] {
        let text = download::ledger_text_in_rust(done);
        same(31, &done.to_string(), "", Some(text), &mut wrong);
    }

    let heads: [&[u8]; 12] = [
        b"",
        b"G",
        b"\x47\x00",
        b"\0\0\0\x18ftypiso5",
        b"\0\0\0\x18sidx",
        b"\xff\xf1\x50",
        b"\xff\xfb\x90",
        b"ID3\x04\0\0\0\0\0\x02ab\xff\xf1",
        b"ID3\x04\0\x10\0\0\0\x00abcdefghij\xff\xf9",
        b"ID3\x04\0\0\xff\xff\xff\xff",
        b"ID3",
        b"WEBVTT",
    ];
    for head in heads {
        let rust = stream::container_of_head_in_rust(head).map(str::to_string);
        let said = ask(blood, 21, head, "");
        if said != rust {
            wrong.push(format!("head {head:?}: Rust {rust:?}, Blood {said:?}"));
        }
    }
    // SAFETY: the types are those `abi.blood` exports.
    let iso: unsafe extern "C" fn(*const u8, usize) -> f64 =
        unsafe { std::mem::transmute(symbol(library, "edm_iso_seconds")) };
    for text in short {
        // SAFETY: a live string, passed with its own length.
        let said = unsafe { iso(text.as_ptr(), text.len()) };
        let rust = dash::iso_seconds_in_rust(text);
        if (!said.is_nan()).then_some(said) != rust {
            wrong.push(format!("duration {text:?}: Rust {rust:?}, Blood {said}"));
        }
    }
    // SAFETY: as above.
    let window: unsafe extern "C" fn(f64, f64, f64, *mut u64, *mut u64) =
        unsafe { std::mem::transmute(symbol(library, "edm_live_window")) };
    let times = [
        -1.0,
        0.0,
        0.5,
        2.0,
        7.0,
        3600.0,
        1e12,
        1e301,
        f64::INFINITY,
        f64::NAN,
    ];
    for elapsed in times {
        for piece in times {
            for depth in times {
                let (mut first, mut count) = (0, 0);
                // SAFETY: both pointers are to live locals.
                unsafe { window(elapsed, piece, depth, &mut first, &mut count) };
                let rust = dash::live_window_in_rust(elapsed, piece, Some(depth));
                if (first, count) != rust {
                    wrong.push(format!(
                        "window {elapsed} {piece} {depth}: Rust {rust:?}, Blood {:?}",
                        (first, count)
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} differ: {:#?}",
        wrong.len(),
        &wrong[..wrong.len().min(20)]
    );
}
