// RW-31c W3 (B94, COORD 94) tests for the io source kind of the libevent/mio bridge (timer_ev.rs IoWatch). New code only:
// the io source does not exist on the libevent code. Not translated from upstream; no line format, no ledger row.
// See docs/audit/batches/B94/RW-31c-design.md sec. 3.1, 3.3.6 and 3.4.
use crate::ev_loop::evcompat::*;
use crate::timer_ev::{FdWatch, IoWatch, IO_READ, IO_WRITE};
use crate::utils_ev::evhelpers;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

fn scaled(d: Duration) -> Duration {
    let k = std::env::var("TR_TEST_DEADLINE_SCALE")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(1)
        .max(1);
    d * k
}

// a lock-enabled event base, its loop on this thread (run_for) or on its own thread (start_loop)
struct Base {
    evbase: evhelpers::evbase_unique_ptr,
    finished: Arc<AtomicBool>,
    looper: Option<std::thread::JoinHandle<()>>,
}

impl Base {
    fn new() -> Base {
        crate::utils::tr_lib_init();
        <dyn crate::session_thread::tr_session_thread>::tr_evthread_init();
        // SAFETY: event_base_new() takes no pointer arguments; the fresh base is owned by nothing else, so the handle takes it over.
        let evbase = unsafe { evhelpers::evbase_unique_ptr::new(event_base_new()) };
        Base {
            evbase,
            finished: Arc::new(AtomicBool::new(false)),
            looper: None,
        }
    }
    fn get(&self) -> *mut event_base {
        self.evbase.get()
    }
    fn start_loop(&mut self) {
        let base = self.get() as usize;
        self.finished.store(false, Ordering::SeqCst);
        let finished = self.finished.clone();
        self.looper = Some(std::thread::spawn(move || {
            super::test_fixtures::waitFor__3(
                base as *mut event_base,
                &mut || finished.load(Ordering::SeqCst),
                crate::shim::time::milliseconds(60_000),
            );
        }));
    }
    fn stop_loop(&mut self) {
        self.finished.store(true, Ordering::SeqCst);
        if let Some(t) = self.looper.take() {
            t.join().unwrap();
        }
    }
    fn run_for(&self, d: Duration) {
        super::test_fixtures::waitFor__3(
            self.get(),
            &mut || false,
            crate::shim::time::milliseconds(d.as_millis() as i64),
        );
    }
}

impl Drop for Base {
    fn drop(&mut self) {
        self.stop_loop();
    }
}

fn pair() -> (UnixStream, UnixStream) {
    let (a, b) = UnixStream::pair().unwrap();
    a.set_nonblocking(true).unwrap();
    b.set_nonblocking(true).unwrap();
    (a, b)
}

fn counter(n: &Arc<AtomicUsize>) -> Box<dyn FnMut(i32) + Send> {
    let n = n.clone();
    Box::new(move |_| {
        n.fetch_add(1, Ordering::SeqCst);
    })
}

#[test]
fn rw31c_bridge_io_set_armed_register_modify_deregister() {
    let base = Base::new();
    let (ours, mut peer) = pair();
    let (reads, writes) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let w = IoWatch::new(
        base.get(),
        ours.as_raw_fd(),
        counter(&reads),
        counter(&writes),
    )
    .unwrap();
    // nothing armed: not in epoll
    assert_eq!(None, w.registered_for_test());
    w.set_armed(IO_READ, true);
    assert_eq!(Some((true, false)), w.registered_for_test());
    w.set_armed(IO_WRITE, true);
    assert_eq!(Some((true, true)), w.registered_for_test());
    w.set_armed(IO_READ, false);
    assert_eq!(Some((false, true)), w.registered_for_test());
    w.set_armed(IO_WRITE, false);
    assert_eq!(None, w.registered_for_test());
    // disarmed: a ready socket is not reported
    peer.write_all(b"x").unwrap();
    base.run_for(Duration::from_millis(100));
    assert_eq!(
        (0, 0),
        (reads.load(Ordering::SeqCst), writes.load(Ordering::SeqCst))
    );
    // one-shot READ: one callback per arming although the socket stays readable; the fired direction leaves epoll
    w.set_armed(IO_READ, true);
    base.run_for(Duration::from_millis(100));
    assert_eq!(1, reads.load(Ordering::SeqCst));
    assert_eq!(None, w.registered_for_test());
    base.run_for(Duration::from_millis(100));
    assert_eq!(1, reads.load(Ordering::SeqCst));
    // re-armed: still readable, reported again (level behaviour of a re-added event)
    w.set_armed(IO_READ, true);
    base.run_for(Duration::from_millis(100));
    assert_eq!(2, reads.load(Ordering::SeqCst));
    // one-shot WRITE beside an armed READ that does not fire: READ stays registered
    let (quiet, _quiet_peer) = pair();
    let (r2, w2) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let w_quiet = IoWatch::new(base.get(), quiet.as_raw_fd(), counter(&r2), counter(&w2)).unwrap();
    w_quiet.set_armed(IO_READ, true);
    w_quiet.set_armed(IO_WRITE, true);
    base.run_for(Duration::from_millis(100));
    assert_eq!(
        (0, 1),
        (r2.load(Ordering::SeqCst), w2.load(Ordering::SeqCst))
    );
    assert_eq!(Some((true, false)), w_quiet.registered_for_test());
    // a disarm of a direction that is not armed is a no-op
    w_quiet.set_armed(IO_WRITE, false);
    assert_eq!(Some((true, false)), w_quiet.registered_for_test());
    drop(w_quiet);
    drop(w);
}

#[test]
fn rw31c_bridge_io_cross_thread_remove_waits_for_running_callback() {
    let mut base = Base::new();
    let (ours, mut peer) = pair();
    let (in_cb, done_cb) = (
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    );
    let (i2, d2) = (in_cb.clone(), done_cb.clone());
    let w = IoWatch::new(
        base.get(),
        ours.as_raw_fd(),
        Box::new(move |_| {
            i2.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(400));
            d2.store(true, Ordering::SeqCst);
        }),
        Box::new(|_| {}),
    )
    .unwrap();
    w.set_armed(IO_READ, true);
    struct SendWatch(IoWatch);
    // SAFETY: IoWatch holds an Arc<Bridge> (Send + Sync) and a token; it is moved, never shared.
    unsafe impl Send for SendWatch {}
    let sw = SendWatch(w);
    let (tx, rx) = mpsc::channel();
    let (i3, d3) = (in_cb.clone(), done_cb.clone());
    let dropper = std::thread::spawn(move || {
        while !i3.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(1));
        }
        drop(sw); // the loop thread runs the callback now: this waits for it
        let _ = tx.send(d3.load(Ordering::SeqCst));
    });
    base.start_loop();
    peer.write_all(b"x").unwrap();
    let done_when_dropped = rx
        .recv_timeout(scaled(Duration::from_secs(10)))
        .expect("remove_io returned (no hang)");
    assert!(
        done_when_dropped,
        "remove_io from another thread returned before the running callback finished"
    );
    dropper.join().unwrap();
    base.stop_loop();
}

#[test]
fn rw31c_bridge_io_remove_in_own_callback_does_not_wait() {
    let mut base = Base::new();
    let (ours, mut peer) = pair();
    let slot: Arc<Mutex<Option<IoWatch>>> = Arc::new(Mutex::new(None));
    let (tx, rx) = mpsc::channel();
    let s2 = slot.clone();
    let w = IoWatch::new(
        base.get(),
        ours.as_raw_fd(),
        Box::new(move |_| {
            // the watch drops inside its own callback, on the loop thread: no wait for itself
            let mine = s2.lock().unwrap().take();
            drop(mine);
            let _ = tx.send(());
        }),
        Box::new(|_| {}),
    )
    .unwrap();
    w.set_armed(IO_READ, true);
    w.set_armed(IO_WRITE, true);
    *slot.lock().unwrap() = Some(w);
    base.start_loop();
    peer.write_all(b"x").unwrap();
    rx.recv_timeout(scaled(Duration::from_secs(10)))
        .expect("the callback dropped its own watch and returned");
    base.stop_loop();
    assert!(slot.lock().unwrap().is_none());
}

#[test]
fn rw31c_bridge_io_last_fdwatch_dropped_io_still_fires() {
    let base = Base::new();
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let fd_watch = FdWatch::new(base.get(), udp.as_raw_fd(), Box::new(|_| {})).unwrap();
    let (ours, mut peer) = pair();
    let reads = Arc::new(AtomicUsize::new(0));
    let w = IoWatch::new(
        base.get(),
        ours.as_raw_fd(),
        counter(&reads),
        Box::new(|_| {}),
    )
    .unwrap();
    w.set_armed(IO_READ, true);
    // the last Fd source goes; the io source keeps the bridge poll event on
    drop(fd_watch);
    peer.write_all(b"x").unwrap();
    base.run_for(Duration::from_millis(200));
    assert_eq!(1, reads.load(Ordering::SeqCst));
    drop(w);
}

#[test]
fn rw31c_bridge_io_cross_thread_remove_waits_for_lock_free_closure() {
    let mut base = Base::new();
    let (ours, mut peer) = pair();
    let ran = Arc::new(AtomicBool::new(false));
    let r2 = ran.clone();
    let w = IoWatch::new(
        base.get(),
        ours.as_raw_fd(),
        Box::new(move |_| {
            r2.store(true, Ordering::SeqCst);
        }),
        Box::new(|_| {}),
    )
    .unwrap();
    let (ptx, prx) = mpsc::channel();
    w.bridge_for_test()
        .set_io_pause_for_test(Some((Duration::from_millis(300), ptx)));
    w.set_armed(IO_READ, true);
    base.start_loop();
    peer.write_all(b"x").unwrap();
    // dispatch marked the closure running and is in the pause
    prx.recv_timeout(scaled(Duration::from_secs(10)))
        .expect("dispatch entered the pause");
    let unrelated = Mutex::new(());
    let t0 = Instant::now();
    {
        let _held = unrelated.lock().unwrap();
        w.bridge_for_test().set_io_pause_for_test(None);
        drop(w);
    }
    // the drop waited for the paused closure, which takes no lock of ours, and returned after it ran
    assert!(ran.load(Ordering::SeqCst));
    assert!(t0.elapsed() < scaled(Duration::from_secs(10)));
    base.stop_loop();
}
