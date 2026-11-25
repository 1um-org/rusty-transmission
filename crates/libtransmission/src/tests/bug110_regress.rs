// BUG-110 (cell C115): a panic on the curl thread or the verify thread ends the process (the port's form of upstream's
// terminate: an exception leaving a std::thread function, web.cc curl thread and verify.cc detached thread). Not
// translated from upstream; no line format, no ledger row. Same form as BUG-109 (tests/bug109_regress.rs).
//
// Each case runs in a child process of the test binary (the parent re-runs itself with `--exact <path> --nocapture
// --test-threads=1` and the env var TR_BUG110_CHILD, which only this file reads). Linux only (`not(miri)` too): no
// deliberate crash on the macOS host (RULEBOOK-OPS "No deliberate crash"). The child waits at most 5 s for the abort and
// then returns normally, so on code without the fix the child passes (a discarded panic) and the parent's assertion
// fails; with the fix the child dies of SIGABRT after the line naming the thread.
// The tr-signals thread has no case: its only fallible call (pthread_sigmask SIG_UNBLOCK with a valid set) cannot be
// made to fail from a test.
#![cfg_attr(any(miri, not(target_os = "linux")), allow(unused_imports, dead_code))]

macro_rules! linux_only {
    ($($i:item)*) => {
        $(
            #[cfg(all(target_os = "linux", not(miri)))]
            $i
        )*
    };
}

linux_only! {
    use crate::tests::test_fixtures::test_deadline_scale;
    use crate::torrent_metainfo::tr_torrent_metainfo;
    use crate::verify::*;
    use crate::web::*;
    use crate::shim::time::milliseconds;
    use crate::transmission::*;
    use std::os::unix::process::ExitStatusExt;
    use std::process::{Command, ExitStatus, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    const CHILD_ENV: &str = "TR_BUG110_CHILD";

    struct Outcome {
        status: ExitStatus,
        stdout: String,
        stderr: String,
    }
    impl Outcome {
        fn dump(&self) -> String {
            format!("status {:?}\n--- stdout\n{}\n--- stderr\n{}", self.status, self.stdout, self.stderr)
        }
        // the child died of SIGABRT and wrote the line naming `thread`
        fn aborted_on(&self, thread: &str) {
            assert!(self.stdout.contains("running 1 test"), "the child did not run exactly this test\n{}", self.dump());
            assert_eq!(self.status.signal(), Some(libc::SIGABRT), "the child did not die of SIGABRT\n{}", self.dump());
            assert!(!self.stdout.contains("test result:"), "the child finished its test\n{}", self.dump());
            let line = format!("transmission: a panic on the {thread} thread (");
            assert!(self.stderr.contains(&line), "stderr has no {line:?}\n{}", self.dump());
        }
    }

    fn is_child(name: &str) -> bool {
        std::env::var_os(CHILD_ENV).as_deref() == Some(std::ffi::OsStr::new(name))
    }

    // The parent half: runs this test's own child and returns its outcome; None in the child (it runs its body)
    fn child_case(name: &str) -> Option<Outcome> {
        if is_child(name) {
            return None;
        }
        let dir = std::env::temp_dir().join(format!("bug110-child-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (out_path, err_path) = (dir.join("stdout"), dir.join("stderr"));
        let path = format!("tests::bug110_regress::{name}");
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &path, "--nocapture", "--test-threads=1"])
            .env(CHILD_ENV, name)
            .stdout(Stdio::from(std::fs::File::create(&out_path).unwrap()))
            .stderr(Stdio::from(std::fs::File::create(&err_path).unwrap()))
            .spawn()
            .expect("spawn the child");
        let end = Instant::now() + Duration::from_secs(60 * u64::from(test_deadline_scale()));
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() > end {
                let _ = child.kill(); // SIGKILL
                let _ = child.wait();
                panic!("{name}: the child hung (killed after 60 s)");
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let read = |p: &std::path::Path| String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default()).into_owned();
        let outcome = Outcome { status, stdout: read(&out_path), stderr: read(&err_path) };
        let _ = std::fs::remove_dir_all(&dir);
        Some(outcome)
    }

    // the child's wait for an abort that the fix delivers
    fn wait_for_abort() {
        let end = Instant::now() + Duration::from_secs(5 * u64::from(test_deadline_scale()));
        while Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    // `now()` panics on every thread but the creating one: the curl thread calls it once a deadline exists
    struct PanicOnCurlThread {
        creator: std::thread::ThreadId,
    }
    impl tr_web__Mediator for PanicOnCurlThread {
        fn now(&self) -> i64 {
            if std::thread::current().id() != self.creator {
                panic!("bug110-curl-panic");
            }
            crate::shim::time_now()
        }
    }

    #[test]
    fn bug110_curl_thread_panic_aborts() {
        if let Some(o) = child_case("bug110_curl_thread_panic_aborts") {
            o.aborted_on("curl");
            return;
        }
        let mut web = tr_web::create(Box::new(PanicOnCurlThread { creator: std::thread::current().id() }));
        // BUG-116/HK-53: the injected panic fires only when the curl thread calls now() via deadline_reached() with a
        // deadline already stored. An idle curl thread that wakes after the store breaks out of its loop without calling
        // now(), so the thread must not be idle (or past its loop top) before startShutdown stores the deadline. The task
        // below guarantees that: the connection to 127.0.0.1:1 is refused, so the curl thread ends the task and runs its
        // done function on the curl thread, which blocks until main has returned from startShutdown. While it is blocked
        // the task still counts as running (web.rs `complete` lowers the count only after the done function returns), so
        // the thread cannot be idle; when released it returns to its loop top with the deadline already stored and
        // calls now(), which panics. Nothing the curl thread does before the gate opens depends on timing: the deadline
        // is 0 until the store, so deadline_reached() does not call now() earlier. The gate wait is capped at 60 s only to
        // keep a broken test from hanging forever.
        let gate = Arc::new(AtomicBool::new(false));
        let gate_in_task = gate.clone();
        web.fetch(tr_web__FetchOptions::with_closure(
            b"http://127.0.0.1:1/",
            move |_response| {
                let end = Instant::now() + Duration::from_secs(60);
                while !gate_in_task.load(SeqCst) && Instant::now() < end {
                    std::thread::sleep(Duration::from_millis(1));
                }
            },
            tr_web__FetchOptions::DefaultTimeoutSecs,
        ));
        web.startShutdown(milliseconds(10000));
        gate.store(true, SeqCst);
        wait_for_abort();
        drop(web);
    }

    struct PanicOnStart {
        tm: tr_torrent_metainfo,
        started: Arc<AtomicBool>,
    }
    impl tr_verify_worker__Mediator for PanicOnStart {
        fn metainfo(&self) -> &tr_torrent_metainfo {
            &self.tm
        }
        fn find_file(&self, _file_index: tr_file_index_t) -> Option<Vec<u8>> {
            None
        }
        fn on_verify_queued(&mut self) {}
        fn on_verify_started(&mut self) {
            self.started.store(true, SeqCst);
            panic!("bug110-verify-panic");
        }
        fn on_piece_checked(&mut self, _piece: tr_piece_index_t, _has_piece: bool) {}
        fn on_verify_done(&mut self, _aborted: bool) {}
    }

    #[test]
    fn bug110_verify_thread_panic_aborts() {
        if let Some(o) = child_case("bug110_verify_thread_panic_aborts") {
            o.aborted_on("verify");
            return;
        }
        let started = Arc::new(AtomicBool::new(false));
        let worker = tr_verify_worker::new();
        worker.add(Some(Box::new(PanicOnStart { tm: tr_torrent_metainfo::new(), started })), TR_PRI_NORMAL);
        wait_for_abort();
        // without the fix the worker's destructor would poll forever (verify_thread_id_ stays set): leak it
        std::mem::forget(worker);
    }
}
