// RW-29 (B89, COORD 91) regression tests for the test fixture helpers in tests/test_fixtures.rs.
// Not translated from upstream; no line format, no ledger row. They pin the behaviour the fixtures had before
// RW-29 (S0) and test the safe helpers RW-29 introduced (wait_until, depthFirstWalk on byte paths, the
// file writers on slices, the lazy settings, the verify notifier).
use super::test_fixtures::*;
use crate::log::*;
use crate::quark::*;
use crate::shim::time::*;
use crate::variant::*;
use crate::*;
use std::os::unix::ffi::OsStrExt;

fn os_path(p: &[u8]) -> &std::path::Path {
    std::path::Path::new(std::ffi::OsStr::from_bytes(p))
}

fn join(dir: &[u8], name: &[u8]) -> Vec<u8> {
    [dir, b"/", name].concat()
}

// waitFor: the predicate runs first, a false predicate waits at least the deadline, a true one returns at once
#[test]
fn rw29_wait_for_times_out() {
    let mut calls = 0;
    assert!(waitFor(
        &mut || {
            calls += 1;
            true
        },
        milliseconds(0)
    ));
    assert_eq!(calls, 1);

    let mut calls = 0;
    let start = std::time::Instant::now();
    assert!(!waitFor(
        &mut || {
            calls += 1;
            false
        },
        milliseconds(30)
    ));
    let min = std::time::Duration::from_millis(30) * test_deadline_scale();
    assert!(
        start.elapsed() >= min,
        "waited {:?}, expected at least {:?}",
        start.elapsed(),
        min
    );
    assert!(calls >= 2);

    // a 0 ms deadline still runs the predicate at least once
    let mut calls = 0;
    assert!(!waitFor__2(
        &mut || {
            calls += 1;
            false
        },
        0
    ));
    assert!(calls >= 1);
}

// Sandbox drop removes the whole tree and nothing outside it
#[test]
fn rw29_sandbox_drop_removes_tree() {
    let outside = Sandbox::new();
    let sibling = join(outside.path(), b"keep");
    std::fs::create_dir_all(os_path(&sibling)).unwrap();
    std::fs::write(os_path(&join(&sibling, b"f")), b"x").unwrap();

    let sandbox = Sandbox::new();
    let root = sandbox.path().clone();
    std::fs::create_dir_all(os_path(&join(&root, b"a/b/c"))).unwrap();
    std::fs::create_dir_all(os_path(&join(&root, b"empty"))).unwrap();
    std::fs::write(os_path(&join(&root, b"a/b/c/leaf.txt")), b"leaf").unwrap();
    std::fs::write(os_path(&join(&root, b"a/top.txt")), b"top").unwrap();
    std::fs::write(os_path(&join(&root, b"root.txt")), b"").unwrap();
    assert!(os_path(&root).is_dir());
    drop(sandbox);
    assert!(!os_path(&root).exists());
    assert!(os_path(&join(&sibling, b"f")).is_file());
}

// createFileWithContents__2/__3 write the payload byte for byte, creating parent dirs; empty payloads too
#[test]
fn rw29_create_file_roundtrip() {
    let sandbox = Sandbox::new();
    let root = sandbox.path().clone();

    let p2 = join(&root, b"d1/d2/two.bin");
    let payload: Vec<u8> = (0..=255u8).cycle().take(70_000).collect();
    SandboxedTest::createFileWithContents__2(&p2, &payload);
    assert_eq!(std::fs::read(os_path(&p2)).unwrap(), payload);

    let p3 = join(&root, b"d3/three.txt");
    SandboxedTest::createFileWithContents__3(&p3, c"hello, fixture".as_ptr().cast());
    assert_eq!(std::fs::read(os_path(&p3)).unwrap(), b"hello, fixture");

    let empty2 = join(&root, b"empty2");
    SandboxedTest::createFileWithContents__2(&empty2, b"");
    assert_eq!(std::fs::read(os_path(&empty2)).unwrap(), b"");

    let empty3 = join(&root, b"empty3");
    SandboxedTest::createFileWithContents__3(&empty3, c"".as_ptr().cast());
    assert_eq!(std::fs::read(os_path(&empty3)).unwrap(), b"");

    // truncation: a shorter payload replaces a longer file
    SandboxedTest::createFileWithContents__2(&p2, b"short");
    assert_eq!(std::fs::read(os_path(&p2)).unwrap(), b"short");
}

// quietSettings: exactly the quiet keys and the random port
#[test]
fn rw29_quiet_settings() {
    let fixture = <SessionTest as crate::shim::gtest::Fixture>::__new();
    let mut settings = fixture.quietSettings();
    let map = settings
        .get_if::<tr_variant__Map>()
        .expect("quietSettings is a map");
    assert_eq!(
        map.value_if::<bool>(TR_KEY_peer_port_random_on_start),
        Some(true)
    );
    assert_eq!(map.value_if::<bool>(TR_KEY_dht_enabled), Some(false));
    assert_eq!(
        map.value_if::<bool>(TR_KEY_port_forwarding_enabled),
        Some(false)
    );
    assert_eq!(
        map.value_if::<i64>(TR_KEY_message_level),
        Some(TR_LOG_ERROR.0 as i64)
    );
    assert_eq!(map.size(), 4);
}
