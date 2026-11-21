// P6 U18 characterization tests for transmission-edit and transmission-create (refactor of option handling and
// variant walking, docs/phase6/u18.md). Not translated from upstream; no line format, no ledger row. They run the
// real binaries and pass both before and after the refactor.
use std::process::Command;

#[path = "common.rs"]
mod common;

fn tmp(name: &str) -> String {
    format!(
        "{}/p6_u18_{}_{}",
        env!("CARGO_TARGET_TMPDIR"),
        name,
        std::process::id()
    )
}

fn run_edit(args: &[&str], torrent: &[u8], name: &str) -> (String, Vec<u8>) {
    common::run_edit("p6_u18", args, torrent, name)
}

#[test]
fn edit_add_tracker_to_announce_only_torrent_moves_announce_into_list() {
    let (stdout, after) = run_edit(&["-a", "udp:B"], b"d8:announce5:udp:Ae", "add1");
    assert!(stdout.contains("Changed 1 files"), "stdout: {stdout}");
    assert!(
        stdout.contains("Added 'udp:B' to 'announce-list' tier #2"),
        "stdout: {stdout}"
    );
    assert_eq!(
        String::from_utf8_lossy(&after),
        "d8:announce5:udp:A13:announce-listll5:udp:Ael5:udp:Beee"
    );
}

#[test]
fn edit_add_tracker_to_empty_torrent_sets_announce() {
    let (stdout, after) = run_edit(&["-a", "udp:A"], b"de", "add2");
    assert!(
        stdout.contains("Added 'udp:A' in 'announce'"),
        "stdout: {stdout}"
    );
    assert_eq!(String::from_utf8_lossy(&after), "d8:announce5:udp:Ae");
}

#[test]
fn edit_add_present_tracker_changes_nothing() {
    let (stdout, _) = run_edit(
        &["-a", "udp:B"],
        b"d8:announce5:udp:A13:announce-listll5:udp:Ael5:udp:Beee",
        "add3",
    );
    assert!(stdout.contains("Changed 0 files"), "stdout: {stdout}");
}

#[test]
fn edit_replace_substring_in_announce_and_list() {
    let (stdout, after) = run_edit(
        &["-r", "udp", "http"],
        b"d8:announce5:udp:A13:announce-listll5:udp:Ael5:udp:Beee",
        "rep1",
    );
    assert!(
        stdout.contains("Replaced in 'announce': 'udp:A' --> 'http:A'"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("Replaced in 'announce-list' tier #2: 'udp:B' --> 'http:B'"),
        "stdout: {stdout}"
    );
    assert_eq!(
        String::from_utf8_lossy(&after),
        "d8:announce6:http:A13:announce-listll6:http:Ael6:http:Beee"
    );
}

#[test]
fn edit_delete_tracker_removes_empty_tier_and_keeps_others() {
    let (stdout, after) = run_edit(
        &["-d", "udp:A"],
        b"d8:announce5:udp:A13:announce-listll5:udp:Ael5:udp:Beee",
        "del1",
    );
    assert!(
        stdout.contains("No URLs left in tier #1... removing tier"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("Added 'udp:B' to announce"),
        "stdout: {stdout}"
    );
    assert_eq!(
        String::from_utf8_lossy(&after),
        "d8:announce5:udp:B13:announce-listll5:udp:Beee"
    );
}

#[test]
fn edit_set_source_adds_then_updates() {
    let (stdout, after) = run_edit(&["-s", "X"], b"de", "src1");
    assert!(stdout.contains("Added 'X' as source"), "stdout: {stdout}");
    assert_eq!(String::from_utf8_lossy(&after), "d6:source1:Xe");
    let (stdout, after) = run_edit(&["-s", "Y"], b"d6:source1:Xe", "src2");
    assert!(
        stdout.contains("Updated source: 'X' -> 'Y'"),
        "stdout: {stdout}"
    );
    assert_eq!(String::from_utf8_lossy(&after), "d6:source1:Ye");
}

#[test]
fn edit_without_options_or_files_fails() {
    let out = Command::new(env!("CARGO_BIN_EXE_transmission-edit"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("ERROR: No torrent files specified."));
    let out = Command::new(env!("CARGO_BIN_EXE_transmission-edit"))
        .arg("nofile.torrent")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("ERROR: Must specify -a, -d, -r or -s"));
}

fn run_create(args: &[&str], name: &str) -> (bool, Vec<u8>) {
    let input = tmp(&format!("{name}.bin"));
    let output = tmp(&format!("{name}.torrent"));
    std::fs::write(&input, vec![7u8; 100_000]).unwrap();
    let st = Command::new(env!("CARGO_BIN_EXE_transmission-create"))
        .args(args)
        .arg("-o")
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap()
        .status;
    let bytes = std::fs::read(&output).unwrap_or_default();
    let _ = std::fs::remove_file(&input);
    let _ = std::fs::remove_file(&output);
    (st.success(), bytes)
}

fn contains(hay: &[u8], needle: &str) -> bool {
    hay.windows(needle.len()).any(|w| w == needle.as_bytes())
}

#[test]
fn create_piece_size_in_kib_and_mib() {
    let (ok, t) = run_create(&["-s", "32"], "ps1");
    assert!(ok);
    assert!(contains(&t, "12:piece lengthi32768e"));
    let (ok, t) = run_create(&["-s", "1M"], "ps2");
    assert!(ok);
    assert!(contains(&t, "12:piece lengthi1048576e"));
}

#[test]
fn create_records_comment_source_private_tracker_and_webseed() {
    let (ok, t) = run_create(
        &[
            "-c",
            "hello",
            "-r",
            "SRC",
            "-p",
            "-t",
            "udp://t.example:1/a",
            "-w",
            "http://w.example/f",
        ],
        "meta",
    );
    assert!(ok);
    assert!(contains(&t, "7:comment5:hello"));
    assert!(contains(&t, "6:source3:SRC"));
    assert!(contains(&t, "7:privatei1e"));
    assert!(contains(&t, "udp://t.example:1/a"));
    assert!(contains(&t, "http://w.example/f"));
}

#[test]
fn create_without_input_file_fails() {
    let out = Command::new(env!("CARGO_BIN_EXE_transmission-create"))
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr)
        .contains("ERROR: No input file or directory specified."));
}

#[test]
fn edit_add_tracker_to_torrent_with_only_announce_list_adds_it() {
    let (stdout, after) = run_edit(&["-a", "udp:A"], b"d13:announce-listll5:udp:Beee", "add4");
    assert!(stdout.contains("Changed 1 files"), "stdout: {stdout}");
    assert!(contains(&after, "5:udp:A"), "after: {after:?}");
    assert!(contains(&after, "5:udp:B"), "after: {after:?}");
}

#[test]
fn edit_replace_with_one_argument_fails() {
    let path = format!("{}.torrent", tmp("rep2"));
    std::fs::write(&path, b"de").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_transmission-edit"))
        .args(["-r", "udp"])
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);
    // RS-15: `-r udp <file>` takes the file as its second argument, so no file is left: exit code 1, the error on
    // stderr and the usage text on stdout (a crash would not pass).
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("ERROR: No torrent files specified."));
    assert!(String::from_utf8_lossy(&out.stdout)
        .contains("Usage: transmission-edit [options] torrent-file(s)"));
}

#[test]
fn create_piece_size_without_digits_is_auto() {
    let (ok, t) = run_create(&["-s", "M"], "ps3");
    assert!(ok);
    assert!(contains(&t, "12:piece length"));
    assert!(!contains(&t, "12:piece lengthi0e"));
}
