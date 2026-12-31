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
    pub smaps_pss_kib_now: u64,
    pub smaps_pss_anon_kib_now: u64,
    pub smaps_private_dirty_kib_now: u64,
    pub smaps_shared_clean_kib_now: u64,
    /// Process-wide cumulative voluntary/nonvoluntary context switches across all threads,
    /// including exited worker threads (`getrusage(RUSAGE_SELF)` `ru_nvcsw`/`ru_nivcsw`;
    /// falls back to `/proc/self/status` if `getrusage` fails). Strictly monotonic.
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
    /// OS error of the last `/proc/self/io` read; 0 when it was readable.
    pub io_read_errno: u64,
    /// Ticks per second of the `cpu_*_ticks` counters (never 0; falls back to 100 if unknown).
    pub clk_tck: u64,
    /// Point-in-time context switches summed over currently live threads in `/proc/self/task`;
    /// can decrease when worker threads exit (unlike `ctxt_switches_*` which are cumulative).
    pub task_ctxt_switches_voluntary: u64,
    pub task_ctxt_switches_nonvoluntary: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SmapsRollupSample {
    pss_kib: u64,
    pss_anon_kib: u64,
    private_dirty_kib: u64,
    shared_clean_kib: u64,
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

/// `AT_CLKTCK` from the auxiliary vector: native-endian `(key, value)` word pairs.
fn parse_auxv_clk_tck(auxv: &[u8]) -> u64 {
    const AT_CLKTCK: usize = 17;
    let (words, _) = auxv.as_chunks::<{ size_of::<usize>() }>();
    let (pairs, _) = words.as_chunks::<2>();
    pairs
        .iter()
        .find_map(|pair| match pair {
            [key, value] if usize::from_ne_bytes(*key) == AT_CLKTCK => {
                Some(usize::from_ne_bytes(*value) as u64)
            }
            _ => None,
        })
        .unwrap_or(0)
}

/// Clock ticks per second via `sysconf(_SC_CLK_TCK)`, `/proc/self/auxv`, or `100`.
fn clk_tck() -> u64 {
    let ticks = nix::unistd::sysconf(nix::unistd::SysconfVar::CLK_TCK)
        .ok()
        .flatten()
        .and_then(|v| u64::try_from(v).ok())
        .filter(|&v| v > 0);
    if let Some(t) = ticks {
        return t;
    }
    let auxv = std::fs::read("/proc/self/auxv").map_or(0, |a| parse_auxv_clk_tck(&a));
    if auxv > 0 { auxv } else { 100 }
}

/// Parses proportional/private/shared memory totals (KiB) from `/proc/self/smaps_rollup`.
fn parse_smaps_rollup(text: &str) -> SmapsRollupSample {
    let mut s = SmapsRollupSample::default();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Pss:") {
            s.pss_kib = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("Pss_Anon:") {
            s.pss_anon_kib = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("Private_Dirty:") {
            s.private_dirty_kib = parse_first_u64(rest);
        } else if let Some(rest) = line.strip_prefix("Shared_Clean:") {
            s.shared_clean_kib = parse_first_u64(rest);
        }
    }
    s
}

/// Process-wide cumulative `(voluntary, nonvoluntary)` context switches via `getrusage(RUSAGE_SELF)`.
fn rusage_switches() -> Option<(u64, u64)> {
    let u = nix::sys::resource::getrusage(nix::sys::resource::UsageWho::RUSAGE_SELF).ok()?;
    let vol = u64::try_from(u.voluntary_context_switches()).unwrap_or(0);
    let nonvol = u64::try_from(u.involuntary_context_switches()).unwrap_or(0);
    Some((vol, nonvol))
}

/// Sums `(voluntary, nonvoluntary)` switches over `<tasks>/<tid>/status`.
fn task_switches(tasks: &std::path::Path) -> (u64, u64) {
    let Ok(entries) = std::fs::read_dir(tasks) else {
        return (0, 0);
    };
    entries.flatten().fold((0, 0), |(voluntary, forced), task| {
        let text = read_capped(task.path().join("status"), PROC_READ_CAP);
        let s = parse_status(&text.unwrap_or_default());
        (
            voluntary.saturating_add(s.ctxt_switches_voluntary),
            forced.saturating_add(s.ctxt_switches_nonvoluntary),
        )
    })
}

/// Upper bound on bytes read from any single `/proc/self` file.
const PROC_READ_CAP: u64 = 64 * 1024;

/// Reads at most `cap` bytes of `name` as lossy UTF-8.
fn read_capped(name: impl AsRef<std::path::Path>, cap: u64) -> std::io::Result<String> {
    let mut buf = Vec::new();
    std::fs::File::open(name)?.take(cap).read_to_end(&mut buf)?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Reads `/proc/self`; on platforms without procfs every read is empty and yields zeros.
pub fn sample_proc_self() -> ProcSample {
    // Missing or unreadable files read as empty.
    let read = |name: &str| read_capped(name, PROC_READ_CAP).unwrap_or_default();
    let st = parse_status(&read("/proc/self/status"));
    let smaps = parse_smaps_rollup(&read("/proc/self/smaps_rollup"));
    let (ctxt_switches_voluntary, ctxt_switches_nonvoluntary) =
        rusage_switches().unwrap_or((st.ctxt_switches_voluntary, st.ctxt_switches_nonvoluntary));
    let io = read_capped("/proc/self/io", PROC_READ_CAP);
    let io_read_errno = io.as_ref().err().and_then(std::io::Error::raw_os_error);
    let (io_read_bytes, io_write_bytes, io_bytes_available) = parse_io(&io.unwrap_or_default());
    let (task_voluntary, task_nonvoluntary) = task_switches("/proc/self/task".as_ref());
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
        smaps_pss_kib_now: smaps.pss_kib,
        smaps_pss_anon_kib_now: smaps.pss_anon_kib,
        smaps_private_dirty_kib_now: smaps.private_dirty_kib,
        smaps_shared_clean_kib_now: smaps.shared_clean_kib,
        ctxt_switches_voluntary,
        ctxt_switches_nonvoluntary,
        io_bytes_available,
        io_read_bytes,
        io_write_bytes,
        fds_now,
        fds_limit_soft: parse_limits(&read("/proc/self/limits")),
        threads_now: st.threads_now,
        cpu_user_ticks,
        cpu_sys_ticks,
        io_read_errno: io_read_errno.map_or(0, |e| u64::from(e.unsigned_abs())),
        clk_tck: clk_tck(),
        task_ctxt_switches_voluntary: task_voluntary,
        task_ctxt_switches_nonvoluntary: task_nonvoluntary,
    }
}

#[cfg(test)]
#[path = "proc_tests.rs"]
mod tests;
