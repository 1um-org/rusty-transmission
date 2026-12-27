//! Bounded `/proc/self` sampling for process memory, CPU, FD, and I/O counters.

use std::io::Read;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProcSample {
    pub rss_kib: u64,
    pub rss_anon_kib: u64,
    pub rss_file_kib: u64,
    pub vm_hwm_kib: u64,
    pub vm_swap_kib: u64,
    pub vm_data_kib_now: u64,
    pub vm_size_kib_now: u64,
    pub ctxt_switches_voluntary: u64,
    pub ctxt_switches_nonvoluntary: u64,
    pub io_bytes_available: bool,
    pub io_read_bytes: u64,
    pub io_write_bytes: u64,
    pub fds_now: u64,
    pub fds_limit_soft: u64,
    pub threads_now: u64,
    pub cpu_user_ticks: u64,
    pub cpu_sys_ticks: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct StatusSample {
    rss_kib: u64,
    rss_anon_kib: u64,
    rss_file_kib: u64,
    vm_hwm_kib: u64,
    vm_swap_kib: u64,
    vm_data_kib_now: u64,
    vm_size_kib_now: u64,
    threads_now: u64,
    ctxt_switches_voluntary: u64,
    ctxt_switches_nonvoluntary: u64,
}

fn parse_first_u64_opt(rest: &str) -> Option<u64> {
    rest.split_whitespace().next()?.parse::<u64>().ok()
}

fn parse_first_u64(rest: &str) -> u64 {
    parse_first_u64_opt(rest).unwrap_or(0)
}

/// Parses memory, thread, and context-switch counters from `/proc/self/status` in one pass.
fn parse_status(text: &str) -> StatusSample {
    let mut s = StatusSample::default();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            s.rss_kib = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("RssAnon:") {
            s.rss_anon_kib = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("RssFile:") {
            s.rss_file_kib = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("VmHWM:") {
            s.vm_hwm_kib = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("VmSwap:") {
            s.vm_swap_kib = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("VmData:") {
            s.vm_data_kib_now = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("VmSize:") {
            s.vm_size_kib_now = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("Threads:") {
            s.threads_now = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("voluntary_ctxt_switches:") {
            s.ctxt_switches_voluntary = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("nonvoluntary_ctxt_switches:") {
            s.ctxt_switches_nonvoluntary = parse_first_u64(rest);
        }
    }
    s
}

/// Returns `(read_bytes, write_bytes, available)` from `/proc/self/io` text.
/// `available` is true only when both `read_bytes:` and `write_bytes:` parse as `u64`.
fn parse_io(text: &str) -> (u64, u64, bool) {
    let (mut read_bytes, mut write_bytes) = (None, None);
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("read_bytes:") {
            read_bytes = parse_first_u64_opt(rest);
        } else if let Some(rest) = line.strip_prefix("write_bytes:") {
            write_bytes = parse_first_u64_opt(rest);
        }
    }
    match (read_bytes, write_bytes) {
        (Some(r), Some(w)) => (r, w, true),
        _ => (0, 0, false),
    }
}

/// Returns (utime, stime) ticks from `/proc/self/stat` text.
fn parse_stat(text: &str) -> (u64, u64) {
    // comm may contain spaces and parens: fields resume after the LAST ')'.
    let Some(idx) = text.rfind(')') else {
        return (0, 0);
    };
    let rest = text.get(idx + 1..).unwrap_or_default();
    // rest starts at field 3 (state); utime/stime are fields 14/15 => indexes 11/12.
    let mut it = rest.split_whitespace().skip(11);
    let mut next = || it.next().and_then(|n| n.parse::<u64>().ok()).unwrap_or(0);
    let user = next();
    (user, next())
}

/// Returns the soft "Max open files" limit; `unlimited` maps to `u64::MAX`.
fn parse_limits(text: &str) -> u64 {
    text.lines()
        .find_map(|line| line.strip_prefix("Max open files"))
        .and_then(|rest| rest.split_whitespace().next())
        .map(|v| {
            if v == "unlimited" {
                u64::MAX
            } else {
                v.parse::<u64>().unwrap_or(0)
            }
        })
        .unwrap_or(0)
}

/// Upper bound on bytes read from any single `/proc/self` file.
const PROC_READ_CAP: u64 = 64 * 1024;

/// Reads at most `cap` bytes of `name` as lossy UTF-8; missing or unreadable files yield "".
fn read_capped(name: &str, cap: u64) -> String {
    let mut buf = Vec::new();
    let read = std::fs::File::open(name).and_then(|f| f.take(cap).read_to_end(&mut buf));
    read.map_or_else(
        |_| String::new(),
        |_| String::from_utf8_lossy(&buf).into_owned(),
    )
}

/// Reads `/proc/self`; on platforms without procfs every read is empty and yields zeros.
pub fn sample_proc_self() -> ProcSample {
    let read = |name: &str| read_capped(name, PROC_READ_CAP);
    let st = parse_status(&read("/proc/self/status"));
    let (io_read_bytes, io_write_bytes, io_bytes_available) = parse_io(&read("/proc/self/io"));
    let (cpu_user_ticks, cpu_sys_ticks) = parse_stat(&read("/proc/self/stat"));
    let fds_now = std::fs::read_dir("/proc/self/fd")
        // The directory handle opened by `read_dir` is itself listed; exclude it.
        .map(|dir| u64::try_from(dir.count().saturating_sub(1)).unwrap_or(u64::MAX))
        .unwrap_or(0);
    ProcSample {
        rss_kib: st.rss_kib,
        rss_anon_kib: st.rss_anon_kib,
        rss_file_kib: st.rss_file_kib,
        vm_hwm_kib: st.vm_hwm_kib,
        vm_swap_kib: st.vm_swap_kib,
        vm_data_kib_now: st.vm_data_kib_now,
        vm_size_kib_now: st.vm_size_kib_now,
        ctxt_switches_voluntary: st.ctxt_switches_voluntary,
        ctxt_switches_nonvoluntary: st.ctxt_switches_nonvoluntary,
        io_bytes_available,
        io_read_bytes,
        io_write_bytes,
        fds_now,
        fds_limit_soft: parse_limits(&read("/proc/self/limits")),
        threads_now: st.threads_now,
        cpu_user_ticks,
        cpu_sys_ticks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_parses_all_memory_thread_and_ctxt_fields() {
        let text = "Name:\ttransmission-daemon\nVmSize:\t 98765 kB\nVmData:\t 12345 kB\n\
            VmHWM:\t  4567 kB\nVmRSS:\t  1234 kB\n\
            RssAnon:\t  900 kB\nRssFile:\t  334 kB\nVmSwap:\t    12 kB\nThreads:\t7\n\
            voluntary_ctxt_switches:\t888\nnonvoluntary_ctxt_switches:\t99\n";
        assert_eq!(
            parse_status(text),
            StatusSample {
                rss_kib: 1234,
                rss_anon_kib: 900,
                rss_file_kib: 334,
                vm_hwm_kib: 4567,
                vm_swap_kib: 12,
                vm_data_kib_now: 12_345,
                vm_size_kib_now: 98_765,
                threads_now: 7,
                ctxt_switches_voluntary: 888,
                ctxt_switches_nonvoluntary: 99,
            }
        );
        assert_eq!(parse_status(""), StatusSample::default());
        assert_eq!(parse_status("VmRSS:\tgarbage\n"), StatusSample::default());
        assert_eq!(
            parse_status("VmData:\tgarbage\nVmSize:\tnope\n"),
            StatusSample::default()
        );
    }

    #[test]
    fn io_parses_read_and_write_bytes_and_tracks_availability() {
        let text = "rchar: 99999\nwchar: 88888\nsyscr: 12\nsyscw: 34\n\
            read_bytes: 4096\nwrite_bytes: 16384\ncancelled_write_bytes: 512\n";
        assert_eq!(parse_io(text), (4096, 16_384, true));
        assert_eq!(parse_io("read_bytes: 0\nwrite_bytes: 0\n"), (0, 0, true));
        assert_eq!(parse_io(""), (0, 0, false));
        assert_eq!(parse_io("read_bytes: 4096\n"), (0, 0, false));
        assert_eq!(parse_io("write_bytes: 16384\n"), (0, 0, false));
        assert_eq!(parse_io("read_bytes: bad\nwrite_bytes: 1\n"), (0, 0, false));
        assert_eq!(parse_io("read_bytes: 1\nwrite_bytes:\n"), (0, 0, false));
    }

    #[test]
    fn stat_handles_odd_comm() {
        let tail = "S 1 2 3 4 5 6 7 8 9 10 111 222 0 0";
        for comm in ["bash", "a b", "we)ird (x) y"] {
            assert_eq!(parse_stat(&format!("42 ({comm}) {tail}")), (111, 222));
        }
        assert_eq!(parse_stat("garbage"), (0, 0));
    }

    #[test]
    fn limits_numeric_and_unlimited() {
        let a = "Max open files            1024                 4096                 files\n";
        let b = "Max open files            unlimited            unlimited            files\n";
        assert_eq!(
            (parse_limits(a), parse_limits(b), parse_limits("")),
            (1024, u64::MAX, 0)
        );
    }

    #[test]
    fn read_capped_bounds_and_tolerates_missing() -> Result<(), std::io::Error> {
        let path = std::env::temp_dir().join(format!("tr-proc-cap-{}", std::process::id()));
        std::fs::write(&path, vec![b'a'; 200_000])?;
        let name = path.to_string_lossy().into_owned();
        assert_eq!(read_capped(&name, PROC_READ_CAP).len(), 64 * 1024);
        assert_eq!(read_capped(&name, 10).len(), 10);
        std::fs::remove_file(&path)?;
        assert_eq!(read_capped(&name, PROC_READ_CAP), "");
        Ok(())
    }

    #[test]
    fn sample_is_sane() {
        let s = sample_proc_self();
        if cfg!(target_os = "linux") {
            assert!(s.rss_kib > 0 && s.threads_now > 0 && s.fds_now > 0);
        } else {
            assert!(s == ProcSample::default());
        }
    }
}
