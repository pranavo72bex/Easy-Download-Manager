// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Cutting a file into the ranges that will be fetched at once.
//!
//! This is the decision download managers are really named for: one connection is limited by
//! the server's willingness to serve one connection, and several are not. The
//! arithmetic is small, so it lives on its own where it can be reasoned about
//! without a socket in the way.

use std::path::Path;

/// One piece of the file, as a byte range that includes both ends.
///
/// `done` is how much of it is already on disk. A ranged download writes
/// every range into one staged file at its own offset, so each range's
/// `done` is written down in a ledger of its own (`done-NNNN` beside the
/// plan), always after the bytes it speaks for and never ahead of them; the
/// end of what it vouches for is fetched again and compared on a resume.
/// Streams and FTP still stage a part file per piece, whose length is this
/// number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    /// The first byte of the range, inclusive.
    pub start: u64,
    /// The last byte of the range, inclusive.
    pub end: u64,
    /// How many of its bytes are on disk, from the start.
    pub done: u64,
}

impl Segment {
    /// How many bytes this range covers in total.
    ///
    /// Saturating, because a file of unknown length is planned as one range
    /// ending at `u64::MAX`, and `MAX - 0 + 1` panicked in a debug build and
    /// wrapped to an empty range — "finished" before a byte was fetched — in
    /// a release one.
    #[cfg_attr(kani, kani::requires(self.start <= self.end))]
    #[cfg_attr(
        kani,
        kani::ensures(|result: &u64| *result >= 1
            && *result == self.end.saturating_sub(self.start).saturating_add(1))
    )]
    pub fn span(&self) -> u64 {
        (self.end - self.start).saturating_add(1)
    }

    /// Where the next request for this range should begin.
    #[must_use]
    #[cfg_attr(kani, kani::requires(self.start <= self.end))]
    #[cfg_attr(kani, kani::ensures(|result: &u64| *result == self.start.saturating_add(self.done)))]
    pub fn cursor(&self) -> u64 {
        self.start.saturating_add(self.done)
    }

    /// Whether the whole range is on disk.
    #[must_use]
    #[cfg_attr(kani, kani::requires(self.start <= self.end))]
    #[cfg_attr(kani, kani::ensures(|result: &bool| *result == (self.done >= self.span())))]
    pub fn finished(&self) -> bool {
        self.done >= self.span()
    }
}

/// Below this, splitting costs more in round trips than it wins in
/// parallelism — the connections spend their time being set up rather than
/// carrying bytes. Reference A cuts a 100 KB file into pieces down to about
/// 14 KB; lowering this to match opens every connection at once
/// on a small file from a fast server, which the browser check (contract row
/// B36: "no more connections than it needs") refuses, so it waits for the
/// maintainer's word.
pub const MIN_SEGMENT: u64 = 1024 * 1024;

/// Browsers cap connections per host at six and no amount of asking changes
/// it. A program has no such ceiling, which is most of the reason this is a
/// program — but a server that is asked for sixty-four ranges at once will
/// often answer by refusing all of them.
pub const MAX_CONNECTIONS: usize = 64;

/// The range slices a file of `size` bytes is cut into where its density is Auto: two under
/// 20 MB, 32 past it (issue 362: fast from the start; `grow` adds more while they help).
#[cfg_attr(kani, kani::ensures(|result: &usize| *result == 2 || *result == 32))]
pub fn slices_for(size: u64) -> usize {
    const MB: u64 = 1024 * 1024;
    match size {
        s if s < 20 * MB => 2,
        _ => 32,
    }
}

/// Cuts a file of `size` bytes into at most `connections` ranges.
///
/// A file that cannot be resumed is one range whatever the setting says: a
/// server that will not serve ranges cannot serve several of them either, and
/// asking anyway turns one working download into eight failing ones.
#[cfg_attr(
    kani,
    kani::ensures(|result: &Vec<Segment>| plan_ensures(
        size,
        connections,
        resumable,
        result.as_slice()
    ))
)]
pub fn plan(size: Option<u64>, connections: usize, resumable: bool) -> Vec<Segment> {
    // An unknown length cannot be divided. It is streamed to its end instead,
    // which is what a browser would have done unaided.
    let Some(size) = size else {
        return vec![Segment {
            start: 0,
            end: u64::MAX,
            done: 0,
        }];
    };
    if size == 0 {
        return vec![Segment {
            start: 0,
            end: 0,
            done: 0,
        }];
    }
    if !resumable {
        return vec![Segment {
            start: 0,
            end: size - 1,
            done: 0,
        }];
    }

    let wanted = connections.clamp(1, MAX_CONNECTIONS) as u64;
    // Never so many that the pieces stop being worth fetching separately.
    let count = wanted.min((size / MIN_SEGMENT).max(1));
    ranges(size, count)
}

/// The last byte of the range that begins at `start`: `each` bytes on, or the
/// end of the file for the `last` one, which takes the remainder, so rounding
/// never leaves a few bytes at the end belonging to nobody.
#[cfg_attr(kani, kani::requires(each >= 1 && start < size && (last || each < size - start)))]
#[cfg_attr(
    kani,
    kani::ensures(|end: &u64| if last {
        *end == size - 1
    } else {
        *end >= start && *end - start == each - 1 && *end < size - 1
    })
)]
fn range_end(size: u64, each: u64, start: u64, last: bool) -> u64 {
    if last {
        size - 1
    } else {
        start + each - 1
    }
}

/// Cuts `size` bytes into exactly `count` contiguous ranges, each beginning
/// where the one before it ended.
fn ranges(size: u64, count: u64) -> Vec<Segment> {
    let each = size / count;
    // Not `with_capacity`: Kani's solver cannot take a symbolic capacity, and
    // the code proved is the code that ships. At most 128 small entries.
    let mut out = Vec::new();
    let mut start = 0;
    for i in 0..count {
        let end = range_end(size, each, start, i == count - 1);
        out.push(Segment {
            start,
            end,
            done: 0,
        });
        start = end + 1;
    }
    out
}

/// Whether `result` tiles `size` bytes exactly: untouched ranges starting at
/// byte 0, ending at byte `size - 1`, adjacent with no gap or overlap, and
/// none empty.
#[cfg(kani)]
fn covers_exactly(result: &[Segment], size: u64) -> bool {
    let n = result.len();
    if n == 0 {
        return false;
    }
    // No range is partly done at plan time.
    for seg in result {
        if seg.done != 0 {
            return false;
        }
    }
    if size == 0 {
        return n == 1 && result[0].start == 0 && result[0].end == 0;
    }
    if result[0].start != 0 || result[n - 1].end != size - 1 {
        return false;
    }
    // Contiguous: no byte in two ranges and none in none.
    let mut i = 1;
    while i < n {
        if result[i].start != result[i - 1].end.wrapping_add(1) {
            return false;
        }
        i += 1;
    }
    // No empty range.
    let mut i = 0;
    while i < n {
        if result[i].start > result[i].end {
            return false;
        }
        i += 1;
    }
    true
}

/// Postcondition of [`plan`]: every range it returns is untouched, and the
/// ranges tile the file exactly with no gap, no overlap, and no empty piece.
#[cfg(kani)]
fn plan_ensures(
    size: Option<u64>,
    connections: usize,
    resumable: bool,
    result: &[Segment],
) -> bool {
    let Some(size) = size else {
        return result.len() == 1
            && result[0].start == 0
            && result[0].end == u64::MAX
            && result[0].done == 0;
    };
    if size == 0 {
        return result.len() == 1
            && result[0].start == 0
            && result[0].end == 0
            && result[0].done == 0;
    }
    if !resumable {
        return result.len() == 1
            && result[0].start == 0
            && result[0].end == size - 1
            && result[0].done == 0;
    }
    if !covers_exactly(result, size) {
        return false;
    }
    // Exactly as many ranges as the connection and size limits allow.
    let wanted = connections.clamp(1, MAX_CONNECTIONS) as u64;
    let expected = wanted.min((size / MIN_SEGMENT).max(1));
    result.len() as u64 == expected
}

/// Postcondition of [`pieces`]: the same exact tiling as [`plan_ensures`],
/// with the expected piece count.
#[cfg(kani)]
fn pieces_ensures(
    size: Option<u64>,
    connections: usize,
    resumable: bool,
    result: &[Segment],
) -> bool {
    let Some(size) = size else {
        return result.len() == 1
            && result[0].start == 0
            && result[0].end == u64::MAX
            && result[0].done == 0;
    };
    if size == 0 {
        return result.len() == 1
            && result[0].start == 0
            && result[0].end == 0
            && result[0].done == 0;
    }
    let wanted = connections.clamp(1, MAX_CONNECTIONS) as u64;
    let by_size = (size / MIN_SEGMENT).max(1);
    let expected = if !resumable || wanted.min(by_size) <= 1 {
        1
    } else {
        (wanted * PIECES_PER_CONNECTION as u64)
            .min(MAX_PIECES)
            .min(by_size)
    };
    covers_exactly(result, size) && result.len() as u64 == expected
}

/// How many pieces each connection's share of a file is cut into.
///
/// One fixed range per connection let one slow connection hold a whole
/// share of the file while the others sat finished: 8.4s for 32 MB over
/// eight connections with one at 512 KB/s (`tests/speed.rs`). Cut finer, a
/// connection that finishes takes the next piece, so the slow one only ever
/// holds a small one. This is the start of dynamic segmentation; the rest
/// is in `download.rs`, where a connection with no piece left halves the
/// largest range still being fetched.
pub const PIECES_PER_CONNECTION: usize = 4;

/// The most pieces a file is cut into, whatever the connections.
pub const MAX_PIECES: u64 = 128;

/// Cuts a file into the pieces `connections` connections take in turn: about
/// [`PIECES_PER_CONNECTION`] each, none smaller than [`MIN_SEGMENT`].
#[cfg_attr(
    kani,
    kani::ensures(|result: &Vec<Segment>| pieces_ensures(
        size,
        connections,
        resumable,
        result.as_slice()
    ))
)]
pub fn pieces(size: Option<u64>, connections: usize, resumable: bool) -> Vec<Segment> {
    let Some(size) = size else {
        return vec![Segment {
            start: 0,
            end: u64::MAX,
            done: 0,
        }];
    };
    if size == 0 {
        return vec![Segment {
            start: 0,
            end: 0,
            done: 0,
        }];
    }
    let wanted = connections.clamp(1, MAX_CONNECTIONS) as u64;
    let by_size = (size / MIN_SEGMENT).max(1);
    // Where `plan` itself would make one range, there is nothing to refine:
    // return that range without building a plan only to throw it away.
    if !resumable || wanted.min(by_size) <= 1 {
        return ranges(size, 1);
    }
    let count = (wanted * PIECES_PER_CONNECTION as u64)
        .min(MAX_PIECES)
        .min(by_size);
    ranges(size, count)
}

/// The plan a set of staged parts was fetched under.
///
/// Part files and ledgers are matched to ranges by index, and an index says nothing
/// about the offset it was written at: the same `part-0001` is bytes
/// 512M–1G under an eight-way plan and 256M–512M under a sixteen-way one.
/// A start that re-planned from the connection setting of the moment would,
/// after a pause and a change of the setting, splice one plan's bytes into
/// another's offsets and report the result Completed. The plan is
/// written down when the parts are first staged and read back before they
/// are adopted, so a resume finishes the plan it started rather than the
/// one the settings now suggest.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Recorded {
    /// The file's size, where the server said.
    pub size: Option<u64>,
    /// Whether the server answered range requests.
    pub resumable: bool,
    /// `(start, end)` of each range, in part-file order.
    pub ranges: Vec<(u64, u64)>,
    /// The ETag or Last-Modified of the file the parts are bytes of.
    ///
    /// `If-Range` guards one run only. Across a pause the next run probes
    /// the file as it is now and sends *that* validator as the condition, so
    /// a file republished at the same length would be served as a range of
    /// the new version and appended to parts of the old one — reported
    /// Completed and matching neither. Parts are adopted only under the
    /// validator they were fetched under. A plan with none is adopted only
    /// from a server that offers none.
    #[serde(default)]
    pub validator: Option<String>,
}

/// The plan's format number (`crate::saved`): 1, [`Recorded`]'s fields beside `format`.
const FORMAT: u32 = 1;

/// Where the plan is written, beside the parts it describes.
pub fn record_path(parts_dir: &Path) -> std::path::PathBuf {
    parts_dir.join(crate::paths::PLAN)
}

/// Writes the plan the parts in `parts_dir` are being fetched under.
pub fn record(
    parts_dir: &Path,
    size: Option<u64>,
    resumable: bool,
    validator: Option<&str>,
    segments: &[Segment],
) -> std::io::Result<()> {
    let recorded = Recorded {
        size,
        resumable,
        ranges: segments.iter().map(|s| (s.start, s.end)).collect(),
        validator: validator.map(str::to_owned),
    };
    let json = serde_json::to_vec(&crate::saved::Stamped {
        format: FORMAT,
        body: &recorded,
    })
    .map_err(std::io::Error::other)?;
    /* Rewritten at every split, so not waited onto the disk: a flush each
     * time held every connection behind it and halved a fast download. A
     * power cut can leave the plan before the last split, which still covers
     * every byte (a split only shortens a range), or an empty one, whose
     * parts are then fetched again — slower, never wrong. */
    crate::write_atomic_unsynced(&record_path(parts_dir), &json)
}

/// The plan the parts in `parts_dir` were staged under, if one was written whose ranges
/// cover the file once: a damaged one is as good as none.
pub fn recorded(parts_dir: &Path) -> Option<Recorded> {
    let bytes = std::fs::read(record_path(parts_dir)).ok()?;
    let plan: Recorded = serde_json::from_slice(&bytes).ok()?;
    // A split writes the back half last, so they are not in the file's order.
    let mut in_order = plan.ranges.clone();
    in_order.sort_unstable();
    covers_once(&in_order, plan.size).then_some(plan)
}

/// Whether `ranges`, in the file's order, hold every byte of a file of `size` bytes (to
/// `u64::MAX` where that is unknown) exactly once. An empty file's one range is `(0, 0)`.
fn covers_once(ranges: &[(u64, u64)], size: Option<u64>) -> bool {
    let last = size.map_or(u64::MAX, |size| size.saturating_sub(1));
    let mut next = Some(0);
    for &(start, end) in ranges {
        if next != Some(start) || end < start {
            return false;
        }
        next = end.checked_add(1);
    }
    ranges.last().is_some_and(|range| range.1 == last)
}

impl Recorded {
    /// The segments this plan describes, none of them started: what is on
    /// disk is adopted afterwards, from the files themselves.
    pub fn segments(&self) -> Vec<Segment> {
        self.ranges
            .iter()
            .map(|&(start, end)| Segment {
                start,
                end,
                done: 0,
            })
            .collect()
    }
}

/// How many connections a download opens: by its size where slices are by size, under the
/// limit found for the server the address led on to in this run of EDM.
pub(crate) fn connections_for(size: Option<u64>, url: &str, options: &crate::Options) -> usize {
    let wanted = match size {
        Some(size) if options.slices_by_size => slices_for(size),
        _ => options.connections,
    };
    wanted.min(crate::agents::ceiling_for(url).unwrap_or(usize::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_slices_grow_with_the_file() {
        const MB: u64 = 1024 * 1024;
        assert_eq!(slices_for(5 * MB), 2);
        assert_eq!(slices_for(100 * MB), 32);
        assert_eq!(slices_for(4096 * MB), 32);
    }

    #[test]
    fn a_recorded_plan_reads_back_as_it_was_written() {
        let dir = tempfile::tempdir().unwrap();
        let planned = plan(Some(80 * MIN_SEGMENT), 8, true);
        record(
            dir.path(),
            Some(80 * MIN_SEGMENT),
            true,
            Some("\"v1\""),
            &planned,
        )
        .unwrap();
        let back = recorded(dir.path()).expect("the plan was not recorded");
        assert_eq!(back.segments(), planned);
        assert_eq!(back.size, Some(80 * MIN_SEGMENT));
        assert!(back.resumable);
        let written = std::fs::read(record_path(dir.path())).unwrap();
        assert_eq!(crate::saved::format_of(&written), FORMAT);
        // A plan from before the numbers reads the same.
        let mut fields: serde_json::Value = serde_json::from_slice(&written).unwrap();
        fields.as_object_mut().unwrap().remove("format");
        std::fs::write(record_path(dir.path()), fields.to_string()).unwrap();
        assert_eq!(recorded(dir.path()), Some(back));
    }

    /// A plan file whose ranges do not cover the file once is no plan: its parts would be
    /// joined with bytes missing, or written over each other.
    #[test]
    fn a_plan_that_does_not_cover_its_file_once_is_not_read() {
        let dir = tempfile::tempdir().unwrap();
        let read = |size: Option<u64>, ranges: &[(u64, u64)]| {
            let body = serde_json::json!({"size": size, "resumable": true, "ranges": ranges});
            std::fs::write(record_path(dir.path()), body.to_string()).unwrap();
            recorded(dir.path()).is_some()
        };
        let most = u64::MAX;
        // A split puts the back half last.
        assert!(read(Some(100), &[(0, 24), (50, 99), (25, 49)]));
        assert!(read(Some(0), &[(0, 0)]));
        assert!(read(None, &[(0, most)]));
        assert!(!read(Some(100), &[]), "no range");
        assert!(!read(Some(100), &[(0, 49), (51, 99)]), "a byte missed");
        assert!(!read(Some(100), &[(0, 50), (50, 99)]), "a byte twice");
        assert!(!read(Some(100), &[(0, 98)]), "too short");
        assert!(!read(Some(100), &[(0, 100)]), "too long");
        assert!(!read(Some(100), &[(9, 3), (0, 99)]), "backwards");
        assert!(!read(Some(100), &[(0, most), (0, 99)]), "past counting");
        assert!(!read(None, &[(0, 9)]), "an end where none is known");
    }

    #[test]
    fn splits_into_the_asked_for_number() {
        let s = plan(Some(80 * MIN_SEGMENT), 8, true);
        assert_eq!(s.len(), 8);
        assert_eq!(s[0].start, 0);
        // Contiguous, with no byte in two ranges and none in none.
        for pair in s.windows(2) {
            assert_eq!(pair[1].start, pair[0].end + 1);
        }
        assert_eq!(s.last().unwrap().end, 80 * MIN_SEGMENT - 1);
    }

    #[test]
    fn covers_every_byte_when_the_size_does_not_divide_evenly() {
        let size = 10 * MIN_SEGMENT + 7;
        let s = plan(Some(size), 8, true);
        let covered: u64 = s.iter().map(|x| x.span()).sum();
        assert_eq!(covered, size, "the plan lost or duplicated bytes");
    }

    #[test]
    fn a_small_file_is_not_split_into_slivers() {
        // Eight connections over half a megabyte is eight setups and no gain.
        assert_eq!(plan(Some(MIN_SEGMENT / 2), 8, true).len(), 1);
    }

    #[test]
    fn a_server_without_ranges_gets_one_connection() {
        assert_eq!(plan(Some(100 * MIN_SEGMENT), 8, false).len(), 1);
    }

    #[test]
    fn an_unknown_length_is_streamed_whole() {
        let s = plan(None, 8, true);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].end, u64::MAX);
    }

    #[test]
    fn an_empty_file_still_has_something_to_do() {
        assert_eq!(plan(Some(0), 8, true).len(), 1);
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    /// A plan file is read as a plan just where every byte of the file is in one range and
    /// no range holds a byte past it: any three ranges, any size.
    #[kani::proof]
    #[kani::unwind(5)]
    fn verify_covers_once() {
        let ranges: [(u64, u64); 3] = kani::any();
        let count: usize = kani::any();
        kani::assume(count <= ranges.len());
        let ranges = &ranges[..count];
        let size: Option<u64> = kani::any();
        let last = size.map_or(u64::MAX, |size| size.saturating_sub(1));
        let covers = covers_once(ranges, size);
        kani::cover!(covers && count == 3 && size.is_some());
        kani::cover!(covers && size.is_none());
        kani::cover!(covers && size == Some(0));
        kani::cover!(!covers && count == 3);
        let byte: u64 = kani::any();
        let holding = ranges
            .iter()
            .filter(|(start, end)| *start <= byte && byte <= *end)
            .count();
        if covers {
            assert_eq!(holding, usize::from(byte <= last));
            assert!(ranges.iter().all(|(start, end)| start <= end));
        }
    }

    /// What [`plan`] gives, written down, is read back as a plan.
    #[kani::proof]
    #[kani::unwind(4)]
    fn verify_a_plan_covers_once() {
        let size: Option<u64> = kani::any();
        kani::assume(size.is_none_or(|size| size <= MAX_SIZE));
        let planned = plan(size, 2, kani::any());
        kani::cover!(planned.len() == 2);
        let mut ranges = [(0, 0); 2];
        for (range, segment) in ranges.iter_mut().zip(&planned) {
            *range = (segment.start, segment.end);
        }
        assert!(covers_once(&ranges[..planned.len()], size));
    }

    // `plan` and `pieces` are proved end to end below three segments: zero,
    // under MIN_SEGMENT, an exact multiple, and every remainder with two ranges.
    // `verify_range_end`, `verify_ranges_*` and `verify_equal_shares_fit` carry
    // the tiling to every `u64` size (docs/context/kani.md says how far).
    const MAX_SIZE: u64 = 3 * MIN_SEGMENT - 1;

    /// One step of the loop in [`ranges`], for every `u64`.
    #[kani::proof_for_contract(range_end)]
    fn verify_range_end() {
        let last: bool = kani::any();
        kani::cover!(last);
        kani::cover!(!last);
        range_end(kani::any(), kani::any(), kani::any(), last);
    }

    /// `count` equal shares never pass the end of the file, and none is empty:
    /// what [`range_end`] requires of the loop that calls it.
    #[kani::proof]
    #[kani::solver(kissat)]
    fn verify_equal_shares_fit() {
        let size: u64 = kani::any();
        let count = u64::from(kani::any::<u8>());
        kani::assume(count >= 1 && count <= MAX_PIECES && size >= count);
        kani::cover!(count == MAX_PIECES);
        let each = size / count;
        assert!(each >= 1);
        assert!(each.checked_mul(count).is_some_and(|all| all <= size));
    }

    /// The whole loop, for every `u64` size, at `count` ranges.
    fn ranges_tile(count: u64) {
        let size: u64 = kani::any();
        kani::assume(size >= count);
        kani::cover!(size == u64::MAX);
        let out = ranges(size, count);
        assert!(out.len() as u64 == count);
        assert!(covers_exactly(&out, size));
    }

    #[kani::proof]
    #[kani::unwind(5)]
    fn verify_ranges_up_to_four() {
        let count: u64 = kani::any();
        kani::assume(count >= 1 && count <= 4);
        ranges_tile(count);
    }

    #[kani::proof]
    #[kani::unwind(9)]
    fn verify_ranges_eight() {
        ranges_tile(8);
    }

    #[kani::proof_for_contract(Segment::span)]
    #[kani::unwind(1)]
    fn verify_segment_span() {
        let start: u64 = kani::any();
        let end: u64 = kani::any();
        kani::assume(start <= end);
        // Both a one-byte range and a full-width range must be reachable.
        kani::cover!(start == end);
        kani::cover!(start < end && end == u64::MAX);
        let seg = Segment {
            start,
            end,
            done: 0,
        };
        let span = seg.span();
        assert!(span >= 1);
        assert_eq!(span, end.wrapping_sub(start).saturating_add(1));
    }

    #[kani::proof_for_contract(Segment::cursor)]
    #[kani::unwind(1)]
    fn verify_segment_cursor() {
        let start: u64 = kani::any();
        let end: u64 = kani::any();
        let done: u64 = kani::any();
        kani::assume(start <= end);
        // Both an untouched and a half-done range must be reachable.
        kani::cover!(done == 0);
        kani::cover!(done > 0 && done < end.saturating_sub(start).saturating_add(1));
        let seg = Segment { start, end, done };
        let cursor = seg.cursor();
        assert_eq!(cursor, start.saturating_add(done));
    }

    #[kani::proof_for_contract(Segment::finished)]
    #[kani::unwind(1)]
    fn verify_segment_finished() {
        let start: u64 = kani::any();
        let end: u64 = kani::any();
        let done: u64 = kani::any();
        kani::assume(start <= end);
        // Both an unfinished and a finished range must be reachable.
        kani::cover!(done == 0);
        kani::cover!(done >= end.saturating_sub(start).saturating_add(1));
        let seg = Segment { start, end, done };
        let finished = seg.finished();
        assert_eq!(
            finished,
            done >= end.saturating_sub(start).saturating_add(1)
        );
    }

    #[kani::proof_for_contract(slices_for)]
    #[kani::unwind(1)]
    fn verify_slices_for() {
        let size: u64 = kani::any();
        let result = slices_for(size);
        // Both Auto branches must be reachable, so the proof is not vacuous.
        kani::cover!(size < 20 * 1024 * 1024);
        kani::cover!(size >= 20 * 1024 * 1024);
        assert!(result == 2 || result == 32);
    }

    #[kani::proof]
    #[kani::unwind(3)]
    fn verify_plan() {
        let size: Option<u64> = kani::any();
        let connections: usize = kani::any();
        let resumable: bool = kani::any();
        kani::assume(size.map_or(true, |s| s <= MAX_SIZE));
        // Guard against a vacuous proof: the multi-range branch is reachable.
        kani::cover!(resumable && connections > 1 && size.is_some_and(|s| s >= 2 * MIN_SEGMENT));
        let out = plan(size, connections, resumable);
        assert!(plan_ensures(size, connections, resumable, &out));
    }

    #[kani::proof]
    #[kani::unwind(3)]
    fn verify_pieces() {
        let size: Option<u64> = kani::any();
        let connections: usize = kani::any();
        let resumable: bool = kani::any();
        kani::assume(size.map_or(true, |s| s <= MAX_SIZE));
        // Guard against a vacuous proof: this branch must be reachable.
        kani::cover!(resumable && connections > 1 && size.is_some_and(|s| s >= 2 * MIN_SEGMENT));
        let out = pieces(size, connections, resumable);
        assert!(pieces_ensures(size, connections, resumable, &out));
    }
}
