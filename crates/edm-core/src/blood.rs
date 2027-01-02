// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Rules answered by `blood/edm-core` through its C ABI (`abi/abi.blood`). The planner's
//! are in `plan/blood.rs`.

use crate::category::Category;
use crate::checksum::{Algorithm, Checksum};
use crate::dash::Fits;
use crate::ftp::Listed;
use crate::queue::State;
use crate::retry::RETRY_AFTER_MOST;
use crate::stream::Kind;
use std::borrow::Cow;
use std::time::Duration;

extern "C" {
    fn edm_state_settled(state: u32) -> u32;
    fn edm_state_clearable(state: u32) -> u32;
    fn edm_webdav_is_webdav(url: *const u8, url_len: usize) -> u32;
    fn edm_webdav_as_web(
        url: *const u8,
        url_len: usize,
        out: *mut u8,
        room: usize,
        out_len: *mut u64,
    ) -> u32;
    fn edm_iso_seconds(text: *const u8, len: usize) -> f64;
    fn edm_live_window(elapsed: f64, piece: f64, depth: f64, first: *mut u64, count: *mut u64);
    fn edm_text(
        rule: u32,
        a: *const u8,
        a_len: usize,
        b: *const u8,
        b_len: usize,
        out: *mut u8,
        room: usize,
        out_len: *mut u64,
    ) -> u32;
    fn edm_retry_backoff(attempt: u32, asked: u32, asked_ms: u64) -> u64;
    fn edm_disguised(name: *const u8, name_len: usize, head: *const u8, head_len: usize) -> u32;
    fn edm_left_unwritten(received: u64, written: u64, handed_on: u64) -> u64;
}

fn kind(state: &State) -> u32 {
    match state {
        State::Queued => 0,
        State::Running => 1,
        State::Paused => 2,
        State::Completed => 3,
        State::Failed(_) => 4,
        State::Cancelled => 5,
    }
}

pub(crate) fn settled(state: &State) -> bool {
    // SAFETY: takes and returns a plain number.
    unsafe { edm_state_settled(kind(state)) != 0 }
}

pub(crate) fn clearable(state: &State) -> bool {
    // SAFETY: takes and returns a plain number.
    unsafe { edm_state_clearable(kind(state)) != 0 }
}

pub(crate) fn is_webdav(url: &str) -> bool {
    // SAFETY: a live string, passed with its own length and only read.
    unsafe { edm_webdav_is_webdav(url.as_ptr(), url.len()) != 0 }
}

pub(crate) fn as_web(url: &str) -> Cow<'_, str> {
    if !is_webdav(url) {
        return Cow::Borrowed(url);
    }
    // The web address is never longer than the WebDAV one by more than a letter; one for the NUL.
    let mut out = vec![0u8; url.len() + 2];
    let mut said = 0u64;
    // SAFETY: every pointer is to a live local, passed with its own length, and none overlap.
    let status = unsafe {
        edm_webdav_as_web(
            url.as_ptr(),
            url.len(),
            out.as_mut_ptr(),
            out.len(),
            &mut said,
        )
    };
    assert_eq!(status, 0, "the Blood core refused a WebDAV address");
    out.truncate(said as usize);
    Cow::Owned(String::from_utf8_lossy(&out).into_owned())
}

/// The rules `edm_text` answers, by the number `abi.blood` knows each by.
#[derive(Clone, Copy)]
#[repr(u32)]
enum Rule {
    IsFtp = 1,
    ReplyCode,
    EpsvPort,
    PasvPort,
    NumberIn,
    ParseMlsd,
    ParseList,
    MimeEssence,
    ReservedOnWindows,
    IsMetalink,
    LocalName,
    IsMeaningless,
    TitleName,
    Classify,
    ByName,
    PortableFolder,
    Checksum,
    HeaderDigest,
    Minutes,
    KindOf,
    ContainerOfHead,
    IsLive,
    TargetDuration,
    ProtectedKey,
    PictureOnly,
    AudioUri,
    UngroupedAudioUri,
    ByteRange,
    Fill,
    Fits,
    LedgerText,
    LedgerDone,
    OneFolder,
    QuarantineText,
    IsObject,
    WrittenHost,
    RankFrom,
    KeyOf,
}

/// What `rule` answers for `a` and `b`; `None` where its answer is none (or no).
fn text(rule: Rule, a: &str, b: &str) -> Option<String> {
    answer(rule, a.as_bytes(), b)
}

fn answer(rule: Rule, a: &[u8], b: &str) -> Option<String> {
    // Enough for most answers; a template or an address that grows is asked again.
    let mut out = vec![0u8; 2 * a.len() + b.len() + 256];
    loop {
        let mut said = 0u64;
        // SAFETY: every pointer is to a live local, passed with its own length, and none overlap.
        let status = unsafe {
            edm_text(
                rule as u32,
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
            2 => out.resize(out.len() * 4, 0),
            3 => return None,
            _ => {
                assert_eq!(status, 0, "the Blood core refused a text rule");
                out.truncate(said as usize);
                return Some(String::from_utf8_lossy(&out).into_owned());
            }
        }
    }
}

fn yes(rule: Rule, a: &str, b: &str) -> bool {
    text(rule, a, b).is_some()
}

fn number<T: std::str::FromStr>(rule: Rule, a: &str) -> Option<T> {
    text(rule, a, "")?.parse().ok()
}

pub(crate) fn one_folder(name: &str) -> bool {
    // Windows also refuses names it cannot make; the Blood rule does not know the system.
    yes(Rule::OneFolder, name, "")
        && (!cfg!(windows) || crate::category::portable_folder(name).is_ok())
}

pub(crate) fn quarantine_text(seconds: u64) -> String {
    text(Rule::QuarantineText, &seconds.to_string(), "").unwrap_or_default()
}

pub(crate) fn is_object(json: &[u8]) -> bool {
    answer(Rule::IsObject, json, "").is_some()
}

pub(crate) fn written_host(url: &str) -> Option<String> {
    text(Rule::WrittenHost, url, "")
}

pub(crate) fn rank_from(priority: &str, preference: &str) -> i64 {
    text(Rule::RankFrom, priority, preference)
        .and_then(|r| r.parse().ok())
        .unwrap_or(crate::metalink::UNRANKED)
}

pub(crate) fn key_of(jk: &str) -> String {
    text(Rule::KeyOf, jk, "").unwrap_or_default()
}

pub(crate) fn is_ftp(url: &str) -> bool {
    yes(Rule::IsFtp, url, "")
}

pub(crate) fn reply_code(line: &str) -> Option<(u16, bool)> {
    let said = text(Rule::ReplyCode, line, "")?;
    let last = said.ends_with(' ');
    Some((said.trim_end_matches([' ', '-']).parse().ok()?, last))
}

pub(crate) fn epsv_port(reply: &str) -> Option<u16> {
    number(Rule::EpsvPort, reply)
}

pub(crate) fn pasv_port(reply: &str) -> Option<u16> {
    number(Rule::PasvPort, reply)
}

pub(crate) fn number_in(reply: &str) -> Option<u64> {
    number(Rule::NumberIn, reply)
}

fn listed(rule: Rule, listing: &str) -> Vec<Listed> {
    text(rule, listing, "")
        .unwrap_or_default()
        .split_terminator('\n')
        .filter_map(|line| {
            let folder = line.starts_with('d');
            let name = line.get(1..)?.to_string();
            Some(Listed { name, folder })
        })
        .collect()
}

pub(crate) fn parse_mlsd(listing: &str) -> Vec<Listed> {
    listed(Rule::ParseMlsd, listing)
}

pub(crate) fn parse_list(listing: &str) -> Vec<Listed> {
    listed(Rule::ParseList, listing)
}

pub(crate) fn mime_essence(content_type: Option<&str>) -> String {
    text(Rule::MimeEssence, content_type.unwrap_or(""), "").unwrap_or_default()
}

pub(crate) fn reserved_on_windows(name: &str) -> bool {
    yes(Rule::ReservedOnWindows, name, "")
}

pub(crate) fn is_metalink(url: &str, content_type: Option<&str>) -> bool {
    yes(Rule::IsMetalink, url, content_type.unwrap_or(""))
}

pub(crate) fn local_name(raw: &str) -> String {
    text(Rule::LocalName, raw, "").unwrap_or_default()
}

pub(crate) fn is_meaningless(name: &str) -> bool {
    yes(Rule::IsMeaningless, name, "")
}

pub(crate) fn title_name(title: &str, extension: &str) -> Option<String> {
    text(Rule::TitleName, title, extension)
}

fn category(rule: Rule, filename: &str, content_type: &str) -> Option<Category> {
    let folder = text(rule, filename, content_type)?;
    Category::ALL.into_iter().find(|c| c.folder() == folder)
}

pub(crate) fn classify(filename: &str, content_type: Option<&str>) -> Category {
    category(Rule::Classify, filename, content_type.unwrap_or("")).unwrap_or(Category::Other)
}

pub(crate) fn by_name(filename: &str) -> Option<Category> {
    category(Rule::ByName, filename, "")
}

pub(crate) fn portable_folder(name: &str) -> Result<(), &'static str> {
    const WHY: [&str; 5] = [
        "it is empty",
        "it is not one folder",
        "it holds a character Windows cannot use in a name: < > : \" | ? *",
        "Windows cannot make a name ending in a dot",
        "Windows keeps that name for a device",
    ];
    match text(Rule::PortableFolder, name, "") {
        None => Ok(()),
        Some(why) => Err(WHY
            .into_iter()
            .find(|known| *known == why)
            .unwrap_or("it cannot be a folder's name")),
    }
}

fn digest(rule: Rule, a: &str, b: &str) -> Option<Checksum> {
    let said = text(rule, a, b)?;
    let (name, expected) = said.split_once(' ')?;
    let algorithm = [
        Algorithm::Crc32,
        Algorithm::Md5,
        Algorithm::Sha1,
        Algorithm::Sha256,
        Algorithm::Sha512,
    ]
    .into_iter()
    .find(|a| a.name() == name)?;
    Some(Checksum {
        algorithm,
        expected: expected.to_string(),
    })
}

pub(crate) fn checksum(written: &str) -> Option<Checksum> {
    digest(Rule::Checksum, written, "")
}

pub(crate) fn header_digest(name: &str, value: &str) -> Option<Checksum> {
    digest(Rule::HeaderDigest, name, value)
}

pub(crate) fn minutes(time: &str) -> Option<u32> {
    number(Rule::Minutes, time)
}

pub(crate) fn disguised(name: &str, head: &[u8]) -> Option<&'static str> {
    // SAFETY: a live string and slice, passed with their own lengths and only read.
    let what = unsafe { edm_disguised(name.as_ptr(), name.len(), head.as_ptr(), head.len()) };
    match what {
        1 => Some("a Windows program"),
        2 => Some("a Linux program"),
        3 => Some("a macOS program"),
        4 => Some("an Android app’s code"),
        5 => Some("a script"),
        _ => None,
    }
}

pub(crate) fn backoff(attempt: u32, retry_after: Option<Duration>) -> Duration {
    let asked = retry_after.map(|asked| asked.min(RETRY_AFTER_MOST).as_millis() as u64);
    // SAFETY: takes and returns plain numbers.
    Duration::from_millis(unsafe {
        edm_retry_backoff(attempt, asked.is_some().into(), asked.unwrap_or(0))
    })
}

pub(crate) fn kind_of(url: &str, content_type: Option<&str>) -> Option<Kind> {
    match text(Rule::KindOf, url, content_type.unwrap_or_default())?.as_str() {
        "d" => Some(Kind::Dash),
        _ => Some(Kind::Hls),
    }
}

pub(crate) fn container_of_head(head: &[u8]) -> Option<&'static str> {
    let said = answer(Rule::ContainerOfHead, head, "")?;
    ["ts", "mp4", "aac"].into_iter().find(|name| *name == said)
}

pub(crate) fn is_live(media: &str) -> bool {
    yes(Rule::IsLive, media, "")
}

pub(crate) fn target_duration(media: &str) -> u64 {
    number(Rule::TargetDuration, media).unwrap_or(6)
}

pub(crate) fn protected_key(format: &str, uri: &str) -> bool {
    yes(Rule::ProtectedKey, format, uri)
}

pub(crate) fn picture_only(codecs: &str) -> bool {
    yes(Rule::PictureOnly, codecs, "")
}

fn wish(want: Option<&str>) -> String {
    want.map(|tag| format!("={tag}")).unwrap_or_default()
}

pub(crate) fn audio_uri(master: &str, group: &str, want: Option<&str>) -> Option<String> {
    text(Rule::AudioUri, master, &format!("{group}\n{}", wish(want)))
}

pub(crate) fn ungrouped_audio_uri(master: &str, want: Option<&str>) -> Option<String> {
    text(Rule::UngroupedAudioUri, master, &wish(want))
}

pub(crate) fn iso_seconds(text: &str) -> Option<f64> {
    // SAFETY: the pointer is to a live string, passed with its own length.
    let seconds = unsafe { edm_iso_seconds(text.as_ptr(), text.len()) };
    (!seconds.is_nan()).then_some(seconds)
}

pub(crate) fn byte_range(range: &str) -> Option<(u64, u64)> {
    let said = text(Rule::ByteRange, range, "")?;
    let (first, last) = said.split_once(' ')?;
    Some((first.parse().ok()?, last.parse().ok()?))
}

pub(crate) fn fill(
    template: &str,
    id: &str,
    bandwidth: u64,
    number: u64,
    time: u64,
) -> Option<String> {
    text(
        Rule::Fill,
        template,
        &format!("{bandwidth} {number} {time} {id}"),
    )
}

pub(crate) fn fits(codecs: &str, webm: bool) -> Fits {
    let said = text(Rule::Fits, codecs, if webm { "w" } else { "" }).unwrap_or_default();
    Fits {
        mp4: said.starts_with('1'),
        matroska: said.ends_with('1'),
    }
}

pub(crate) fn live_window(elapsed: f64, piece: f64, depth: Option<f64>) -> (u64, u64) {
    let (mut first, mut count) = (0, 0);
    // SAFETY: both pointers are to live locals.
    unsafe { edm_live_window(elapsed, piece, depth.unwrap_or(0.0), &mut first, &mut count) };
    (first, count)
}

pub(crate) fn ledger_text(done: u64) -> String {
    text(Rule::LedgerText, &done.to_string(), "").unwrap_or_default()
}

pub(crate) fn ledger_done(said: &str) -> Option<u64> {
    number(Rule::LedgerDone, said)
}

pub(crate) fn left_unwritten(received: u64, written: u64, handed_on: u64) -> u64 {
    // SAFETY: takes and returns plain numbers.
    unsafe { edm_left_unwritten(received, written, handed_on) }
}
