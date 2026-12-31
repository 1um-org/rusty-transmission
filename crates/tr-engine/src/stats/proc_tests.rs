//! Unit tests for the `/proc/self` parsers.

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
fn smaps_rollup_parses_all_fields() {
    let text = "55f1a2000000-7ffc12345000 ---p 00000000 00:00 0 [rollup]\n\
        Rss:              320000 kB\n\
        Pss:              315000 kB\n\
        Pss_Anon:         290000 kB\n\
        Shared_Clean:       5000 kB\n\
        Private_Dirty:    295000 kB\n";
    assert_eq!(
        parse_smaps_rollup(text),
        SmapsRollupSample {
            pss_kib: 315_000,
            pss_anon_kib: 290_000,
            private_dirty_kib: 295_000,
            shared_clean_kib: 5_000,
        }
    );
    assert_eq!(parse_smaps_rollup(""), SmapsRollupSample::default());
    assert_eq!(
        parse_smaps_rollup("Pss:\tbad\nPss_Anon:\tnope\n"),
        SmapsRollupSample::default()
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
fn unreadable_files_keep_their_errno() {
    let error = read_capped("/nonexistent/io", 16).err();
    assert_eq!(error.and_then(|e| e.raw_os_error()), Some(2));
}

#[test]
fn clk_tck_comes_from_the_auxiliary_vector() {
    let auxv: Vec<u8> = [6_usize, 4096, 17, 100, 0, 0]
        .iter()
        .flat_map(|w| w.to_ne_bytes())
        .collect();
    assert_eq!(parse_auxv_clk_tck(&auxv), 100);
    assert_eq!(parse_auxv_clk_tck(&[]), 0);
}

#[test]
fn task_switches_sum_every_thread() -> std::io::Result<()> {
    let dir = std::env::temp_dir().join(format!("tr-tasks-{}", std::process::id()));
    for (tid, n) in [("1", 3), ("2", 4)] {
        std::fs::create_dir_all(dir.join(tid))?;
        let status = format!("voluntary_ctxt_switches:\t{n}\nnonvoluntary_ctxt_switches:\t1\n");
        std::fs::write(dir.join(tid).join("status"), status)?;
    }
    let sum = task_switches(&dir);
    std::fs::remove_dir_all(&dir)?;
    assert_eq!(sum, (7, 2));
    Ok(())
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
    assert_eq!(
        read_capped(&name, PROC_READ_CAP).unwrap_or_default().len(),
        64 * 1024
    );
    assert_eq!(read_capped(&name, 10).unwrap_or_default().len(), 10);
    std::fs::remove_file(&path)?;
    assert_eq!(read_capped(&name, PROC_READ_CAP).unwrap_or_default(), "");
    Ok(())
}

#[test]
fn sample_is_sane() {
    let s = sample_proc_self();
    assert!(s.clk_tck > 0, "clk_tck must never be 0");
    if cfg!(target_os = "linux") {
        assert!(s.rss_kib > 0 && s.threads_now > 0 && s.fds_now > 0);
    } else {
        let (vol, nonvol) = rusage_switches().unwrap_or((0, 0));
        assert!(s.ctxt_switches_voluntary <= vol);
        assert!(s.ctxt_switches_nonvoluntary <= nonvol);
        let no_procfs = ProcSample {
            io_read_errno: 2, // ENOENT
            clk_tck: clk_tck(),
            ctxt_switches_voluntary: s.ctxt_switches_voluntary,
            ctxt_switches_nonvoluntary: s.ctxt_switches_nonvoluntary,
            ..ProcSample::default()
        };
        assert_eq!(s, no_procfs);
    }
}

#[test]
fn clk_tck_matches_sysconf_or_positive_fallback() {
    let ticks = clk_tck();
    assert!(ticks > 0);
    if let Ok(Some(sys)) = nix::unistd::sysconf(nix::unistd::SysconfVar::CLK_TCK)
        && sys > 0
    {
        assert_eq!(ticks, sys as u64);
    }
}
