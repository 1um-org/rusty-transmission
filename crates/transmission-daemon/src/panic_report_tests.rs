use std::path::Path;

use crate::panic_report::{ReportParts, format_report, load_base};

#[test]
fn panic_report_creates_private_logfile() -> Result<(), Box<dyn std::error::Error>> {
    use nix::sys::stat::{Mode, umask};
    use std::fs;
    use std::os::unix::fs::PermissionsExt as _;
    use std::process::Command;

    const PREFIX: &str = "tr-panic-test-private-log";
    let cwd = std::env::current_dir()?;
    if cwd
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(PREFIX))
    {
        umask(Mode::empty());
        crate::panic_report::install(Some(cwd.join("daemon.log")));
        assert!(std::hint::black_box(false), "panic-report mode test");
        return Ok(());
    }

    let dir = crate::temp_root::unique_temp_root(PREFIX);
    fs::create_dir(&dir)?;
    let output = Command::new(std::env::current_exe()?)
        .args([
            "panic_report_tests::panic_report_creates_private_logfile",
            "--exact",
        ])
        .current_dir(&dir)
        .output()?;
    let metadata = fs::metadata(dir.join("daemon.log"));
    fs::remove_dir_all(dir)?;
    assert!(!output.status.success());
    assert_eq!(metadata?.permissions().mode() & 0o777, 0o600);
    Ok(())
}

const EXE: &str = "/usr/local/bin/transmission-daemon";

fn parts(load_base: Option<u64>) -> ReportParts<'static> {
    ReportParts {
        unix_ms: 1_765_324_800_123,
        thread: "tr-main",
        message: "index out of range\nsecond line",
        location: "crates/tr-engine/src/x.rs:10:5",
        version: "4.1.0",
        commit: "abcdef012345",
        load_base,
        backtrace: "   0: 0x55d0c0a01234 - <unknown>\n   1: 0x55d0c0a05678 - <unknown>",
    }
}

#[test]
fn report_has_every_field_and_keeps_newlines() {
    let report = format_report(&parts(Some(0x55d0_c09f_e000)));
    for want in [
        "transmission-daemon panic report\n",
        "time_unix_ms=1765324800123\n",
        "thread=tr-main\n",
        "message=index out of range\nsecond line\n",
        "location=crates/tr-engine/src/x.rs:10:5\n",
        "version=4.1.0\n",
        "commit=abcdef012345\n",
        "load_base=0x55d0c09fe000\n",
        "backtrace:\n   0: 0x55d0c0a01234 - <unknown>\n   1: 0x55d0c0a05678 - <unknown>\n",
        "end of panic report\n",
    ] {
        assert!(report.contains(want), "missing {want:?} in {report}");
    }
    assert!(report.ends_with("end of panic report\n"));
}

#[test]
fn report_without_load_base_says_unknown() {
    let report = format_report(&parts(None));
    assert!(report.contains("load_base=unknown\n"), "{report}");
}

#[test]
fn load_base_classic_layout_rx_at_offset_zero() {
    let maps = "\
55d0c09fe000-55d0c0e00000 r-xp 00000000 08:01 1234 /usr/local/bin/transmission-daemon
55d0c1000000-55d0c1010000 rw-p 00402000 08:01 1234 /usr/local/bin/transmission-daemon
7f0000000000-7f0000020000 r-xp 00000000 08:01 99 /usr/lib/x86_64-linux-gnu/libc.so.6
";
    assert_eq!(load_base(maps, Path::new(EXE)), Some(0x55d0_c09f_e000));
}

#[test]
fn load_base_separate_code_picks_offset_zero_r_mapping() {
    let maps = "\
7f0000000000-7f0000020000 r--p 00000000 08:01 99 /usr/lib/x86_64-linux-gnu/libc.so.6
55d0c09fe000-55d0c0a40000 r--p 00000000 08:01 1234 /usr/local/bin/transmission-daemon
55d0c0a40000-55d0c0e00000 r-xp 00042000 08:01 1234 /usr/local/bin/transmission-daemon
";
    assert_eq!(load_base(maps, Path::new(EXE)), Some(0x55d0_c09f_e000));
}

#[test]
fn load_base_lowest_offset_zero_mapping_wins_over_backtrace_mmap() {
    let maps = "\
55d0c09fe000-55d0c0a40000 r--p 00000000 08:01 1234 /usr/local/bin/transmission-daemon
55d0c0a40000-55d0c0e00000 r-xp 00042000 08:01 1234 /usr/local/bin/transmission-daemon
7f1234500000-7f1234900000 r--p 00000000 08:01 1234 /usr/local/bin/transmission-daemon
";
    assert_eq!(load_base(maps, Path::new(EXE)), Some(0x55d0_c09f_e000));
}

#[test]
fn load_base_keeps_spaces_in_path_and_skips_malformed_lines() {
    let exe = Path::new("/opt/my apps/transmission-daemon");
    let maps = "\
garbage
zz-55d0c0e00000 r-xp 00000000 08:01 1234 /opt/my apps/transmission-daemon
55d0c09fe000 r-xp 00000000 08:01 1234 /opt/my apps/transmission-daemon
55d0c09fe000-55d0c0e00000 r-xp 0000zz00 08:01 1234 /opt/my apps/transmission-daemon
55d0c0000000-55d0c0100000 r-xp 00000000 08:01 1234 /opt/my
55d0c09fe000-55d0c0e00000 r-xp 00000000 08:01 1234   /opt/my apps/transmission-daemon
";
    assert_eq!(load_base(maps, exe), Some(0x55d0_c09f_e000));
}

#[test]
fn load_base_none_when_exe_not_mapped_at_offset_zero() {
    let maps = "\
55d0c0a40000-55d0c0e00000 r-xp 00042000 08:01 1234 /usr/local/bin/transmission-daemon
7f0000000000-7f0000020000 r-xp 00000000 08:01 99 /usr/lib/x86_64-linux-gnu/libc.so.6
";
    assert_eq!(load_base(maps, Path::new(EXE)), None);
    assert_eq!(load_base("", Path::new(EXE)), None);
}
