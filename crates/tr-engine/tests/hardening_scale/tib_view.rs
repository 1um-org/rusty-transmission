use std::path::Path;
use std::time::{Duration, Instant};

use tr_codec::json::Value;
use tr_engine::torrent::limits::SessionLimitValues;
use tr_engine::torrent::queue::QueueConfig;
use tr_engine::torrent::state::TorrentEntry;
use tr_engine::view::torrent_scalars::TorrentView;
use tr_engine::view::{
    TorrentGetFormat, TorrentGetIds, TorrentGetMode, TorrentGetReq, torrent_get_page,
};

use super::common::{BLOCK, FILE0, FILE1, TEN_TIB, TestResult, ten_tib_entry};

const FIELDS: [&str; 6] = [
    "left_until_done",
    "size_when_done",
    "have_valid",
    "percent_done",
    "files",
    "file_stats",
];
const FILE2: u64 = TEN_TIB - FILE0 - FILE1;
const SCAN_BOUND: Duration = Duration::from_secs(10);
const EPS: f64 = 1e-12;

struct Got {
    left: u64,
    size_when_done: u64,
    have_valid: u64,
    percent: f64,
    /// `(length, bytes_completed)` per entry of `"files"`.
    files: Vec<(u64, u64)>,
    /// `bytes_completed` per entry of `"file_stats"`.
    stats: Vec<u64>,
}

fn field_u64(item: &Value, key: &str) -> Result<u64, Box<dyn std::error::Error>> {
    Ok(item
        .get(key)
        .and_then(Value::as_u64)
        .ok_or("missing file field")?)
}

fn project(entry: &TorrentEntry) -> Result<(Got, Duration), Box<dyn std::error::Error>> {
    let queue = QueueConfig::default();
    let views = [TorrentView {
        entry,
        queue: &queue,
        limit_defaults: SessionLimitValues::default(),
        torrent_dir: Path::new("/t"),
        metrics: Default::default(),
    }];
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: FIELDS.iter().map(|f| (*f).to_owned()).collect(),
        format: TorrentGetFormat::Object,
    };
    let start = Instant::now();
    let page = torrent_get_page(&req, TorrentGetMode::SyncSnapshot, 1, 1_000, &views, &[])?;
    let elapsed = start.elapsed();
    let row = page.rows.first().ok_or("no row")?;
    let num = |key: &str| row.get(key).and_then(Value::as_u64).ok_or("missing field");
    let got = Got {
        left: num("left_until_done")?,
        size_when_done: num("size_when_done")?,
        have_valid: num("have_valid")?,
        percent: row
            .get("percent_done")
            .and_then(Value::as_f64)
            .ok_or("missing percent_done")?,
        files: row
            .get("files")
            .and_then(Value::as_array)
            .ok_or("missing files")?
            .iter()
            .map(|f| Ok((field_u64(f, "length")?, field_u64(f, "bytes_completed")?)))
            .collect::<Result<_, Box<dyn std::error::Error>>>()?,
        stats: row
            .get("file_stats")
            .and_then(Value::as_array)
            .ok_or("missing file_stats")?
            .iter()
            .map(|f| field_u64(f, "bytes_completed"))
            .collect::<Result<_, Box<dyn std::error::Error>>>()?,
    };
    Ok((got, elapsed))
}

#[test]
fn geometry_is_ten_tib_scale() -> TestResult {
    let entry = ten_tib_entry()?;
    let blocks = entry.torrent.blocks;
    assert_eq!(blocks.total_size(), TEN_TIB);
    assert_eq!(blocks.block_count() as u64, TEN_TIB.div_ceil(BLOCK));
    assert!(blocks.block_count() > 671_000_000);
    assert_eq!(blocks.block_size_at(blocks.block_count() - 1), 16_384 - 100);
    assert!(entry.torrent.completed_blocks.has_none());
    Ok(())
}

#[test]
fn empty_and_complete_are_constant_time() -> TestResult {
    let mut entry = ten_tib_entry()?;
    let (got, elapsed) = project(&entry)?;
    assert_eq!(
        (got.left, got.size_when_done, got.have_valid),
        (TEN_TIB, TEN_TIB, 0)
    );
    assert_eq!(got.percent, 0.0);
    assert_eq!(got.files, vec![(FILE0, 0), (FILE1, 0), (FILE2, 0)]);
    assert_eq!(got.stats, vec![0, 0, 0]);
    assert!(
        elapsed < Duration::from_millis(250),
        "empty took {elapsed:?}"
    );

    entry.torrent.completed_blocks.set_has_all();
    entry.torrent.checked_pieces.set_has_all();
    let (got, elapsed) = project(&entry)?;
    assert_eq!((got.left, got.have_valid), (0, TEN_TIB));
    assert_eq!(got.percent, 1.0);
    let full = vec![(FILE0, FILE0), (FILE1, FILE1), (FILE2, FILE2)];
    assert_eq!(got.files, full);
    assert_eq!(got.stats, vec![FILE0, FILE1, FILE2]);
    assert!(
        elapsed < Duration::from_millis(250),
        "complete took {elapsed:?}"
    );
    Ok(())
}

#[test]
fn partial_all_wanted_does_not_scan_blocks() -> TestResult {
    let mut entry = ten_tib_entry()?;
    let done_blocks = 1_000usize;
    entry
        .torrent
        .completed_blocks
        .set_span(0, done_blocks, true);
    // Final (short) block too.
    let last = entry.torrent.blocks.block_count() as usize - 1;
    entry.torrent.completed_blocks.set(last, true);
    let (got, elapsed) = project(&entry)?;
    let completed = done_blocks as u64 * BLOCK + (BLOCK - 100);
    assert_eq!(got.size_when_done, TEN_TIB);
    assert_eq!(got.left, TEN_TIB - completed);
    assert!((got.percent - completed as f64 / TEN_TIB as f64).abs() < EPS);
    // 1000 blocks inside FILE0; the short final block lands in FILE2.
    assert_eq!(got.stats, vec![done_blocks as u64 * BLOCK, 0, BLOCK - 100]);
    // Linear byte-popcount over the 84 MB bitfield (unoptimised build): far below
    // what a 671M-block scan would cost.
    assert!(elapsed < SCAN_BOUND, "partial took {elapsed:?}");
    Ok(())
}

#[test]
fn partial_with_dnd_file_is_piece_level_not_block_level() -> TestResult {
    let mut entry = ten_tib_entry()?;
    let done_blocks = 1_000usize;
    entry
        .torrent
        .completed_blocks
        .set_span(0, done_blocks, true);
    entry.resume.dnd = vec![true, false, false];
    let (got, elapsed) = project(&entry)?;
    // File 0 is unwanted: its completed bytes still count as wanted/completed.
    let completed = done_blocks as u64 * BLOCK;
    assert_eq!(got.size_when_done, TEN_TIB - FILE0 + completed);
    assert_eq!(got.left, TEN_TIB - FILE0);
    let swd = (TEN_TIB - FILE0 + completed) as f64;
    assert!((got.percent - completed as f64 / swd).abs() < EPS);
    // O(pieces) (655k), never O(blocks) (671M).
    assert!(elapsed < Duration::from_secs(10), "dnd took {elapsed:?}");
    Ok(())
}

#[test]
fn file_spans_use_popcount_arithmetic_across_boundaries() -> TestResult {
    let mut entry = ten_tib_entry()?;
    let boundary = (FILE0 / BLOCK) as usize;
    let (in_f0, in_f1) = (10usize, 20usize);
    entry
        .torrent
        .completed_blocks
        .set_span(boundary - in_f0, boundary + in_f1, true);
    let (got, elapsed) = project(&entry)?;
    let (b0, b1) = (in_f0 as u64 * BLOCK, in_f1 as u64 * BLOCK);
    assert_eq!(got.files, vec![(FILE0, b0), (FILE1, b1), (FILE2, 0)]);
    assert_eq!(got.stats, vec![b0, b1, 0]);
    assert_eq!(got.left, TEN_TIB - b0 - b1);
    assert!((got.percent - (b0 + b1) as f64 / TEN_TIB as f64).abs() < EPS);
    assert!(elapsed < SCAN_BOUND, "spans took {elapsed:?}");
    Ok(())
}
