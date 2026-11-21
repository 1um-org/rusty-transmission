// RW-31c W1 (B94, COORD 94) golden and regression tests for the native (inotify) watchdir.
// Not translated from upstream; no line format, no ledger row. The tests marked G were committed and green on the
// bufferevent code first (D-697) and pass unmodified on the mio-bridge code; see docs/audit/batches/B94/RW-31c-design.md sec. 1.3.
use super::watchdir_test::*;
use crate::shim::gtest::*;
use crate::shim::*;
use crate::watchdir::*;
use std::cell::RefCell;
use std::rc::Rc;

const PROCESS: milliseconds = milliseconds(300);

type Names = Rc<RefCell<Vec<Vec<u8>>>>;

fn recorder(names: &Names) -> Watchdir__Callback {
    let names = names.clone();
    Box::new(move |_dirname: &[u8], basename: &[u8]| {
        names.borrow_mut().push(basename.to_vec());
        Watchdir__Action::Done
    })
}

fn native(name: &str, body: impl FnOnce(&mut WatchDirTest)) {
    run_test_p::<WatchDirTest, WatchMode>("RW31cWatchDir", name, WatchMode::NATIVE, body);
}

// G: more than 4096 bytes of inotify events at one readiness (one bufferevent_readcb read, EVBUFFER_MAX_READ): every file is still reported, each once
#[test]
fn rw31c_watchdir_burst_of_files_all_reported() {
    native("burst_of_files_all_reported", |this| {
        let dir = this.base.sandboxDir();
        let names: Names = Rc::default();
        let watchdir = this.createWatchDir(&dir, recorder(&names));
        assert!(watchdir.is_some());
        this.processEvents(PROCESS);
        assert!(names.borrow().is_empty());

        // 2 events (IN_CREATE, IN_CLOSE_WRITE) of 16 + 32 bytes per file: 300 files queue 28800 bytes
        let expected: std::collections::BTreeSet<Vec<u8>> = (0..300)
            .map(|i| format!("rw31c-burst-file-{i:03}.torrent").into_bytes())
            .collect();
        for name in &expected {
            WatchDirTest::createFile(&dir, name, b"");
        }
        for _ in 0..5 {
            this.processEvents(PROCESS);
            if names.borrow().len() >= expected.len() {
                break;
            }
        }
        let got = names.borrow();
        let unique: std::collections::BTreeSet<Vec<u8>> = got.iter().cloned().collect();
        assert_eq!(
            got.len(),
            expected.len(),
            "every file reported exactly once"
        );
        assert_eq!(unique, expected);
        drop(got);
        drop(watchdir);
    });
}

// G: a name of NAME_MAX (255) bytes comes through whole
#[test]
fn rw31c_watchdir_max_length_name_reported() {
    native("max_length_name_reported", |this| {
        let dir = this.base.sandboxDir();
        let names: Names = Rc::default();
        let watchdir = this.createWatchDir(&dir, recorder(&names));
        assert!(watchdir.is_some());
        this.processEvents(PROCESS);

        let mut name = b"rw31c-".to_vec();
        name.resize(255, b'n');
        WatchDirTest::createFile(&dir, &name, b"");
        this.processEvents(PROCESS);
        assert_eq!(*names.borrow(), vec![name]);
        drop(watchdir);
    });
}

// G: events still queued in the kernel when the watchdir is dropped: no callback afterwards, and nothing touches the freed object (ASan)
#[test]
fn rw31c_watchdir_dropped_with_queued_events_no_callback() {
    native("dropped_with_queued_events_no_callback", |this| {
        let dir = this.base.sandboxDir();
        let names: Names = Rc::default();
        let watchdir = this.createWatchDir(&dir, recorder(&names));
        assert!(watchdir.is_some());
        this.processEvents(PROCESS);

        for i in 0..20 {
            WatchDirTest::createFile(&dir, format!("rw31c-queued-{i}").as_bytes(), b"");
        }
        drop(watchdir);
        this.processEvents(PROCESS);
        assert!(names.borrow().is_empty());
    });
}

// G: the watch test on a base made after libevent locking is on (the daemon's base, C87 / RW-31e)
#[test]
fn rw31c_watchdir_on_lock_enabled_base() {
    <dyn crate::session_thread::tr_session_thread>::tr_evthread_init();
    native("on_lock_enabled_base", |this| {
        let dir = this.base.sandboxDir();
        let names: Names = Rc::default();
        let watchdir = this.createWatchDir(&dir, recorder(&names));
        assert!(watchdir.is_some());
        this.processEvents(PROCESS);
        assert!(names.borrow().is_empty());

        WatchDirTest::createFile(&dir, b"rw31c-locked-1", b"");
        this.processEvents(PROCESS);
        assert_eq!(*names.borrow(), vec![b"rw31c-locked-1".to_vec()]);

        names.borrow_mut().clear();
        WatchDirTest::createDir(&dir, b"rw31c-locked-dir");
        WatchDirTest::createFile(&dir, b"rw31c-locked-2", b"");
        this.processEvents(PROCESS);
        assert_eq!(*names.borrow(), vec![b"rw31c-locked-2".to_vec()]);
        drop(watchdir);
    });
}

// new code only (RW-31c W1): the low-watermark rule of the input buffer. 8 bytes of a header give no callback and stay
// buffered; the rest of the event completes it and the file is reported.
#[test]
fn rw31c_watchdir_partial_header_waits_for_watermark() {
    native("partial_header_waits_for_watermark", |this| {
        let dir = this.base.sandboxDir();
        let names: Names = Rc::default();
        let evbase = this.ev_base_for_test();
        let mut handle = crate::watchdir_inotify::InotifyWatchdirTestHandle::new(
            &dir,
            recorder(&names),
            this.timer_maker_for_test(),
            evbase,
        );

        let file = b"rw31c-partial.txt";
        WatchDirTest::createFile(&dir, file, b"");
        let mut name = file.to_vec();
        name.resize(32, 0);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&handle.inwd().to_ne_bytes());
        bytes.extend_from_slice(&libc::IN_CREATE.to_ne_bytes());
        bytes.extend_from_slice(&0u32.to_ne_bytes());
        bytes.extend_from_slice(&(name.len() as u32).to_ne_bytes());
        bytes.extend_from_slice(&name);

        assert!(!handle.feed(&bytes[..8]));
        assert_eq!(handle.buffered(), 8);
        assert!(names.borrow().is_empty());
        assert!(handle.feed(&bytes[8..]));
        assert_eq!(handle.buffered(), 0);
        assert_eq!(*names.borrow(), vec![file.to_vec()]);
        drop(handle);
    });
}
