// RW-19d Miri models (A106, worker 107-C19d; not translated from upstream, no line format, no ledger row). A reduced model with no
// production code: `Sess` stands for tr_session, thread C for the curl thread's `clamp` (the session lock, then a shared field-place
// read of `torrents`), thread S for the session thread entering the function under test. The lock lives outside `Sess`, as the
// production session mutex is a heap `Arc` reached through the SessionLoops registry (clamp reads no session byte to lock), and the
// `inside` / `read_done` flags are outside `Sess` too. S sets `inside`, then (where the form allows) waits until C has read, so the
// overlap is forced and the result does not depend on the schedule. The models show the aliasing rule only; that production reaches
// the overlap is reasoning (RW-19d-reach.md sec. 2-3).
// Run: native (`cargo test -p libtransmission --lib rw19d_model`), and under Miri SB and TB in the container
// (`MIRI_ONLY=rw19d scripts/miri.sh tests::rw19d_model`, again with MIRI_TREE=1; M1 and M5 with `--ignored`).
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

struct Sess {
    torrents: Vec<u32>,
    settings: u64,
    groups: Vec<u32>,
    timer: Option<Box<u32>>,
}

#[derive(Clone, Copy)]
struct SendPtr(*mut Sess);
// SAFETY: model only: the pointer goes to the threads of one test, which join before the `Sess` is freed; each access is a field
// place or a borrow whose overlap is the object of the test.
unsafe impl Send for SendPtr {}

struct Flags {
    lock: Arc<Mutex<()>>,
    inside: Arc<AtomicBool>,
    read_done: Arc<AtomicBool>,
}

fn flags() -> Flags {
    Flags {
        lock: Arc::new(Mutex::new(())),
        inside: Arc::new(AtomicBool::new(false)),
        read_done: Arc::new(AtomicBool::new(false)),
    }
}

fn new_sess() -> SendPtr {
    SendPtr(Box::into_raw(Box::new(Sess {
        torrents: vec![1, 2, 3],
        settings: 0,
        groups: Vec::new(),
        timer: Some(Box::new(0)),
    })))
}

fn free_sess(p: SendPtr) {
    // SAFETY: p came from Box::into_raw in new_sess, and every thread that used it has joined.
    drop(unsafe { Box::from_raw(p.0) });
}

fn wait_for(flag: &AtomicBool) {
    while !flag.load(Ordering::SeqCst) {
        std::thread::yield_now();
    }
}

// Thread C (clamp): waits until S is inside, takes the lock, reads `torrents` by shared field place, then says so.
fn spawn_clamp(p: SendPtr, f: &Flags) -> JoinHandle<usize> {
    let (lock, inside, read_done) = (f.lock.clone(), f.inside.clone(), f.read_done.clone());
    std::thread::spawn(move || {
        let p = p;
        wait_for(&inside);
        let _g = lock.lock().unwrap();
        // SAFETY: p is live until this thread joins; a shared field place under the lock, as clamp's read of torrents_.
        let n = unsafe { (&(*p.0).torrents).len() };
        read_done.store(true, Ordering::SeqCst);
        n
    })
}

// M1 (base form, `#[ignore]`): S holds a whole-object `&mut Sess` without the lock while C reads `torrents` under it. Expected under
// Miri SB: UB (a foreign read of a protected Unique). Run with `--ignored`; the log is the "before" evidence.
fn m1_f(s: &mut Sess, f: &Flags) -> u64 {
    f.inside.store(true, Ordering::SeqCst);
    wait_for(&f.read_done);
    s.settings += 1;
    s.settings
}

#[test]
#[ignore = "RW-19d M1: the base form; Miri SB reports UB by design (run with --ignored)"]
fn m1_whole_mut_unlocked_vs_locked_read() {
    let p = new_sess();
    let f = flags();
    let c = spawn_clamp(p, &f);
    // SAFETY: p is live until free_sess; this whole-object `&mut` overlapping C's read is the base form under test.
    let v = m1_f(unsafe { &mut *p.0 }, &f);
    assert_eq!(3, c.join().unwrap());
    assert_eq!(1, v);
    free_sess(p);
}

// M2: S holds a whole-object `&Sess` without the lock (items A, B, D, G, I, tr_sessionGetAllTorrents). Expected clean.
fn m2_f(s: &Sess, f: &Flags) -> u64 {
    f.inside.store(true, Ordering::SeqCst);
    wait_for(&f.read_done);
    s.settings + s.torrents.len() as u64
}

#[test]
fn m2_shared_unlocked_vs_locked_read() {
    let p = new_sess();
    let f = flags();
    let c = spawn_clamp(p, &f);
    // SAFETY: p is live until free_sess; a shared borrow next to C's shared read.
    let v = m2_f(unsafe { &*p.0 }, &f);
    assert_eq!(3, c.join().unwrap());
    assert_eq!(3, v);
    free_sess(p);
}

// M3: S borrows only the fields it writes, by field place (items C, E, F, H, K): settings, groups and the timer. Expected clean.
fn m3_f(settings: &mut u64, groups: &mut Vec<u32>, timer: Option<&mut Box<u32>>, f: &Flags) -> u64 {
    f.inside.store(true, Ordering::SeqCst);
    wait_for(&f.read_done);
    *settings += 1;
    groups.push(7);
    if let Some(t) = timer {
        **t += 1;
    }
    *settings + groups.len() as u64
}

#[test]
fn m3_field_place_unlocked_vs_locked_read() {
    let p = new_sess();
    let f = flags();
    let c = spawn_clamp(p, &f);
    // SAFETY: p is live until free_sess; three disjoint field places, none of them `torrents`.
    let v = unsafe {
        m3_f(
            &mut (*p.0).settings,
            &mut (*p.0).groups,
            (*p.0).timer.as_mut(),
            &f,
        )
    };
    assert_eq!(3, c.join().unwrap());
    assert_eq!(2, v);
    free_sess(p);
}

// M4: S takes the lock first, then forms the whole-object `&mut Sess` (item J and K); C blocks on the lock until S releases it.
// Expected clean.
fn m4_f(s: &mut Sess) -> u64 {
    s.settings += 1;
    s.settings
}

#[test]
fn m4_lock_first_then_whole_mut() {
    let p = new_sess();
    let f = flags();
    let c = spawn_clamp(p, &f);
    let v = {
        let _g = f.lock.lock().unwrap();
        f.inside.store(true, Ordering::SeqCst);
        // SAFETY: p is live until free_sess; the lock is held, so C cannot read until this `&mut` has ended.
        m4_f(unsafe { &mut *p.0 })
    };
    wait_for(&f.read_done);
    assert_eq!(3, c.join().unwrap());
    assert_eq!(1, v);
    free_sess(p);
}

// M5 (`#[ignore]`, the H residual, Q6): S holds a whole-object `&Sess` (protected) without the lock while another thread writes
// `groups` by field place under the lock (the daemon thread's tr_torrent::init adding a bandwidth group). The design expected SB: UB
// and TB: clean; the review (S1) says TB is not established. What Miri reports is recorded in the unit's record.
fn m5_f(s: &Sess, f: &Flags) -> u64 {
    f.inside.store(true, Ordering::SeqCst);
    wait_for(&f.read_done);
    s.settings
}

#[test]
#[ignore = "RW-19d M5: the H residual (a whole-object shared borrow next to a field write); run with --ignored"]
fn m5_shared_whole_vs_field_write() {
    let p = new_sess();
    let f = flags();
    let (lock, inside, read_done) = (f.lock.clone(), f.inside.clone(), f.read_done.clone());
    let w = std::thread::spawn(move || {
        let p = p;
        wait_for(&inside);
        let _g = lock.lock().unwrap();
        // SAFETY: p is live until this thread joins; a field-place write of `groups` under the lock.
        unsafe { (*p.0).groups.push(9) };
        read_done.store(true, Ordering::SeqCst);
    });
    // SAFETY: p is live until free_sess; this whole-object shared borrow next to W's field write is the residual under test.
    let v = m5_f(unsafe { &*p.0 }, &f);
    w.join().unwrap();
    assert_eq!(0, v);
    free_sess(p);
}
