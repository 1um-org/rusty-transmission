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

// ---- RW-26 golden tests: -r / -d / -a on multi-tier announce-lists. Written on the pre-rewrite walkers, they pin
// stdout and the saved bytes so the single `for_each_tracker` walker must reproduce them exactly.
const MULTI_TIER: &[u8] =
    b"d8:announce5:udp:A13:announce-listll5:udp:A5:udp:Bel5:udp:C5:udp:Del5:udp:Eeee";

fn golden(args: &[&str], torrent: &[u8], name: &str, want_stdout: &str, want_file: &str) {
    let (stdout, after) = run_edit(args, torrent, name);
    let (first, rest) = stdout.split_once('\n').unwrap();
    assert!(first.ends_with(".torrent"), "stdout: {stdout}");
    assert_eq!(rest, want_stdout);
    assert_eq!(String::from_utf8_lossy(&after), want_file);
}

#[test]
fn rw26_golden_replace_across_tiers() {
    golden(
        &["-r", "udp:", "tcp:"],
        MULTI_TIER,
        "rw26r1",
        "\
\tReplaced in 'announce': 'udp:A' --> 'tcp:A'\n\
\tReplaced in 'announce-list' tier #1: 'udp:A' --> 'tcp:A'\n\
\tReplaced in 'announce-list' tier #1: 'udp:B' --> 'tcp:B'\n\
\tReplaced in 'announce-list' tier #2: 'udp:C' --> 'tcp:C'\n\
\tReplaced in 'announce-list' tier #2: 'udp:D' --> 'tcp:D'\n\
\tReplaced in 'announce-list' tier #3: 'udp:E' --> 'tcp:E'\n\
Changed 1 files\n",
        "d8:announce5:tcp:A13:announce-listll5:tcp:A5:tcp:Bel5:tcp:C5:tcp:Del5:tcp:Eeee",
    );
}

#[test]
fn rw26_golden_replace_one_node_and_longer_value() {
    golden(
        &["-r", ":C", "://host/C"],
        MULTI_TIER,
        "rw26r2",
        "\
\tReplaced in 'announce-list' tier #2: 'udp:C' --> 'udp://host/C'\n\
Changed 1 files\n",
        "d8:announce5:udp:A13:announce-listll5:udp:A5:udp:Bel12:udp://host/C5:udp:Del5:udp:Eeee",
    );
}

#[test]
fn rw26_golden_replace_no_match_changes_nothing() {
    golden(
        &["-r", "zzz", "y"],
        MULTI_TIER,
        "rw26r3",
        "Changed 0 files\n",
        std::str::from_utf8(MULTI_TIER).unwrap(),
    );
}

#[test]
fn rw26_golden_delete_node_from_middle_tier() {
    golden(
        &["-d", "udp:C"],
        MULTI_TIER,
        "rw26d1",
        "\
\tRemoved 'udp:C' from 'announce-list' tier #2\n\
Changed 1 files\n",
        "d8:announce5:udp:A13:announce-listll5:udp:A5:udp:Bel5:udp:Del5:udp:Eeee",
    );
}

#[test]
fn rw26_golden_delete_last_node_removes_tier() {
    golden(
        &["-d", "udp:E"],
        MULTI_TIER,
        "rw26d2",
        "\
\tRemoved 'udp:E' from 'announce-list' tier #3\n\
\tNo URLs left in tier #3... removing tier\n\
Changed 1 files\n",
        "d8:announce5:udp:A13:announce-listll5:udp:A5:udp:Bel5:udp:C5:udp:Deee",
    );
}

#[test]
fn rw26_golden_delete_announce_promotes_next_tracker() {
    golden(
        &["-d", "udp:A"],
        MULTI_TIER,
        "rw26d3",
        "\
\tRemoved 'udp:A' from 'announce'\n\
\tRemoved 'udp:A' from 'announce-list' tier #1\n\
\tAdded 'udp:B' to announce\n\
Changed 1 files\n",
        "d8:announce5:udp:B13:announce-listll5:udp:Bel5:udp:C5:udp:Del5:udp:Eeee",
    );
}

#[test]
fn rw26_golden_delete_url_in_several_tiers_renumbers_after_tier_removal() {
    let torrent = b"d13:announce-listll5:udp:Ael5:udp:Bel5:udp:Ael5:udp:Ceee";
    golden(
        &["-d", "udp:A"],
        torrent,
        "rw26d4",
        "\
\tRemoved 'udp:A' from 'announce-list' tier #1\n\
\tNo URLs left in tier #1... removing tier\n\
\tRemoved 'udp:A' from 'announce-list' tier #2\n\
\tNo URLs left in tier #2... removing tier\n\
\tAdded 'udp:B' to announce\n\
Changed 1 files\n",
        "d8:announce5:udp:B13:announce-listll5:udp:Bel5:udp:Ceee",
    );
}

#[test]
fn rw26_golden_delete_every_tracker_removes_announce_list() {
    let torrent = b"d8:announce5:udp:A13:announce-listll5:udp:Ael5:udp:Aeee";
    golden(
        &["-d", "udp:A"],
        torrent,
        "rw26d5",
        "\
\tRemoved 'udp:A' from 'announce'\n\
\tRemoved 'udp:A' from 'announce-list' tier #1\n\
\tNo URLs left in tier #1... removing tier\n\
\tRemoved 'udp:A' from 'announce-list' tier #1\n\
\tNo URLs left in tier #1... removing tier\n\
\tNo tiers left... removing announce-list\n\
Changed 1 files\n",
        "de",
    );
}

#[test]
fn rw26_golden_delete_absent_url_changes_nothing() {
    golden(
        &["-d", "udp:Z"],
        MULTI_TIER,
        "rw26d6",
        "Changed 0 files\n",
        std::str::from_utf8(MULTI_TIER).unwrap(),
    );
}

#[test]
fn rw26_golden_add_appends_new_tier() {
    golden(
        &["-a", "udp:F"],
        MULTI_TIER,
        "rw26a1",
        "\
\tAdded 'udp:F' to 'announce-list' tier #4\n\
Changed 1 files\n",
        "d8:announce5:udp:A13:announce-listll5:udp:A5:udp:Bel5:udp:C5:udp:Del5:udp:Eel5:udp:Feee",
    );
}

#[test]
fn rw26_golden_add_url_in_any_tier_is_a_noop() {
    golden(
        &["-a", "udp:D"],
        MULTI_TIER,
        "rw26a2",
        "Changed 0 files\n",
        std::str::from_utf8(MULTI_TIER).unwrap(),
    );
}

#[test]
fn rw26_golden_combined_delete_replace_add() {
    golden(
        &["-d", "udp:B", "-r", "udp:", "tcp:", "-a", "udp:G"],
        MULTI_TIER,
        "rw26c1",
        "\
\tRemoved 'udp:B' from 'announce-list' tier #1\n\
\tAdded 'udp:G' to 'announce-list' tier #4\n\
\tReplaced in 'announce': 'udp:A' --> 'tcp:A'\n\
\tReplaced in 'announce-list' tier #1: 'udp:A' --> 'tcp:A'\n\
\tReplaced in 'announce-list' tier #2: 'udp:C' --> 'tcp:C'\n\
\tReplaced in 'announce-list' tier #2: 'udp:D' --> 'tcp:D'\n\
\tReplaced in 'announce-list' tier #3: 'udp:E' --> 'tcp:E'\n\
\tReplaced in 'announce-list' tier #4: 'udp:G' --> 'tcp:G'\n\
Changed 1 files\n",
        "d8:announce5:tcp:A13:announce-listll5:tcp:Ael5:tcp:C5:tcp:Del5:tcp:Eel5:tcp:Geee",
    );
}
