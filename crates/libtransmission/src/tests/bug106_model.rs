// BUG-106 Miri models (A106, worker 109-D106; not translated from upstream, no line format, no ledger row). Written, not run.
// A reduced model with no production code, in the style of rw19d_model.rs. `Sess` stands for tr_session. Thread S is the
// session thread and holds a protected whole-object `&Sess` (a `&self` receiver or `&tr_session` argument) without the lock.
// Thread W is the daemon thread's `tr_torrent::init`, which writes session fields under the session lock. The lock and the
// flags live outside `Sess`, as the production session mutex is reached through the SessionLoops registry. Base cases are
// `#[ignore]` and are expected to fail under Miri; the fix cases model F1 (the write runs on S, marshalled) and F2 (S takes
// the lock before it forms the borrow). See docs/audit/batches/A106/BUG-106-design.md sec. 4.
// Run: native (`cargo test -p libtransmission --lib bug106_model`), and under Miri SB and TB in the container
// (`MIRI_ONLY=bug106 scripts/miri.sh tests::bug106_model`, again with MIRI_TREE=1; the base cases with `--ignored`).
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

struct Sess {
    settings: u64,
    groups: Vec<u32>,
    count: usize,
}

#[derive(Clone, Copy)]
struct SendPtr(*mut Sess);
// SAFETY: model only: the pointer goes to the threads of one test, which join before the `Sess` is freed; each access is a
// field place or a borrow whose overlap is the object of the test.
unsafe impl Send for SendPtr {}

fn new_sess() -> SendPtr {
    SendPtr(Box::into_raw(Box::new(Sess { settings: 0, groups: Vec::new(), count: 0 })))
}

fn free_sess(p: SendPtr) {
    // SAFETY: p came from Box::into_raw in new_sess, and every thread that used it has joined.
    drop(unsafe { Box::from_raw(p.0) });
}

fn wait_for(flag: &AtomicBool, order: Ordering) {
    while !flag.load(order) {
        std::thread::yield_now();
    }
}

// W's write: `groups.push` and `count += 1` by field place, under the lock (W1/W3 of the design note).
fn write_fields(p: SendPtr, lock: &Mutex<()>) {
    let _g = lock.lock().unwrap();
    // SAFETY: p is live until free_sess; field-place writes under the lock, as addTorrent / getBandwidthGroup.
    unsafe {
        (*p.0).groups.push(9);
        (*p.0).count += 1;
    }
}

type Job = Box<dyn FnOnce() + Send>;

// S's reader: a protected whole-object `&Sess`; it stays inside until W is active (W has written, or W has handed its write
// to S), so the overlap is forced in the base form.
fn s_reader(s: &Sess, w_active: &AtomicBool) -> u64 {
    wait_for(w_active, Ordering::SeqCst);
    s.settings
}

// One schedule, two writer forms. `marshal == false`: the base (W writes itself, under the lock). `marshal == true`: F1 (W
// sends the write to S and waits; S runs it after its borrow has ended, as SessionLoops::run does).
fn run_m5(marshal: bool) {
    let p = new_sess();
    let lock = Arc::new(Mutex::new(()));
    let w_active = Arc::new(AtomicBool::new(false));
    let (job_tx, job_rx) = mpsc::channel::<Job>();
    let (done_tx, done_rx) = mpsc::channel::<()>();
    let w = {
        let (lock, w_active) = (lock.clone(), w_active.clone());
        std::thread::spawn(move || {
            let p = p;
            if marshal {
                let lock2 = lock.clone();
                job_tx
                    .send(Box::new(move || {
                        write_fields(p, &lock2);
                        let _ = done_tx.send(());
                    }))
                    .unwrap();
                w_active.store(true, Ordering::SeqCst);
                done_rx.recv().unwrap();
            } else {
                drop(job_tx);
                write_fields(p, &lock);
                w_active.store(true, Ordering::SeqCst);
            }
        })
    };
    // SAFETY: p is live until free_sess; this whole-object shared borrow next to W's write is what is under test.
    let v = s_reader(unsafe { &*p.0 }, &w_active);
    // S's event loop: run what was queued to it (F1); nothing in the base form.
    for job in job_rx.iter() {
        job();
    }
    w.join().unwrap();
    assert_eq!(0, v);
    // SAFETY: p is live; every other thread has joined.
    assert_eq!(vec![9], unsafe { (*p.0).groups.clone() });
    free_sess(p);
}

// Base (M5): expected Miri SB "protected ... SharedReadOnly" UB and TB "write access ... forbidden" UB at write_fields.
#[test]
#[ignore = "BUG-106 base: a protected `&Sess` on S next to W's locked field write; Miri reports UB by design (run with --ignored)"]
fn b106_m5_base_direct_write() {
    run_m5(false);
}

// F1: W's write runs on S after S's borrow has ended; clean under SB and TB.
#[test]
fn b106_f1_marshalled_write() {
    run_m5(true);
}

// F2: S takes the lock before it forms the borrow (`tr_session::unique_lock(session)` then `(*session).allowsUTP()`); W blocks
// on the lock and writes only after S has dropped the guard, when the borrow is dead. Clean under SB and TB.
#[test]
fn b106_f2_lock_first() {
    let p = new_sess();
    let lock = Arc::new(Mutex::new(()));
    let inside = Arc::new(AtomicBool::new(false));
    let trying = Arc::new(AtomicBool::new(false));
    let w = {
        let (lock, inside, trying) = (lock.clone(), inside.clone(), trying.clone());
        std::thread::spawn(move || {
            let p = p;
            wait_for(&inside, Ordering::SeqCst);
            trying.store(true, Ordering::SeqCst);
            write_fields(p, &lock);
        })
    };
    let v = {
        let _g = lock.lock().unwrap();
        inside.store(true, Ordering::SeqCst);
        // SAFETY: p is live until free_sess; the lock is held, so W cannot write until this borrow has ended.
        s_reader(unsafe { &*p.0 }, &trying)
    };
    w.join().unwrap();
    assert_eq!(0, v);
    // SAFETY: p is live; W has joined.
    assert_eq!(1, unsafe { (*p.0).count });
    free_sess(p);
}

// The byte-level race (B1-B5): S reads `count` (standing for the table's length) by raw field place, no lock and no reference,
// after a Relaxed flag (no happens-before); W writes it under the lock. `marshal`: F1, the write runs on S after the read.
fn run_race(marshal: bool) -> usize {
    let p = new_sess();
    let lock = Arc::new(Mutex::new(()));
    let w_active = Arc::new(AtomicBool::new(false));
    let (job_tx, job_rx) = mpsc::channel::<Job>();
    let w = {
        let (lock, w_active) = (lock.clone(), w_active.clone());
        std::thread::spawn(move || {
            let p = p;
            if marshal {
                let lock2 = lock.clone();
                job_tx.send(Box::new(move || write_fields(p, &lock2))).unwrap();
            } else {
                drop(job_tx);
                write_fields(p, &lock);
            }
            w_active.store(true, Ordering::Relaxed);
        })
    };
    wait_for(&w_active, Ordering::Relaxed);
    // SAFETY: p is live until free_sess; a raw field-place read with no reference, as the unlocked table reads of S.
    let n = unsafe { std::ptr::addr_of!((*p.0).count).read() };
    for job in job_rx.iter() {
        job();
    }
    w.join().unwrap();
    free_sess(p);
    n
}

// Base: expected Miri "Data race detected" (SB and TB alike) at the read of `count`.
#[test]
#[ignore = "BUG-106 base: S's unlocked raw read of a field W writes under the lock; Miri reports a data race by design (run with --ignored)"]
fn b106_race_base_direct_write() {
    assert_eq!(1, run_race(false));
}

// F1: the write is S's own, after the read; clean.
#[test]
fn b106_race_f1_marshalled_write() {
    assert_eq!(0, run_race(true));
}
