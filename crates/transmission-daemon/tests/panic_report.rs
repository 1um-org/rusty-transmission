#![forbid(unsafe_code)]
//! Runs the real panic hook in a child copy of this test binary and checks both outputs.

use std::path::PathBuf;
use std::process::Command;

#[path = "../../tr-engine/src/seams/temp_root.rs"]
mod temp_root;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const CHILD_ENV: &str = "TR_PANIC_REPORT_CHILD_LOGFILE";
const CHILD_TEST: &str = "child_installs_hook_and_panics";

/// Does nothing unless the parent test selected it; then installs the hook and panics.
#[test]
fn child_installs_hook_and_panics() {
    let Some(logfile) = std::env::var_os(CHILD_ENV) else {
        return;
    };
    transmission_daemon::panic_report::install(Some(PathBuf::from(logfile)));
    // `black_box` hides the constant from clippy; `panic!`/`panic_any` are denied workspace-wide.
    assert!(std::hint::black_box(false), "panic-report child boom");
}

#[test]
fn panic_report_reaches_stderr_and_logfile() -> TestResult {
    let dir = temp_root::unique_temp_root("tr-panic-report");
    std::fs::create_dir_all(&dir)?;
    let logfile = dir.join("daemon.log");
    let out = Command::new(std::env::current_exe()?)
        .args([CHILD_TEST, "--exact", "--test-threads=1", "--nocapture"])
        .env(CHILD_ENV, &logfile)
        .output()?;
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let logged = std::fs::read_to_string(&logfile)?;
    std::fs::remove_file(&logfile)?;
    std::fs::remove_dir(&dir)?;
    assert!(!out.status.success(), "child should fail: {stderr}");
    for (name, text) in [("stderr", &stderr), ("logfile", &logged)] {
        let reports = text.matches("transmission-daemon panic report").count();
        assert_eq!(reports, 1, "{name}:\n{text}");
        for want in [
            "message=panic-report child boom\n",
            "location=crates/transmission-daemon/tests/panic_report.rs:",
            &format!("version={}\n", tr_engine::VERSION),
            &format!("commit={}\n", tr_engine::build_commit()),
            &format!("thread={CHILD_TEST}\n"),
            "load_base=",
            "backtrace:\n",
            "   0: ",
            "end of panic report\n",
        ] {
            assert!(text.contains(want), "{name} lacks {want:?}:\n{text}");
        }
        if cfg!(target_os = "linux") {
            assert!(text.contains("load_base=0x"), "{name}:\n{text}");
        }
    }
    Ok(())
}
