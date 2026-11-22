// RW-10 golden tests of the webseed: pinned on the 1:1 webseed.rs before its rewrite, unchanged after it.
// A real session and torrent (zero-filled files, 32768-byte pieces, 16384-byte blocks, three files of 1048576, 4096 and
// 512 bytes) and a local HTTP server that answers the Range requests of the webseed with zeros.
use super::test_fixtures::*;
use crate::peer_common::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::utils::tr_time_msec;
use crate::webseed::*;
use crate::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ev {
    Sent { begin: u32, len: u32 },
    Piece(u32),
    Block(u32),
    Rej(u32),
    Other(u8),
}

static EVENTS: Mutex<Option<HashMap<usize, Vec<Ev>>>> = Mutex::new(None);

fn record(peer: *mut (dyn tr_peer__virtual + 'static), ev: &tr_peer_event, data: *mut c_void) {
    let _ = peer;
    let e = match ev.r#type {
        t if t == tr_peer_event__Type::ClientSentRequest => Ev::Sent {
            begin: ev.pieceIndex,
            len: ev.length,
        },
        t if t == tr_peer_event__Type::ClientGotPieceData => Ev::Piece(ev.length),
        t if t == tr_peer_event__Type::ClientGotBlock => {
            Ev::Block(ev.pieceIndex * 2 + ev.offset / 16384)
        }
        t if t == tr_peer_event__Type::ClientGotRej => {
            Ev::Rej(ev.pieceIndex * 2 + ev.offset / 16384)
        }
        t => Ev::Other(t.0),
    };
    EVENTS
        .lock()
        .unwrap()
        .get_or_insert_with(HashMap::new)
        .entry(data as usize)
        .or_default()
        .push(e);
}
fn events(id: usize) -> Vec<Ev> {
    EVENTS
        .lock()
        .unwrap()
        .as_ref()
        .and_then(|m| m.get(&id))
        .cloned()
        .unwrap_or_default()
}
fn wait_for_events(id: usize, pred: impl Fn(&[Ev]) -> bool) -> Vec<Ev> {
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let e = events(id);
        if pred(&e) || Instant::now() > end {
            return e;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

thread_local! { static WS: RefCell<Option<Box<dyn tr_webseed__virtual>>> = const { RefCell::new(None) }; }

fn on_session<T: Send + 'static>(
    session: *mut tr_session,
    f: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (tx, rx) = mpsc::channel::<T>();
    // SAFETY: session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(20))
        .expect("session thread did not run the closure")
}

// BUG-81: releases the parked webseed on the session thread when the test ends, also when an assert unwinds first.
// A test creates it right after `start_webseed` (or the inline `WS` store), so it drops before the fixture closes the
// session. It must not panic: it may run during an unwind.
struct WsGuard(*mut tr_session);
impl Drop for WsGuard {
    fn drop(&mut self) {
        let (tx, rx) = mpsc::channel::<()>();
        // SAFETY: the session is the live session of the fixture, which outlives this guard; the call waits on rx below.
        unsafe {
            tr_session::run_in_session_thread(
                self.0,
                move || {
                    WS.with(|w| *w.borrow_mut() = None);
                    let _ = tx.send(());
                },
                (),
            )
        };
        let _ = rx.recv_timeout(Duration::from_secs(20));
    }
}

struct Srv {
    port: u16,
    ranges: Arc<Mutex<Vec<(String, String)>>>,
    gate: Arc<AtomicUsize>,
}
// `mode`: 0 = 206 with zeros, 1 = 200 (a range request answered in full), 2 = 206 held until `gate` is 1
fn serve(mode: usize) -> Srv {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let ranges = Arc::new(Mutex::new(Vec::new()));
    let gate = Arc::new(AtomicUsize::new(0));
    let (r2, g2) = (ranges.clone(), gate.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            let (r3, g3) = (r2.clone(), g2.clone());
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let mut tmp = [0u8; 4096];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match s.read(&mut tmp) {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    }
                }
                let head = String::from_utf8_lossy(&buf).to_string();
                let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
                let range = head
                    .lines()
                    .find_map(|l| {
                        l.strip_prefix("Range: bytes=")
                            .or_else(|| l.strip_prefix("range: bytes="))
                    })
                    .unwrap_or("0-0")
                    .trim()
                    .to_string();
                r3.lock().unwrap().push((path, range.clone()));
                if mode == 2 {
                    while g3.load(SeqCst) == 0 {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
                let (a, b) = range.split_once('-').unwrap();
                let len = b.parse::<usize>().unwrap() - a.parse::<usize>().unwrap() + 1;
                let status = if mode == 1 {
                    "200 OK"
                } else {
                    "206 Partial Content"
                };
                let _ = s.write_all(
                    format!(
                        "HTTP/1.1 {status}\r\nContent-Length: {len}\r\nConnection: close\r\n\r\n"
                    )
                    .as_bytes(),
                );
                let _ = s.write_all(&vec![0u8; len]);
            });
        }
    });
    Srv { port, ranges, gate }
}

fn start_webseed(
    this: &mut SessionTest,
    srv: &Srv,
    id: usize,
    spans: Vec<(u32, u32)>,
) -> (*mut tr_torrent, usize) {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    let session = this.session_;
    let tor_addr = tor as usize;
    let url = format!("http://127.0.0.1:{}/", srv.port).into_bytes();
    on_session(session, move || {
        let tor = tor_addr as *mut tr_torrent;
        // SAFETY: tor is the live fixture torrent with no reference to it live (the fn's contract)
        unsafe { tr_torrentStart(tor) };
        let mut ws = tr_webseed::create(tor, &url, Some(record), id as *mut c_void).unwrap();
        let spans: Vec<tr_block_span_t> = spans
            .iter()
            .map(|&(begin, end)| tr_block_span_t { begin, end })
            .collect();
        tr_peer__virtual::request_blocks(&mut *ws, &spans);
        WS.with(|w| *w.borrow_mut() = Some(ws));
    });
    (tor, id)
}

TEST_F!(
    SessionTest,
    rw10WebseedFetchesBlocksAndCountsThroughput,
    |this| {
        let srv = serve(0);
        let (_tor, id) = start_webseed(this, &srv, 1001, vec![(0, 2)]);
        let _ws_guard = WsGuard(this.session_);
        let ev = wait_for_events(id, |e| {
            e.iter().filter(|x| matches!(x, Ev::Block(_))).count() >= 2
        });
        assert_eq!(
            ev[0],
            Ev::Sent {
                begin: 0,
                len: 32768
            }
            .clone(),
            "{ev:?}"
        );
        let total: u32 = ev
            .iter()
            .map(|e| if let Ev::Piece(n) = e { *n } else { 0 })
            .sum();
        assert_eq!(total, 32768, "{ev:?}");
        assert_eq!(
            ev.iter().filter(|e| **e == Ev::Block(0)).count(),
            1,
            "{ev:?}"
        );
        assert_eq!(
            ev.iter().filter(|e| **e == Ev::Block(1)).count(),
            1,
            "{ev:?}"
        );
        assert!(
            !ev.iter().any(|e| matches!(e, Ev::Rej(_) | Ev::Other(_))),
            "{ev:?}"
        );
        {
            let r = srv.ranges.lock().unwrap();
            assert_eq!(r.len(), 1);
            assert!(
                r[0].0.ends_with("/files-filled-with-zeroes/1048576"),
                "{:?}",
                r[0]
            );
            assert_eq!(r[0].1, "0-32767");
        }
        let session = this.session_;
        on_session(session, || {
            WS.with(|w| {
                let w = w.borrow();
                let ws = w.as_ref().unwrap();
                // all blocks arrived: no request is active any more, and the transfer fed the download rate
                assert_eq!(ws.active_req_count(TR_CLIENT_TO_PEER), 0);
                assert!(ws.get_piece_speed(tr_time_msec(), TR_DOWN).base_quantity() > 0);
                assert!(!ws.get_view().is_downloading);
            });
            WS.with(|w| *w.borrow_mut() = None);
        });
    }
);

TEST_F!(
    SessionTest,
    rw10WebseedTaskSpansFilesAndJoinsTheLastBlock,
    |this| {
        let srv = serve(0);
        // blocks 63..65: the tail of file 0, then files 1 and 2, whose 4096 + 512 bytes make up the last block
        let (_tor, id) = start_webseed(this, &srv, 1002, vec![(63, 65)]);
        let _ws_guard = WsGuard(this.session_);
        let ev = wait_for_events(id, |e| {
            e.iter().filter(|x| matches!(x, Ev::Block(_))).count() >= 2
        });
        assert_eq!(
            ev[0],
            Ev::Sent {
                begin: 31,
                len: 32768
            },
            "{ev:?}"
        );
        let total: u32 = ev
            .iter()
            .map(|e| if let Ev::Piece(n) = e { *n } else { 0 })
            .sum();
        assert_eq!(total, 16384 + 4096 + 512, "{ev:?}");
        assert!(
            ev.contains(&Ev::Block(63)) && ev.contains(&Ev::Block(64)),
            "{ev:?}"
        );
        let r: Vec<String> = srv
            .ranges
            .lock()
            .unwrap()
            .iter()
            .map(|(p, r)| format!("{} {r}", p.rsplit('/').next().unwrap()))
            .collect();
        let mut sorted = r.clone();
        sorted.sort();
        assert_eq!(
            sorted,
            vec!["1048576 1032192-1048575", "4096 0-4095", "512 0-511"],
            "{r:?}"
        );
        let session = this.session_;
        on_session(session, || WS.with(|w| *w.borrow_mut() = None));
    }
);

TEST_F!(
    SessionTest,
    rw10WebseedRejectionPublishesEveryBlockOfTheTask,
    |this| {
        let srv = serve(1);
        let (_tor, id) = start_webseed(this, &srv, 1003, vec![(0, 2)]);
        let _ws_guard = WsGuard(this.session_);
        let ev = wait_for_events(id, |e| {
            e.iter().filter(|x| matches!(x, Ev::Rej(_))).count() >= 2
        });
        assert_eq!(
            ev[0],
            Ev::Sent {
                begin: 0,
                len: 32768
            },
            "{ev:?}"
        );
        assert_eq!(ev.iter().filter(|e| **e == Ev::Rej(0)).count(), 1, "{ev:?}");
        assert_eq!(ev.iter().filter(|e| **e == Ev::Rej(1)).count(), 1, "{ev:?}");
        assert!(!ev.iter().any(|e| matches!(e, Ev::Block(_))), "{ev:?}");
        let session = this.session_;
        on_session(session, || {
            WS.with(|w| {
                let w = w.borrow();
                assert_eq!(w.as_ref().unwrap().active_req_count(TR_CLIENT_TO_PEER), 0);
            });
            WS.with(|w| *w.borrow_mut() = None);
        });
    }
);

TEST_F!(
    SessionTest,
    rw10WebseedBanWhileATaskRunsDropsItsLateAnswer,
    |this| {
        let srv = serve(2);
        let (_tor, id) = start_webseed(this, &srv, 1004, vec![(0, 2)]);
        let _ws_guard = WsGuard(this.session_);
        let end = Instant::now() + Duration::from_secs(20);
        while srv.ranges.lock().unwrap().is_empty() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(10));
        }
        let session = this.session_;
        on_session(session, || {
            WS.with(|w| w.borrow_mut().as_mut().unwrap().ban())
        });
        srv.gate.store(1, SeqCst);
        std::thread::sleep(Duration::from_millis(700));
        on_session(session, || ());
        let ev = events(id);
        assert_eq!(
            ev,
            vec![Ev::Sent {
                begin: 0,
                len: 32768
            }],
            "no data, block or rejection event after the ban: {ev:?}"
        );
        on_session(session, || WS.with(|w| *w.borrow_mut() = None));
    }
);

TEST_F!(SessionTest, rw10WebseedDropWhileATaskRunsIsQuiet, |this| {
    let srv = serve(2);
    let (_tor, id) = start_webseed(this, &srv, 1005, vec![(0, 2)]);
    let _ws_guard = WsGuard(this.session_);
    let end = Instant::now() + Duration::from_secs(20);
    while srv.ranges.lock().unwrap().is_empty() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    let session = this.session_;
    on_session(session, || WS.with(|w| *w.borrow_mut() = None));
    srv.gate.store(1, SeqCst);
    std::thread::sleep(Duration::from_millis(700));
    on_session(session, || ());
    let ev = events(id);
    assert_eq!(
        ev,
        vec![Ev::Sent {
            begin: 0,
            len: 32768
        }],
        "{ev:?}"
    );
});

// Review fix-up (B60): `request_blocks` is entered with the peer manager's `&mut self`. A URL that does not parse
// completes the fetch inline, on the session thread; if the fetch ran inside `request_blocks` the completion would take
// a second `&mut` to the webseed. The steps are queued instead, so nothing happens inside the call.
TEST_F!(
    SessionTest,
    rw10WebseedRequestBlocksDefersTheInlineFailureOfABadUrl,
    |this| {
        let id = 1006usize;
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
        let tor_addr = tor as usize;
        let session = this.session_;
        let _ws_guard = WsGuard(session);
        let events_inside = on_session(session, move || {
            let tor = tor_addr as *mut tr_torrent;
            // SAFETY: tor is the live fixture torrent with no reference to it live (the fn's contract)
            unsafe { tr_torrentStart(tor) };
            let mut ws =
                tr_webseed::create(tor, b"not a url", Some(record), id as *mut c_void).unwrap();
            let spans = [tr_block_span_t { begin: 0, end: 2 }];
            tr_peer__virtual::request_blocks(&mut *ws, &spans);
            // still inside the session-thread closure that called request_blocks: nothing has run yet
            let inside = events(id);
            WS.with(|w| *w.borrow_mut() = Some(ws));
            inside
        });
        assert!(
            events_inside.is_empty(),
            "nothing ran inside request_blocks: {events_inside:?}"
        );
        let ev = wait_for_events(id, |e| {
            e.iter().filter(|x| matches!(x, Ev::Rej(_))).count() >= 2
                && e.iter().any(|x| matches!(x, Ev::Sent { .. }))
        });
        // upstream order: SentRequest is published in request_blocks, the failure comes after (BUG-82)
        assert_eq!(
            ev,
            vec![
                Ev::Sent {
                    begin: 0,
                    len: 32768
                },
                Ev::Rej(0),
                Ev::Rej(1)
            ],
            "{ev:?}"
        );
        assert_eq!(ev.iter().filter(|e| **e == Ev::Rej(0)).count(), 1, "{ev:?}");
        assert_eq!(ev.iter().filter(|e| **e == Ev::Rej(1)).count(), 1, "{ev:?}");
        assert!(
            ev.contains(&Ev::Sent {
                begin: 0,
                len: 32768
            }),
            "{ev:?}"
        );
        on_session(session, || {
            WS.with(|w| {
                assert_eq!(
                    w.borrow()
                        .as_ref()
                        .unwrap()
                        .active_req_count(TR_CLIENT_TO_PEER),
                    0
                );
                *w.borrow_mut() = None;
            })
        });
    }
);

// ---- RW-19b S9 goldens (A98): the swarm's own webseed (made by `rebuild_webseeds` through `create_for_swarm`), pinned
// on base 91609e5c before the webseed moved into its own root-cell allocation, unchanged after it. One session-thread
// closure per step returns a snapshot; the asserts run on the test thread.

// A paused single-file torrent `t` (65536 bytes, four pieces of one 16384-byte block) whose `url-list` is the local
// server. `real_hashes`: the piece hashes are those of zero-filled pieces (the server sends zeros), else fake bytes, so
// every piece fails its check.
fn ws_torrent(this: &mut SessionTest, port: u16, real_hashes: bool) -> *mut tr_torrent {
    let mut benc: Vec<u8> =
        b"d4:infod6:lengthi65536e4:name1:t12:piece lengthi16384e6:pieces80:".to_vec();
    if real_hashes {
        let piece = crate::crypto_utils::tr_sha1::digest((vec![0u8; 16384],));
        (0..4).for_each(|_| benc.extend_from_slice(&piece));
    } else {
        benc.extend((0u8..80).map(|i| i.wrapping_mul(7).wrapping_add(1)));
    }
    let url = format!("http://127.0.0.1:{port}/");
    benc.extend_from_slice(format!("e8:url-list{}:{url}e", url.len()).as_bytes());
    let mut ctor = tr_ctorNew(this.session());
    let mut error = crate::error::tr_error::new();
    assert!(
        tr_ctorSetMetainfo(
            &mut ctor,
            benc.as_ptr() as *const std::ffi::c_char,
            benc.len(),
            Some(&mut error)
        ),
        "metainfo rejected"
    );
    tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
    let tor: *mut tr_torrent = tr_torrentNew(Some(&mut ctor), None);
    tr_ctorFree(ctor);
    assert!(!tor.is_null(), "torrent not created");
    assert_eq!(torr(tor).webseed_count(), 1);
    tor
}

fn ws_start(session: *mut tr_session, tor: *mut tr_torrent) {
    let addr = tor as usize;
    on_session(session, move || {
        // SAFETY: addr is the live test torrent (owned by the session); no reference to it is live across the call
        unsafe { tr_torrentStart(addr as *mut tr_torrent) }
    });
}

/// (has every piece, the swarm's webseed 0 reports a running task)
fn ws_snapshot(session: *mut tr_session, tor: *mut tr_torrent) -> (bool, bool) {
    let addr = tor as usize;
    on_session(session, move || {
        let tor = torr(addr as *const tr_torrent);
        (
            tor.has_all(),
            crate::peer_mgr::tr_peerMgrWebseed(tor, 0).is_downloading,
        )
    })
}

// The swarm's webseed downloads the whole torrent: on_idle -> wishlist -> fetch -> on_block -> GotBlock through
// `tr_swarm::peer_callback_webseed`, the GotBlock arm writing the webseed's peer state through the published address.
TEST_F!(
    SessionTest,
    rw19b_s9_swarm_webseed_downloads_the_torrent,
    |this| {
        let srv = serve(0);
        let tor = ws_torrent(this, srv.port, true);
        let session = this.session_;
        ws_start(session, tor);
        let end = Instant::now() + Duration::from_secs(30);
        let mut snap = ws_snapshot(session, tor);
        while !snap.0 && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(100));
            snap = ws_snapshot(session, tor);
        }
        let ranges = srv.ranges.lock().unwrap().len();
        assert_eq!(
            (snap.0, ranges >= 1, !snap.1),
            (true, true, true),
            "(done, ranges {ranges} >= 1, not downloading)"
        );
    }
);

// Every piece fails its hash: `on_got_bad_piece` strikes the webseed (its `blame`, set by GotBlock through the published
// address, names the piece) through the swarm's Box; the fifth strike bans it and its requests stop. Each round is one
// range (the four blocks make one span and one task): round 1 gives four strikes, the trailing Step::Idle starts round 2,
// whose first bad piece is strike five. The count is stable at 2. The kill under "ban does not set is_banned_" relies on
// Step::Idle following the Block steps (webseed.rs `partial_data_fetched`, `use_fetched_blocks`): with the timer stopped,
// only that Idle drives the loop.
TEST_F!(
    SessionTest,
    rw19b_s9_swarm_webseed_banned_after_bad_pieces,
    |this| {
        let srv = serve(0);
        let tor = ws_torrent(this, srv.port, false);
        let session = this.session_;
        ws_start(session, tor);
        let end = Instant::now() + Duration::from_secs(60);
        let mut last = srv.ranges.lock().unwrap().len();
        let mut since = Instant::now();
        let mut stable = false;
        while Instant::now() < end {
            std::thread::sleep(Duration::from_millis(250));
            let n = srv.ranges.lock().unwrap().len();
            if n != last {
                last = n;
                since = Instant::now();
            } else if n > 0 && since.elapsed() >= Duration::from_secs(7) {
                stable = true;
                break;
            }
        }
        let snap = ws_snapshot(session, tor);
        assert_eq!(
            (last, stable, !snap.1),
            (2, true, true),
            "(ranges, stable for 7 s, not downloading)"
        );
    }
);

// ---- RW-19b S9 Miri check MS9a (no session): the address of a `RootCell`'s object survives the retags of the Box that
// owns the handle (a move into a Vec, a reallocation, `&mut **b` upcast to a raw trait pointer as the swarm's bad-piece
// loop does, a protected `&mut` from `get_mut` passed to a fn), and a write through the address afterwards is defined
// under Stacked and Tree Borrows. Run: `MIRI_ONLY=rw19b_s9_miri scripts/miri.sh rw10_webseed_golden` (and MIRI_TREE=1).
struct Probe {
    x: u64,
}
trait ProbeOwner {
    fn bump(&mut self);
    fn read(&self) -> u64;
}
fn bump_probe(p: &mut Probe) {
    p.x += 1;
}
impl ProbeOwner for RootCell<Probe> {
    fn bump(&mut self) {
        bump_probe(self.get_mut())
    }
    fn read(&self) -> u64 {
        self.get().x
    }
}

#[test]
fn rw19b_s9_miri_root_cell_survives_owner_retags() {
    let cell = RootCell::new(Probe { x: 0 });
    let p = cell.as_ptr();
    let mut v: Vec<Option<Box<dyn ProbeOwner>>> = Vec::new();
    v.push(Some(Box::new(cell)));
    v.shrink_to_fit();
    v.push(None);
    let b = v[0].as_mut().unwrap();
    let raw: *mut dyn ProbeOwner = &mut **b as *mut dyn ProbeOwner;
    // SAFETY: raw and p point into live allocations owned by v; no reference to either is live across the block (the probe's point)
    let via_p = unsafe {
        (*raw).bump();
        (*p).x += 1;
        (*p).x
    };
    assert_eq!(v[0].as_ref().unwrap().read(), 2);
    assert_eq!(via_p, 2);
    drop(v);
}

// ---- BUG-94 S10 goldens (A98), pinned on base eb82a3f9 before the piece-data event moved to the session thread,
// unchanged after it.

// Order: every piece-data event of a task is published before the first block of that task (upstream publishes it from
// the data callback, before the task's done function cuts the blocks). The anchor is the index at which the running
// piece-data sum reaches the task's 32768 bytes, so a later task's events do not matter.
TEST_F!(
    SessionTest,
    rw10WebseedPieceDataPrecedesEveryBlockOfItsTask,
    |this| {
        let srv = serve(0);
        let (_tor, id) = start_webseed(this, &srv, 1007, vec![(0, 2)]);
        let _ws_guard = WsGuard(this.session_);
        let ev = wait_for_events(id, |e| {
            e.iter().filter(|x| matches!(x, Ev::Block(_))).count() >= 2
        });
        assert_eq!(
            ev[0],
            Ev::Sent {
                begin: 0,
                len: 32768
            },
            "{ev:?}"
        );
        let mut sum = 0u32;
        let all_data_at = ev.iter().position(|e| {
            if let Ev::Piece(n) = e {
                sum += n;
            }
            sum >= 32768
        });
        let first_block_at = ev.iter().position(|e| matches!(e, Ev::Block(_)));
        assert!(
            matches!((all_data_at, first_block_at), (Some(d), Some(b)) if d < b),
            "piece data {all_data_at:?} before the first block {first_block_at:?}: {ev:?}"
        );
        let session = this.session_;
        on_session(session, || WS.with(|w| *w.borrow_mut() = None));
    }
);

// Counters: the swarm's webseed downloads the whole torrent (65536 bytes, one task, real hashes); the piece-data events
// feed the torrent's downloadedEver, the session's downloadedBytes and the torrent's activity date.
TEST_F!(
    SessionTest,
    bug94SwarmWebseedCountsDownloadedBytes,
    |this| {
        let srv = serve(0);
        let tor = ws_torrent(this, srv.port, true);
        let session = this.session_;
        let (saddr, taddr) = (session as usize, tor as usize);
        // the torrent is paused until `ws_start`, so nothing is counted before d0
        let d0 = on_session(session, move || {
            tr_sessionGetStats(session_ref(saddr as *mut tr_session)).downloadedBytes
        });
        ws_start(session, tor);
        let end = Instant::now() + Duration::from_secs(30);
        let mut snap = ws_snapshot(session, tor);
        while !snap.0 && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(100));
            snap = ws_snapshot(session, tor);
        }
        let counters = on_session(session, move || {
            let st = tor_stat(taddr as *mut tr_torrent);
            let (ever, active) = (st.downloadedEver, st.activityDate != 0);
            let d1 = tr_sessionGetStats(session_ref(saddr as *mut tr_session)).downloadedBytes;
            (ever, d1.wrapping_sub(d0), active)
        });
        assert_eq!(
            (snap.0, counters),
            (true, (65536, 65536, true)),
            "(done, (downloadedEver, session downloadedBytes delta, activityDate set))"
        );
    }
);
