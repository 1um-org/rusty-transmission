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
