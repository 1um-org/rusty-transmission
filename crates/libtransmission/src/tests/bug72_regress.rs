// BUG-72 regression test (not translated from upstream; no line format, no ledger row): dropping a webseed takes the
// session lock, so a curl-thread callback that passed the liveness check and is publishing through the webseed's address
// finishes before the object is freed. Without the lock, `Drop` completes while the callback is still inside `publish`
// (use-after-free window, inherited from upstream `~tr_webseed_impl`).
use super::test_fixtures::*;
use crate::peer_common::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::webseed::*;
use crate::*;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

static ENTERED: Mutex<Option<mpsc::Sender<()>>> = Mutex::new(None);
static DROP_DONE: AtomicBool = AtomicBool::new(false);
static DROPPED_DURING_PUBLISH: AtomicBool = AtomicBool::new(false);

fn slow_publish(
    _peer: *mut (dyn tr_peer__virtual + 'static),
    _ev: &tr_peer_event,
    _data: *mut c_void,
) {
    if let Some(tx) = ENTERED.lock().unwrap().take() {
        let _ = tx.send(());
        // the window: the callback is past the liveness check and inside the publish
        std::thread::sleep(Duration::from_millis(400));
        DROPPED_DURING_PUBLISH.store(DROP_DONE.load(SeqCst), SeqCst);
    }
}

TEST_F!(
    SessionTest,
    bug72WebseedDropWaitsForACallbackThatIsPublishing,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        let session = this.session_;
        let tor_addr = tor as usize;
        let (tx, rx) = mpsc::channel::<()>();
        *ENTERED.lock().unwrap() = Some(tx);
        struct SendBox(Box<dyn tr_webseed__virtual>);
        // SAFETY: the box is only moved between threads while nothing else touches it; it is dropped on the session thread
        unsafe impl Send for SendBox {}
        let (made_tx, made_rx) = mpsc::channel::<(SendBox, Box<dyn FnOnce() + Send>)>();
        // SAFETY: session is the live session of the fixture; the recv below waits for the closure
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    let tor = tor_addr as *mut tr_torrent;
                    tr_torrentStart(torr_mut(tor));
                    let (ws, probe) = bug72_create(tor, Some(slow_publish));
                    made_tx.send((SendBox(ws), probe)).unwrap();
                },
                (),
            )
        };
        let (ws, probe) = made_rx.recv_timeout(Duration::from_secs(20)).unwrap();
        let curl = std::thread::spawn(probe);
        rx.recv_timeout(Duration::from_secs(20))
            .expect("callback never reached publish");
        // now the callback is inside publish: drop the webseed on the session thread
        let (done_tx, done_rx) = mpsc::channel::<()>();
        // SAFETY: as above
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    let ws = ws;
                    drop(ws.0);
                    DROP_DONE.store(true, SeqCst);
                    let _ = done_tx.send(());
                },
                (),
            )
        };
        done_rx
            .recv_timeout(Duration::from_secs(20))
            .expect("drop did not finish");
        curl.join().unwrap();
        assert!(
            !DROPPED_DURING_PUBLISH.load(SeqCst),
            "the webseed was freed while a curl callback was still publishing through it"
        );
    }
);

// BUG-94 regression test (A98 S10; not translated from upstream): the curl thread's data callback does not publish
// `ClientGotPieceData` itself (the swarm's handler writes torrent and session counters that the session thread uses
// without the session lock, UB-peer_mgr-001); the event reaches the callback on the session thread. Only
// `ClientGotPieceData` is recorded: the webseed's idle timer may publish other events while the test runs.
static B94_EVENTS: Mutex<Vec<(u8, u32, std::thread::ThreadId)>> = Mutex::new(Vec::new());

fn b94_record(
    _peer: *mut (dyn tr_peer__virtual + 'static),
    ev: &tr_peer_event,
    _data: *mut c_void,
) {
    if ev.r#type == tr_peer_event__Type::ClientGotPieceData {
        B94_EVENTS.lock().unwrap_or_else(|e| e.into_inner()).push((
            ev.r#type.0,
            ev.length,
            std::thread::current().id(),
        ));
    }
}

TEST_F!(
    SessionTest,
    bug94WebseedPieceDataIsPublishedOnTheSessionThread,
    |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        let session = this.session_;
        let tor_addr = tor as usize;
        struct SendBox94(Box<dyn tr_webseed__virtual>);
        // SAFETY: the box is only moved between threads while nothing else touches it; it is dropped on the session thread
        unsafe impl Send for SendBox94 {}
        type Made = (SendBox94, Box<dyn FnOnce() + Send>, std::thread::ThreadId);
        let (made_tx, made_rx) = mpsc::channel::<Made>();
        // SAFETY: session is the live session of the fixture; the recv below waits for the closure
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    let tor = tor_addr as *mut tr_torrent;
                    tr_torrentStart(torr_mut(tor));
                    let (ws, probe) = bug72_create(tor, Some(b94_record));
                    let _ = made_tx.send((SendBox94(ws), probe, std::thread::current().id()));
                },
                (),
            )
        };
        let (ws, probe, session_tid) = made_rx.recv_timeout(Duration::from_secs(20)).unwrap();
        // the curl thread's call: one byte of a live task
        std::thread::spawn(probe).join().unwrap();
        // FIFO behind anything the probe queued: drop the webseed, then snapshot the record
        let (snap_tx, snap_rx) = mpsc::channel::<Vec<(u8, u32, std::thread::ThreadId)>>();
        // SAFETY: as above
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    let ws = ws;
                    drop(ws.0);
                    let _ =
                        snap_tx.send(B94_EVENTS.lock().unwrap_or_else(|e| e.into_inner()).clone());
                },
                (),
            )
        };
        let ev = snap_rx.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!(
            ev,
            vec![(tr_peer_event__Type::ClientGotPieceData.0, 1, session_tid)],
            "exactly one ClientGotPieceData, of 1 byte, published on the session thread"
        );
    }
);
