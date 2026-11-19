//! Runs the `line-check` binary on the samples in `samples/`, against the
//! real `upstream/` checkout.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn upstream_dir() -> PathBuf {
    fs::canonicalize(crate_dir().join("../../upstream")).expect("upstream/ checkout is present")
}

fn line_check(cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_line-check"))
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("run line-check")
}

fn check_samples(files: &[&str]) -> Output {
    let upstream = upstream_dir();
    let mut args = vec!["--upstream", upstream.to_str().expect("utf-8 path")];
    args.extend_from_slice(files);
    line_check(&crate_dir().join("samples"), &args)
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn good_sample_passes() {
    let output = check_samples(&["good.rs"]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    assert_eq!(stdout(&output), "OK good.rs (2 sections, 90 lines)\n");
    assert!(stderr(&output).is_empty());
}

#[test]
fn altered_line_is_a_mismatch() {
    let output = check_samples(&["altered.rs"]);
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(err.contains("error: altered.rs:"), "{err}");
    assert!(err.contains("section libtransmission/error.h"), "{err}");
    assert!(
        err.contains("upstream line 27 differs: expected \"        return code_;\", found \"        return cade_;\""),
        "{err}"
    );
    assert!(err.contains("(1 differing line)"), "{err}");
}

#[test]
fn deleted_line_is_a_mismatch_at_its_position() {
    let output = check_samples(&["missing.rs"]);
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(err.contains("section libtransmission/error.h"), "{err}");
    assert!(
        err.contains(
            "upstream line 17 differs: expected \"    tr_error() = default;\", found \"\""
        ),
        "{err}"
    );
}

#[test]
fn swapped_lines_are_a_mismatch() {
    let output = check_samples(&["reordered.rs"]);
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(
        err.contains(
            "upstream line 8 differs: expected \"#include <string>\", found \"#include <string_view>\""
        ),
        "{err}"
    );
}

#[test]
fn invented_line_is_an_extra_line() {
    let output = check_samples(&["extra.rs"]);
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(
        err.contains("extra line \"// invented extra line\": upstream has only 76 lines"),
        "{err}"
    );
    assert!(err.contains("(1 differing line)"), "{err}");
}

#[test]
fn file_without_sections_fails() {
    let output = check_samples(&["no_section.rs"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("no_section.rs: no `//@ upstream:` sections found"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn all_files_are_checked_and_any_failure_fails_the_run() {
    let output = check_samples(&["good.rs", "altered.rs", "no_section.rs"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "OK good.rs (2 sections, 90 lines)\n");
    let err = stderr(&output);
    assert!(err.contains("altered.rs:"), "{err}");
    assert!(err.contains("no_section.rs:"), "{err}");
}

#[test]
fn missing_upstream_directory_fails() {
    let output = line_check(
        &crate_dir().join("samples"),
        &["--upstream", "/nonexistent-upstream-dir", "good.rs"],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("section libtransmission/error.h: upstream file not found"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn usage_error_exits_with_two() {
    let output = line_check(&crate_dir(), &[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("usage:"));
}

#[test]
fn scaffold_output_passes_the_checker() {
    let upstream = upstream_dir();
    let upstream_arg = upstream.to_str().expect("utf-8 path");
    let scaffold = line_check(
        &crate_dir(),
        &[
            "scaffold",
            "--upstream",
            upstream_arg,
            "libtransmission/error.h",
            "libtransmission/error.cc",
        ],
    );
    assert_eq!(scaffold.status.code(), Some(0), "{}", stderr(&scaffold));

    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::write(dir.join("scaffold.rs"), &scaffold.stdout).expect("write scaffold");
    let output = line_check(&dir, &["--upstream", upstream_arg, "scaffold.rs"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "OK scaffold.rs (2 sections, 90 lines)\n");
}
