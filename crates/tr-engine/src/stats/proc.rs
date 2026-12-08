use std::io::Read;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct ProcSample {
    pub rss_kib: u64,
    pub fds_now: u64,
    pub fds_limit_soft: u64,
    pub threads_now: u64,
    pub cpu_user_ticks: u64,
    pub cpu_sys_ticks: u64,
}

/// Returns (rss_kib, threads) from `/proc/self/status` text.
pub(crate) fn parse_status(text: &str) -> (u64, u64) {
    let field = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key))
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|n| n.parse::<u64>().ok())
            .unwrap_or(0)
    };
    (field("VmRSS:"), field("Threads:"))
}

/// Returns (utime, stime) ticks from `/proc/self/stat` text.
pub(crate) fn parse_stat(text: &str) -> (u64, u64) {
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
pub(crate) fn parse_limits(text: &str) -> u64 {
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
pub(crate) fn read_capped(name: &str, cap: u64) -> String {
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
    let (rss_kib, threads_now) = parse_status(&read("/proc/self/status"));
    let (cpu_user_ticks, cpu_sys_ticks) = parse_stat(&read("/proc/self/stat"));
    let fds_now = std::fs::read_dir("/proc/self/fd")
        // The directory handle opened by `read_dir` is itself listed; exclude it.
        .map(|dir| u64::try_from(dir.count().saturating_sub(1)).unwrap_or(u64::MAX))
        .unwrap_or(0);
    ProcSample {
        rss_kib,
        fds_now,
        fds_limit_soft: parse_limits(&read("/proc/self/limits")),
        threads_now,
        cpu_user_ticks,
        cpu_sys_ticks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_parses_rss_and_threads() {
        let text = "Name:\tx\nVmRSS:\t  1234 kB\nThreads:\t7\n";
        assert_eq!(parse_status(text), (1234, 7));
        assert_eq!(parse_status(""), (0, 0));
    }

    #[test]
    fn stat_handles_odd_comm() {
        let tail = "S 1 2 3 4 5 6 7 8 9 10 111 222 0 0";
        for comm in ["bash", "a b", "we)ird (x) y"] {
            let text = format!("42 ({comm}) {tail}");
            assert_eq!(parse_stat(&text), (111, 222), "comm={comm}");
        }
        assert_eq!(parse_stat("garbage"), (0, 0));
    }

    #[test]
    fn limits_numeric_and_unlimited() {
        let a = "Max open files            1024                 4096                 files\n";
        let b = "Max open files            unlimited            unlimited            files\n";
        assert_eq!(parse_limits(a), 1024);
        assert_eq!(parse_limits(b), u64::MAX);
        assert_eq!(parse_limits(""), 0);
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
