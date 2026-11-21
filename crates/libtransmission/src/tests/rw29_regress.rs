// RW-29 (B89, COORD 91) regression tests for the test fixture helpers in tests/test_fixtures.rs.
// Not translated from upstream; no line format, no ledger row. They pin the behaviour the fixtures had before
// RW-29 (S0) and test the safe helpers RW-29 introduced (wait_until, depthFirstWalk on byte paths, the
// file writers on slices, the lazy settings, the verify notifier).
use super::test_fixtures::*;
use crate::log::*;
use crate::quark::*;
use crate::shim::time::*;
use crate::torrent::*;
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

// wait_until: the pump runs between failed checks only, never after success and never after the final false
#[test]
fn rw29_wait_until_pumps_between_checks() {
    let tests = std::cell::Cell::new(0);
    let pumps = std::cell::Cell::new(0);
    let far = steady_clock::now() + seconds(60);
    assert!(wait_until(
        far,
        &mut || {
            tests.set(tests.get() + 1);
            tests.get() == 3
        },
        &mut || pumps.set(pumps.get() + 1)
    ));
    assert_eq!((tests.get(), pumps.get()), (3, 2));

    // deadline already passed: one check, no pump
    let (tests, pumps) = (std::cell::Cell::new(0), std::cell::Cell::new(0));
    let past = steady_clock::now() - milliseconds(1);
    assert!(!wait_until(
        past,
        &mut || {
            tests.set(tests.get() + 1);
            false
        },
        &mut || pumps.set(pumps.get() + 1)
    ));
    assert_eq!((tests.get(), pumps.get()), (1, 0));

    // a short deadline: every pump is followed by one more check, the last check is not followed by a pump
    let (tests, pumps) = (std::cell::Cell::new(0), std::cell::Cell::new(0));
    let start = std::time::Instant::now();
    let soon = steady_clock::now() + milliseconds(20);
    assert!(!wait_until(
        soon,
        &mut || {
            tests.set(tests.get() + 1);
            false
        },
        &mut || {
            pumps.set(pumps.get() + 1);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    ));
    assert!(start.elapsed() >= std::time::Duration::from_millis(20));
    assert!(pumps.get() >= 1);
    assert_eq!(tests.get(), pumps.get() + 1);
}

fn walk(root: &[u8]) -> Vec<Vec<u8>> {
    let mut seen = Vec::new();
    depthFirstWalk(root, &mut |p: &[u8]| seen.push(p.to_vec()));
    seen
}

// depthFirstWalk: post order (children before their parent, the root last), each entry once, no . or ..
#[test]
fn rw29_depth_first_walk_post_order() {
    let sandbox = Sandbox::new();
    let root = join(sandbox.path(), b"t");
    std::fs::create_dir_all(os_path(&join(&root, b"a/b"))).unwrap();
    std::fs::create_dir_all(os_path(&join(&root, b"a/d"))).unwrap();
    std::fs::write(os_path(&join(&root, b"a/b/c.txt")), b"c").unwrap();
    std::fs::write(os_path(&join(&root, b"e.txt")), b"e").unwrap();

    let seen = walk(&root);
    let expected: std::collections::BTreeSet<Vec<u8>> = [
        root.clone(),
        join(&root, b"a"),
        join(&root, b"a/b"),
        join(&root, b"a/b/c.txt"),
        join(&root, b"a/d"),
        join(&root, b"e.txt"),
    ]
    .into_iter()
    .collect();
    assert_eq!(seen.len(), expected.len(), "{:?}", seen);
    assert_eq!(
        seen.iter()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>(),
        expected
    );
    assert_eq!(seen.last(), Some(&root));
    let pos = |p: &[u8]| seen.iter().position(|s| s == p).unwrap();
    assert!(pos(&join(&root, b"a/b/c.txt")) < pos(&join(&root, b"a/b")));
    assert!(pos(&join(&root, b"a/b")) < pos(&join(&root, b"a")));
    assert!(pos(&join(&root, b"a/d")) < pos(&join(&root, b"a")));
    assert!(seen
        .iter()
        .all(|s| !s.ends_with(b"/.") && !s.ends_with(b"/..")));

    // a plain file is visited once, as itself
    let file = join(&root, b"e.txt");
    assert_eq!(walk(&file), vec![file.clone()]);
}

// depthFirstWalk: a name that is not UTF-8 is handed to the callback under its exact bytes (upstream copies bytes)
#[test]
fn rw29_depth_first_walk_non_utf8_name() {
    let sandbox = Sandbox::new();
    let root = join(sandbox.path(), b"n");
    std::fs::create_dir_all(os_path(&root)).unwrap();
    let odd = join(&root, b"bad-\xff\xfe-name");
    if std::fs::write(os_path(&odd), b"x").is_err() {
        // a file system that rejects non-UTF-8 names (macOS APFS); the Linux container runs the check
        return;
    }
    let seen = walk(&root);
    assert_eq!(seen, vec![odd.clone(), root.clone()]);
    Sandbox::rimraf(&root, false);
    assert!(!os_path(&root).exists());
}

// rimraf: removes a whole tree; a path that does not exist is a no-op
#[test]
fn rw29_rimraf_temp_tree() {
    let sandbox = Sandbox::new();
    let root = join(sandbox.path(), b"r");
    std::fs::create_dir_all(os_path(&join(&root, b"x/y/z"))).unwrap();
    std::fs::create_dir_all(os_path(&join(&root, b"empty"))).unwrap();
    std::fs::write(os_path(&join(&root, b"x/y/z/f")), b"f").unwrap();
    std::fs::write(os_path(&join(&root, b"x/g")), b"g").unwrap();
    let keep = join(sandbox.path(), b"keep.txt");
    std::fs::write(os_path(&keep), b"k").unwrap();

    Sandbox::rimraf(&root, false);
    assert!(!os_path(&root).exists());
    assert!(os_path(&keep).is_file());

    Sandbox::rimraf(&join(sandbox.path(), b"does-not-exist"), false);
    assert!(os_path(&keep).is_file());
}

fn open_for_write(path: &[u8]) -> crate::file::tr_sys_file_t {
    use crate::file::*;
    let fd = tr_sys_file_open(
        crate::shim::c_str(path).as_ptr(),
        (TR_SYS_FILE_WRITE.0 as i32)
            | (TR_SYS_FILE_CREATE.0 as i32)
            | (TR_SYS_FILE_TRUNCATE.0 as i32),
        0o600,
        None,
    );
    assert!(fd >= 0);
    fd
}

// blockingFileWrite: writes data_len bytes of the slice, a zero length writes nothing, a bad fd reports the error
#[test]
fn rw29_blocking_file_write() {
    let sandbox = Sandbox::new();

    let big = join(sandbox.path(), b"big.bin");
    let data: Vec<u8> = (0..(1024 * 1024 + 3)).map(|i| (i % 251) as u8).collect();
    let fd = open_for_write(&big);
    let mut error = crate::error::tr_error::new();
    SandboxedTest::blockingFileWrite(fd, &data, data.len(), Some(&mut error));
    assert!(!error.operator_bool());
    crate::file::tr_sys_file_close(fd, None);
    assert_eq!(std::fs::read(os_path(&big)).unwrap(), data);

    // data_len shorter than the slice: only data_len bytes
    let part = join(sandbox.path(), b"part.bin");
    let fd = open_for_write(&part);
    SandboxedTest::blockingFileWrite(fd, &data, 10, None);
    crate::file::tr_sys_file_close(fd, None);
    assert_eq!(std::fs::read(os_path(&part)).unwrap(), &data[..10]);

    let empty = join(sandbox.path(), b"empty.bin");
    let fd = open_for_write(&empty);
    let mut error = crate::error::tr_error::new();
    SandboxedTest::blockingFileWrite(fd, b"", 0, Some(&mut error));
    assert!(!error.operator_bool());
    crate::file::tr_sys_file_close(fd, None);
    assert_eq!(std::fs::read(os_path(&empty)).unwrap(), b"");

    // a failing write (fd opened read-only) sets the error and stops; with no out-parameter the local one is used
    let fd = crate::file::tr_sys_file_open(
        crate::shim::c_str(&big).as_ptr(),
        crate::file::TR_SYS_FILE_READ.0 as i32,
        0,
        None,
    );
    assert!(fd >= 0);
    let mut error = crate::error::tr_error::new();
    SandboxedTest::blockingFileWrite(fd, b"abc", 3, Some(&mut error));
    assert!(error.operator_bool());
    SandboxedTest::blockingFileWrite(fd, b"abc", 3, None);
    crate::file::tr_sys_file_close(fd, None);
    assert_eq!(std::fs::read(os_path(&big)).unwrap(), data);
}

// createFileWithContents (3-argument form) and createTmpfileWithContents write n bytes of the slice
#[test]
fn rw29_create_file_with_contents_slice() {
    let sandbox = Sandbox::new();
    let p = join(sandbox.path(), b"sub/three-arg.bin");
    SandboxedTest::createFileWithContents(&p, b"abcdef", 4);
    assert_eq!(std::fs::read(os_path(&p)).unwrap(), b"abcd");

    let mut tmpl = join(sandbox.path(), b"tmp/file-XXXXXX");
    tmpl.push(0);
    SandboxedTest::createTmpfileWithContents(tmpl.as_mut_ptr().cast(), b"payload", 7);
    tmpl.pop();
    assert!(!tmpl.ends_with(b"XXXXXX"));
    assert_eq!(std::fs::read(os_path(&tmpl)).unwrap(), b"payload");
}

// A SessionTest-derived fixture that writes settings before SessionTest::SetUp (IncompleteDirTest pattern,
// move_test.rs:73), through the safe settings_variant().
#[repr(C)]
pub struct Rw29SettingsTest {
    pub base: SessionTest,
    settings_before_setup: *mut tr_variant,
}
impl crate::shim::gtest::Fixture for Rw29SettingsTest {
    fn __new() -> Self {
        Rw29SettingsTest {
            base: SessionTest::__new(),
            settings_before_setup: std::ptr::null_mut(),
        }
    }
    fn SetUpTestSuite() {
        SessionTest::SetUpTestSuite()
    }
    fn SetUp(&mut self) {
        let map = self
            .base
            .settings_variant()
            .get_if::<tr_variant__Map>()
            .expect("settings is a map");
        map.insert_or_assign(TR_KEY_download_dir, b"rw29-dl".to_vec());
        map.insert_or_assign(TR_KEY_speed_limit_down, 77i64);
        self.settings_before_setup = self.base.settings();
        self.base.SetUp();
    }
    fn TearDown(&mut self) {
        self.base.TearDown()
    }
}

// rw29_settings_lazy_and_stable: settings() is created once and keeps its address; keys written before SetUp reach
// the session; sessionInit filled the dirs under the sandbox
crate::TEST_F!(Rw29SettingsTest, rw29_settings_lazy_and_stable, |this| {
    let p1 = this.base.settings();
    let p2 = this.base.settings();
    assert!(!p1.is_null());
    assert_eq!(p1, p2);
    assert_eq!(p1, this.settings_before_setup);
    assert_eq!(p1, this.base.settings_variant() as *mut tr_variant);

    let sandbox = this.base.base.sandboxDir();
    let dl = join(&sandbox, b"rw29-dl");
    let inc = join(&sandbox, b"Incomplete");
    {
        let map = this
            .base
            .settings_variant()
            .get_if::<tr_variant__Map>()
            .expect("settings is a map");
        assert_eq!(map.value_if::<&[u8]>(TR_KEY_download_dir), Some(&dl[..]));
        assert_eq!(map.value_if::<&[u8]>(TR_KEY_incomplete_dir), Some(&inc[..]));
        assert_eq!(map.value_if::<i64>(TR_KEY_speed_limit_down), Some(77));
        assert_eq!(map.value_if::<bool>(TR_KEY_dht_enabled), Some(false));
    }
    assert!(os_path(&dl).is_dir());

    let session = this.base.session();
    assert_eq!(
        cs(crate::session::tr_sessionGetDownloadDir(session)).to_bytes(),
        &dl[..]
    );
    assert_eq!(
        crate::session::tr_sessionGetSpeedLimit_KBps(session, crate::transmission::TR_DOWN),
        77
    );
});

fn fake_tor(addr: usize) -> *mut tr_torrent {
    // only compared by address, never dereferenced (as the notifier does)
    addr as *mut tr_torrent
}

// verify notifier: a notify from another thread after the wait has started wakes it
#[test]
fn rw29_verify_notifier_wakes_on_notify() {
    let notifier = VerifyNotifier::default();
    let a = fake_tor(0x1000);
    let lock = verify_lock(&notifier);
    let n = lock.len();
    let other = notifier.clone();
    let t = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(50));
        verify_notify(&other, fake_tor(0x1000));
    });
    assert!(verify_wait(
        &notifier,
        lock,
        a,
        n,
        std::time::Duration::from_secs(20)
    ));
    t.join().unwrap();
    assert_eq!(*verify_lock(&notifier), vec![0x1000]);
}

// verify notifier: a notify for another torrent does not end the wait; it times out false after the timeout
#[test]
fn rw29_verify_notifier_other_torrent_times_out() {
    let notifier = VerifyNotifier::default();
    let a = fake_tor(0x1000);
    let lock = verify_lock(&notifier);
    let n = lock.len();
    let other = notifier.clone();
    let t = std::thread::spawn(move || verify_notify(&other, fake_tor(0x2000)));
    let start = std::time::Instant::now();
    let timeout = std::time::Duration::from_millis(200);
    assert!(!verify_wait(&notifier, lock, a, n, timeout));
    assert!(start.elapsed() >= timeout);
    t.join().unwrap();
}

// verify notifier: the predicate reads state, so a notify done before the wait parks is still seen; an older
// entry (before n_previously_verified) is not; the last entry decides (upstream back() == tor)
#[test]
fn rw29_verify_notifier_reads_state() {
    let notifier = VerifyNotifier::default();
    let a = fake_tor(0x1000);
    let b = fake_tor(0x2000);
    let short = std::time::Duration::from_millis(50);

    // a was verified before this wait began: not counted
    verify_notify(&notifier, a);
    let lock = verify_lock(&notifier);
    let n = lock.len();
    assert!(!verify_wait(&notifier, lock, a, n, short));

    // n read, then the notify lands before the wait parks (the callback ran while the verify started)
    let n = verify_lock(&notifier).len();
    verify_notify(&notifier, a);
    let lock = verify_lock(&notifier);
    assert!(verify_wait(&notifier, lock, a, n, short));

    // a then b: the wait for a sees b last and times out, as upstream
    let n = verify_lock(&notifier).len();
    verify_notify(&notifier, a);
    verify_notify(&notifier, b);
    let lock = verify_lock(&notifier);
    assert!(!verify_wait(&notifier, lock, a, n, short));
    let lock = verify_lock(&notifier);
    assert!(verify_wait(&notifier, lock, b, n, short));
}

// verify notifier: a panic while the lock is held (poison) does not make the next notify or wait panic
#[test]
fn rw29_verify_notifier_survives_poison() {
    let notifier = VerifyNotifier::default();
    let other = notifier.clone();
    let r = std::thread::spawn(move || {
        let _g = verify_lock(&other);
        panic!("rw29: poison the notifier");
    })
    .join();
    assert!(r.is_err());
    assert!(notifier.0.is_poisoned());
    let a = fake_tor(0x1000);
    let lock = verify_lock(&notifier);
    let n = lock.len();
    drop(lock);
    verify_notify(&notifier, a);
    let lock = verify_lock(&notifier);
    assert!(verify_wait(
        &notifier,
        lock,
        a,
        n,
        std::time::Duration::from_millis(50)
    ));
}

// verify notifier in the fixture: blockingTorrentVerify on a real torrent goes through the same helpers
crate::TEST_F!(
    SessionTest,
    rw29_blockingTorrentVerifyUsesNotifier,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        assert!(!tor.is_null());
        let notifier = this.verified_notifier();
        let before = verify_lock(&notifier).len();
        this.blockingTorrentVerify(tor);
        let after = verify_lock(&notifier).clone();
        assert_eq!(after.len(), before + 1);
        assert_eq!(after.last(), Some(&(tor as usize)));
    }
);
