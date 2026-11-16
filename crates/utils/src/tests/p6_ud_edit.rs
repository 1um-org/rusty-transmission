// P6 U-D regression tests for transmission-edit (UB-edit-300, UB-edit-301; docs/phase6/ud.md).
// Not translated from upstream; no line format, no ledger row. They run the real binary on a temp file.
use std::process::Command;

fn run_edit(args: &[&str], torrent: &[u8], name: &str) -> (String, Vec<u8>) {
    let path = format!(
        "{}/p6_ud_{}_{}.torrent",
        env!("CARGO_TARGET_TMPDIR"),
        name,
        std::process::id()
    );
    std::fs::write(&path, torrent).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_transmission-edit"))
        .args(args)
        .arg(&path)
        .output()
        .unwrap();
    let after = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    (String::from_utf8_lossy(&out.stdout).into_owned(), after)
}

// edit.cc:159 read `announce_list` after `-d` erased it. In a dict `{announce, announce-list, nodes}` the erase
// shifts `nodes` into announce-list's slot, so the stale pointer saw `nodes` ([[host, port]]) as the tier list and
// the "use the next tracker as announce" block set announce to the DHT node host. Nothing is left, so the file
// must have neither `announce` nor `announce-list`, and `nodes` must be untouched.
#[test]
fn edit_remove_last_tracker_does_not_read_erased_announce_list() {
    let torrent = b"d8:announce5:udp:A13:announce-listll5:udp:Aee5:nodesll9:host.namei6881eeee";
    let (stdout, after) = run_edit(&["-d", "udp:A"], torrent, "d300");
    assert!(stdout.contains("Changed 1 files"), "stdout: {stdout}");
    assert!(!stdout.contains("Added"), "stdout: {stdout}");
    assert_eq!(
        String::from_utf8_lossy(&after),
        "d5:nodesll9:host.namei6881eeee"
    );
}

// edit.cc:389 `changed = addURL(...)` overwrote the `changed |= removeURL(...)` result: `-d X -a Y` where Y is
// already present (a no-op) lost the `-d` change, so the file was not saved and the count was 0.
#[test]
fn edit_remove_then_noop_add_still_saves() {
    let torrent = b"d8:announce5:udp:A13:announce-listll5:udp:Ael5:udp:Beee";
    let (stdout, after) = run_edit(&["-d", "udp:B", "-a", "udp:A"], torrent, "d301a");
    assert!(stdout.contains("Changed 1 files"), "stdout: {stdout}");
    assert_eq!(
        String::from_utf8_lossy(&after),
        "d8:announce5:udp:A13:announce-listll5:udp:Aeee"
    );
}

// edit.cc:399 `changed = setSource(...)` had the same overwrite: `-d X -s S` with S already the source.
#[test]
fn edit_remove_then_noop_source_still_saves() {
    let torrent = b"d8:announce5:udp:A13:announce-listll5:udp:Ael5:udp:Bee6:source1:Se";
    let (stdout, after) = run_edit(&["-d", "udp:B", "-s", "S"], torrent, "d301b");
    assert!(stdout.contains("Changed 1 files"), "stdout: {stdout}");
    assert!(!String::from_utf8_lossy(&after).contains("udp:B"));
}
