// BUG-100 / BUG-101 / BUG-102 reduced Miri model as crate tests (cell A106; not translated from upstream; no line format,
// no ledger row). The model is docs/audit/batches/A106/BUG-100-miri-model.rs (designs 106-D100, 107-D102); its header
// gives each case's expected result under Stacked Borrows and Tree Borrows. The cases below are that file's code
// unchanged except: `main` is dropped, each case is a `#[test]` calling `run_case` (review RD100 (5)), and each
// `unsafe fn` has a SAFETY line stating its caller contract (scripts/count-unsafe.sh).
// They run only under Miri (`#[cfg_attr(not(miri), ignore)]`): some cases are the unsound pattern under test (UB under Miri
// SB: close_old, close_new, close_drop_impl, ctor_roundtrip, fa_transmute, late_old; under TB: close_old, ctor_roundtrip,
// late_old) and must not run in a plain or ASan build. Run (dev container):
//   MIRI_ONLY=bug100_miri_model scripts/miri.sh tests::bug100_miri_model                (Stacked Borrows)
//   MIRI_TREE=1 MIRI_ONLY=bug100_miri_model scripts/miri.sh tests::bug100_miri_model    (Tree Borrows)
// An expected FAIL is a Miri "Undefined Behavior" row of that run; logs docs/audit/batches/A106/C100e-miri-*.log.
// Old forms (the pattern the code had before the fix; UB expected where listed above, else clean): close_old
// (drop(Box::from_raw)), close_new (drop_in_place of the whole object), close_drop_impl (drop_in_place on a type with a
// Drop impl), ctor_roundtrip (constructor Box round trip, BUG-101), fa_transmute (F-100a, transmuted `&mut` of the
// mediator field), late_old (BUG-102, late done closure races the field drop). Fixed forms (clean under SB and TB):
// close_fields (BUG-100, the shipped per-field drop), ctor_raw (BUG-101), fa_owned (RW-19c S4, the shipped form) and
// fa_raw (fallback form), late_drained (BUG-102). Per flavour: SB 6 UB (close_old, close_new, close_drop_impl,
// ctor_roundtrip, fa_transmute, late_old) and 5 clean (the fixed forms); TB 3 UB (close_old, ctor_roundtrip,
// late_old) and 8 clean (the five fixed forms plus close_new, close_drop_impl, fa_transmute, which are only SB UB).
// C100e-miri-tb.tsv is a copy of C100e-miri-sb.tsv (its rows are the SB rows); the TB result is the log C100e-miri-tb.log.
#![allow(dead_code, clippy::all)]
use std::alloc::{dealloc, Layout};
use std::ptr::{addr_of, addr_of_mut, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread::JoinHandle;

#[derive(Clone, Copy)]
struct P<T>(*mut T);
// SAFETY: the model passes the address to the second thread, as the port's MediatorRef/SessionPtr do.
unsafe impl<T> Send for P<T> {}

/// tr_session__WebMediator (session.rs:634): holds the session pointer.
struct Med {
    s: *mut S,
}
/// tr_web: its drop starts the shutdown and joins the curl thread (web.rs:802-810).
struct Web {
    go: Arc<AtomicBool>,
    t: Option<JoinHandle<()>>,
}
impl Drop for Web {
    fn drop(&mut self) {
        self.go.store(true, Ordering::Release); // startShutdown(0)
        let _ = self.t.take().unwrap().join();
    }
}
/// tr_session reduced; declaration order = drop order: web_ (3327), web_mediator_ (3328), torrents_ (3331).
struct S {
    web: Option<Box<Web>>,
    med: Med,
    torrents: u64,
}
/// The same object with a Drop impl (what drop_in_place would do if tr_session ever had one).
struct S2 {
    s: S,
}
impl Drop for S2 {
    fn drop(&mut self) {}
}

fn fresh() -> S {
    S {
        web: None,
        med: Med { s: null_mut() },
        torrents: 7,
    }
}

/// The curl thread's last turn after the deadline (web.rs:614 -> 294 `mediator.now()` forms `&web_mediator_` at
/// web.rs:218; `run`/`clamp` read the session through `web_mediator_.session_`, clamp reads `torrents_`).
fn curl(m: P<Med>, go: Arc<AtomicBool>) {
    while !go.load(Ordering::Acquire) {
        std::thread::yield_now();
    }
    // SAFETY: the model's claim under test: the object is live until the join that follows this read.
    unsafe {
        let med: &Med = &*m.0;
        assert_eq!(std::ptr::read(addr_of!((*med.s).torrents)), 7);
    }
}

/// The constructor's web part: web_mediator_ = WebMediator{this} (session.rs:8087), web_ = tr_web::create(...) (8088).
/// The mediator pointer is the raw field place (addr_of_mut!); the port's transmuted `&mut` (web.rs:733) is a Unique
/// tag and fails close_old the same way (see sec. 7, F-100a).
// SAFETY: (caller contract) s is a live, unshared S from Box::into_raw
unsafe fn build(s: *mut S) {
    // SAFETY: s is live and not yet shared.
    unsafe {
        (*s).med = Med { s };
        let m = P(addr_of_mut!((*s).med));
        let go = Arc::new(AtomicBool::new(false));
        let g = go.clone();
        let t = std::thread::spawn(move || curl(m, g));
        (*s).web = Some(Box::new(Web { go, t: Some(t) }));
    }
}

/// A session timer started by the constructor (session.rs:8111-8115): it holds `this` and writes a session field.
fn timer(p: P<S>, go: Arc<AtomicBool>) {
    while !go.load(Ordering::Acquire) {
        std::thread::yield_now();
    }
    // SAFETY: the model's claim under test: `this` stays a valid pointer to the live session.
    unsafe { (*p.0).torrents += 1 };
}

/// F-100a: how the curl thread reaches the mediator.
#[derive(PartialEq)]
enum MedForm {
    /// today: `tr_web::create(&mut (*this).web_mediator_)` (session.rs:8150) + transmute to a raw pointer (web.rs:733)
    Transmute,
    /// RW-19c S4: the web owns a boxed mediator value holding the raw `this` (T0)
    Owned,
    /// fallback: `addr_of_mut!((*this).web_mediator_)` (T0)
    Raw,
}

/// The constructor's web part in one of the three forms; returns the owned mediator's Box (Owned) to free after the join.
// SAFETY: (caller contract) s is a live, unshared S from Box::into_raw
unsafe fn build_form(s: *mut S, form: MedForm) -> *mut Med {
    // SAFETY: s is live and not yet shared.
    unsafe {
        (*s).med = Med { s };
        let (m, owned) = match form {
            MedForm::Transmute => {
                let r: &mut Med = &mut (*s).med;
                (P(std::mem::transmute::<&mut Med, *mut Med>(r)), null_mut())
            }
            MedForm::Owned => {
                let b = Box::into_raw(Box::new(Med { s }));
                (P(b), b)
            }
            MedForm::Raw => (P(addr_of_mut!((*s).med)), null_mut()),
        };
        let go = Arc::new(AtomicBool::new(false));
        let g = go.clone();
        let t = std::thread::spawn(move || curl(m, g));
        (*s).web = Some(Box::new(Web { go, t: Some(t) }));
        // a whole-object shared read through the session pointer after the curl thread exists (timerMaker() at
        // session.rs:8162, configDirLockStatus() at 8196, any `&self` method later)
        let whole: &S = &*s;
        std::hint::black_box(whole.torrents);
        owned
    }
}

/// BUG-102: the session with the field a late done closure writes (blocklists_, session.rs:3346, written at 7253).
struct S3 {
    web: Option<Box<Web3>>,
    blocklists: Vec<u8>,
    post: Option<mpsc::Sender<Job>>,
    session_thread: Option<JoinHandle<()>>,
}
type Job = Box<dyn FnOnce() + Send>;
/// tr_web whose curl thread, on its last turn, posts one done closure to the session thread (web.rs:561 -> session.rs:4074).
struct Web3 {
    go: Arc<AtomicBool>,
    t: Option<JoinHandle<()>>,
}
impl Drop for Web3 {
    fn drop(&mut self) {
        self.go.store(true, Ordering::Release); // startShutdown(0)
        let _ = self.t.take().unwrap().join();
    }
}

/// The session loop: runs posted jobs in FIFO order until every sender is gone (session_thread.rs:650-657).
fn session_loop(rx: mpsc::Receiver<Job>) {
    while let Ok(job) = rx.recv() {
        job();
    }
}

/// Builds S3: the session thread, then the web whose curl thread posts the blocklist done closure at shutdown.
// SAFETY: (caller contract) the caller frees the returned S3 with drop3_fields
unsafe fn build3() -> *mut S3 {
    let s = Box::into_raw(Box::new(S3 {
        web: None,
        blocklists: vec![0; 4],
        post: None,
        session_thread: None,
    }));
    let (tx, rx) = mpsc::channel::<Job>();
    // SAFETY: s is live and not yet shared.
    unsafe {
        (*s).session_thread = Some(std::thread::spawn(move || session_loop(rx)));
        let go = Arc::new(AtomicBool::new(false));
        let g = go.clone();
        let curl_tx = tx.clone();
        let p = P(s);
        let t = std::thread::spawn(move || {
            while !g.load(Ordering::Acquire) {
                std::thread::yield_now();
            }
            // onBlocklistFetched_owned -> tr_blocklistSetContent writes blocklists_ (rpcimpl.rs:1403, session.rs:7253)
            let late: Job = Box::new(move || {
                let p = p;
                // SAFETY: the model's claim under test: the field is live while the late closure runs.
                unsafe { (*p.0).blocklists.push(1) }
            });
            let _ = curl_tx.send(late);
        });
        (*s).web = Some(Box::new(Web3 { go, t: Some(t) }));
        (*s).post = Some(tx);
    }
    s
}

/// The closer's per-field drops of S3 in declaration order, then the dealloc (BUG-100's form).
// SAFETY: (caller contract) s is the live S3 of build3, freed once here
unsafe fn drop3_fields(s: *mut S3) {
    // SAFETY: s is the live session; each field is dropped once; the session thread is joined by the last field.
    unsafe {
        std::ptr::drop_in_place(addr_of_mut!((*s).web));
        std::ptr::drop_in_place(addr_of_mut!((*s).blocklists));
        std::ptr::drop_in_place(addr_of_mut!((*s).post)); // the last sender: the loop ends
        if let Some(t) = (*s).session_thread.take() {
            t.join().unwrap();
        }
        std::ptr::drop_in_place(addr_of_mut!((*s).session_thread));
        dealloc(s.cast::<u8>(), Layout::new::<S3>());
    }
}

fn run_case(case: &str) {
    // SAFETY: each case is the pointer pattern under test; see the header.
    unsafe {
        match case {
            "fa_transmute" | "fa_owned" | "fa_raw" => {
                let form = match case {
                    "fa_transmute" => MedForm::Transmute,
                    "fa_owned" => MedForm::Owned,
                    _ => MedForm::Raw,
                };
                let s = Box::into_raw(Box::new(fresh()));
                let owned = build_form(s, form);
                // close in BUG-100's form; the curl read happens inside web's drop (before the join)
                std::ptr::drop_in_place(addr_of_mut!((*s).web));
                if !owned.is_null() {
                    drop(Box::from_raw(owned)); // tr_web drops its mediator after the join
                }
                std::ptr::drop_in_place(addr_of_mut!((*s).med));
                // The model drops every field uniformly on purpose; a Copy field's drop is a no-op by design (BUG-100).
                #[allow(dropping_copy_types)]
                std::ptr::drop_in_place(addr_of_mut!((*s).torrents));
                dealloc(s.cast::<u8>(), Layout::new::<S>());
            }
            "late_old" => {
                let s = build3();
                // closeImplPart2 has set the promise; the closer drops the members while the session thread runs the
                // done closure the curl thread posted during web's drop
                drop3_fields(s);
            }
            "late_drained" => {
                let s = build3();
                let (ptx, prx) = mpsc::channel::<()>();
                let p = P(s);
                let post = (*s).post.clone().unwrap();
                // closeImplPart2's tail on the session thread: drop web_ (joins curl, which queues the late closure),
                // then queue the promise behind it
                let part2: Job = Box::new(move || {
                    let p = p;
                    // SAFETY: on the session thread, the only thread that touches the session now
                    drop(unsafe { (*p.0).web.take() });
                    let _ = post.send(Box::new(move || {
                        let _ = ptx.send(());
                    }));
                });
                (*s).post.as_ref().unwrap().send(part2).unwrap();
                prx.recv().unwrap(); // closed_future.wait()
                drop3_fields(s);
            }
            "close_old" => {
                let s = Box::into_raw(Box::new(fresh()));
                build(s);
                drop(Box::from_raw(s)); // session.rs:6503
            }
            "close_new" => {
                let s = Box::into_raw(Box::new(fresh()));
                build(s);
                std::ptr::drop_in_place(s);
                dealloc(s.cast::<u8>(), Layout::new::<S>());
            }
            "close_fields" => {
                let s = Box::into_raw(Box::new(fresh()));
                build(s);
                std::ptr::drop_in_place(addr_of_mut!((*s).web));
                std::ptr::drop_in_place(addr_of_mut!((*s).med));
                // The model drops every field uniformly on purpose; a Copy field's drop is a no-op by design (BUG-100).
                #[allow(dropping_copy_types)]
                std::ptr::drop_in_place(addr_of_mut!((*s).torrents));
                dealloc(s.cast::<u8>(), Layout::new::<S>());
            }
            "close_drop_impl" => {
                let s2 = Box::into_raw(Box::new(S2 { s: fresh() }));
                build(addr_of_mut!((*s2).s));
                std::ptr::drop_in_place(s2);
                dealloc(s2.cast::<u8>(), Layout::new::<S2>());
            }
            "ctor_roundtrip" | "ctor_raw" => {
                let this = Box::into_raw(Box::new(fresh())); // session.rs:8016
                let go = Arc::new(AtomicBool::new(false));
                let g = go.clone();
                let p = P(this);
                let t = std::thread::spawn(move || timer(p, g)); // timers started, 8111-8115
                let session = if case == "ctor_roundtrip" {
                    let b: Box<S> = Box::from_raw(this); // 8143
                    Box::into_raw(b) // 4544
                } else {
                    this
                };
                go.store(true, Ordering::Release); // a timer fires on the loop thread
                t.join().unwrap();
                assert_eq!((*session).torrents, 8); // any later API call through tr_sessionInit's pointer
                drop(Box::from_raw(session)); // single-threaded here: the timer thread is joined
            }
            _ => panic!("unknown case {case:?}"),
        }
    }
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn close_old() {
    run_case("close_old");
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn close_new() {
    run_case("close_new");
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn close_fields() {
    run_case("close_fields");
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn close_drop_impl() {
    run_case("close_drop_impl");
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn ctor_roundtrip() {
    run_case("ctor_roundtrip");
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn ctor_raw() {
    run_case("ctor_raw");
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn fa_transmute() {
    run_case("fa_transmute");
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn fa_owned() {
    run_case("fa_owned");
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn fa_raw() {
    run_case("fa_raw");
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn late_old() {
    run_case("late_old");
}

#[test]
#[cfg_attr(not(miri), ignore = "Miri model case: run by scripts/miri.sh")]
fn late_drained() {
    run_case("late_drained");
}
