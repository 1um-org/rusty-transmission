//! Panic hook: one crash report with a raw backtrace and load base, to stderr and the logfile.

use std::backtrace::Backtrace;
use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::io::{self, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Everything one panic report prints, gathered by the hook.
#[derive(Debug)]
pub struct ReportParts<'a> {
    pub unix_ms: u128,
    pub thread: &'a str,
    pub message: &'a str,
    pub location: &'a str,
    pub version: &'a str,
    pub commit: &'a str,
    pub load_base: Option<u64>,
    pub backtrace: &'a str,
}

/// Installs the hook. It replaces the default hook (the panic is printed once) and writes
/// directly, never through `log`, so it works before logging starts and cannot deadlock.
pub fn install(logfile: Option<PathBuf>) {
    std::panic::set_hook(Box::new(move |info| write_report(info, logfile.as_deref())));
}

fn write_report(info: &PanicHookInfo<'_>, logfile: Option<&Path>) {
    // Read the maps before capturing, so the capture's own mmap of the exe cannot win.
    let base = current_load_base();
    let backtrace = format!("{:#}", Backtrace::force_capture());
    // `PanicHookInfo::payload_as_str` is 1.91+, above this workspace's MSRV (1.89).
    let payload = info.payload();
    let message = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("<non-string panic payload>");
    let location = info
        .location()
        .map_or_else(|| "<unknown>".to_owned(), ToString::to_string);
    let current = std::thread::current();
    let report = format_report(&ReportParts {
        unix_ms: UNIX_EPOCH.elapsed().map_or(0, |d| d.as_millis()),
        thread: current.name().unwrap_or("<unnamed>"),
        message,
        location: &location,
        version: tr_engine::VERSION,
        commit: tr_engine::build_commit(),
        load_base: base,
        backtrace: &backtrace,
    });
    // Every I/O error is ignored on purpose: the hook must never panic again.
    let _ = io::stderr().write_all(report.as_bytes());
    if let Some(path) = logfile
        && let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(path)
    {
        let _ = file.write_all(report.as_bytes());
        let _ = file.flush();
    }
}

/// Formats one multi-line report; the message and backtrace keep their newlines.
pub fn format_report(parts: &ReportParts<'_>) -> String {
    let mut out = String::from("transmission-daemon panic report\n");
    let base = parts
        .load_base
        .map_or_else(|| "unknown".to_owned(), |b| format!("{b:#x}"));
    let _ = write!(
        out,
        "time_unix_ms={}\nthread={}\nmessage={}\nlocation={}\nversion={}\ncommit={}\n\
         load_base={base}\nbacktrace:\n{}\nend of panic report\n",
        parts.unix_ms,
        parts.thread,
        parts.message,
        parts.location,
        parts.version,
        parts.commit,
        parts.backtrace.trim_end_matches('\n'),
    );
    out
}

#[cfg(target_os = "linux")]
fn current_load_base() -> Option<u64> {
    use std::io::Read as _;
    const MAX_MAPS_BYTES: u64 = 256 * 1024;
    let exe = std::fs::read_link("/proc/self/exe").ok()?;
    let mut maps = Vec::new();
    std::fs::File::open("/proc/self/maps")
        .ok()?
        .take(MAX_MAPS_BYTES)
        .read_to_end(&mut maps)
        .ok()?;
    // Lossy: a non-UTF-8 path or a cut at the cap must not hide the exe's own lines.
    load_base(&String::from_utf8_lossy(&maps), &exe)
}

#[cfg(not(target_os = "linux"))]
fn current_load_base() -> Option<u64> {
    None
}

/// Lowest start address of a `/proc/self/maps` line that maps `exe` from file offset 0.
/// Malformed lines are skipped; the path keeps its spaces.
pub fn load_base(maps: &str, exe: &Path) -> Option<u64> {
    maps.lines()
        .filter_map(parse_maps_line)
        .filter(|&(_, offset, path)| offset == 0 && Path::new(path) == exe)
        .map(|(start, _, _)| start)
        .min()
}

/// Splits `start-end perms offset dev inode path` into (start, offset, path).
fn parse_maps_line(line: &str) -> Option<(u64, u64, &str)> {
    let (range, rest) = line.split_once(' ')?;
    let (_perms, rest) = rest.trim_start().split_once(' ')?;
    let (offset, rest) = rest.trim_start().split_once(' ')?;
    let (_dev, rest) = rest.trim_start().split_once(' ')?;
    let (_inode, path) = rest.trim_start().split_once(' ')?;
    let (start, _end) = range.split_once('-')?;
    let start = u64::from_str_radix(start, 16).ok()?;
    let offset = u64::from_str_radix(offset, 16).ok()?;
    Some((start, offset, path.trim_start()))
}
