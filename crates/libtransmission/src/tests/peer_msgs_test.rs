use crate::*;
//@ upstream: tests/libtransmission/peer-msgs-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//|
//| TEST(PeerMsgs, placeholder)
//| {
TEST!(PeerMsgs, placeholder, {
//| }
});

// ---- Rust-only section: Phase 4 regression test, not translated from upstream (U9c, F-U5-2).
// Upstream peer-msgs.cc:1201 `tr_variantDictAddStrView(&val, TR_KEY_v, TR_NAME " " USERAGENT_PREFIX)` stores a
// view of a string literal. The Rust port stored a view of a temporary `Vec` freed at the end of the
// statement (DEV peer_msgs.462), so the handshake was serialised from freed heap and the `v` the other
// peer saw was garbage. The seam is the real one: constructing a `tr_peerMsgsImpl` over an io that
// supports LTEP sends the extended handshake in its constructor, and the constructor allocates (bitfield,
// timers, buffers) between the building statement and the serialisation. The io is one end of a socket
// pair; the test reads the handshake bytes off the other end and decodes the `v` entry.
use super::test_fixtures::*;
use crate::bandwidth::tr_bandwidth;
use crate::net::*;
use crate::peer_io::tr_peerIo;
use crate::peer_mgr::tr_peer_info;
use crate::peer_msgs::tr_peerMsgs__virtual;
use crate::peer_socket::tr_peer_socket;
use crate::session::{tr_session, TR_NAME};
use crate::torrent::*;
use crate::transmission::*;
use crate::version::USERAGENT_PREFIX;
use std::sync::mpsc;

thread_local! {
    // Peers built by these tests live only on the session thread (their libevent objects are not thread-safe), so
    // they are parked here, keyed by the test's id, instead of being sent to the test thread (UNS-05).
    static HELD_MSGS: std::cell::RefCell<std::collections::HashMap<usize, shim::SharedPtr<dyn tr_peerMsgs__virtual>>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

fn ltep_handshake_v_via_socketpair(this: &mut SessionTest, tor: *mut tr_torrent) -> Vec<u8> {
    let (peer_end, mut test_end) = std::os::unix::net::UnixStream::pair().expect("socketpair");
    // the peer's end is handed to the peer socket as a raw descriptor (the peer io closes it)
    let peer_fd = std::os::fd::IntoRawFd::into_raw_fd(peer_end);
    let session = this.session_;
    // the torrent is re-resolved by id on the session thread (run_for_torrent); the session is an inert SessionPtr
    let tor_id = torr_mut(tor).id();
    let session_ptr = crate::session::SessionPtr::new(session);
    let (tx, rx) = mpsc::channel::<()>();
    let fd = peer_fd;
    let key = fd as usize;
    // Everything that touches libevent objects (timers, the io) runs on the session thread, as in the daemon.
    run_for_torrent(session, tor_id, move |tor| {
                let session = session_ptr.get();
                let addr = tr_socket_address::from_string(b"127.0.0.1:51413").unwrap();
                let info = std::rc::Rc::new(std::cell::RefCell::new(tr_peer_info::new__2(addr.address().clone(), 0, TR_PEER_FROM_INCOMING, Box::new(|| tr_port::from_host(51413)))));
                // SAFETY: session and tor are live; the io is owned by the peer msgs created below.
                let msgs = unsafe {
                    let socket = tr_peer_socket::new__2(&*session, &addr, fd);
                    let io = tr_peerIo::new_incoming(session, Some(&(*session).top_bandwidth_), socket);
                    (*io.get()).set_supports_ltep(true);
                    <dyn tr_peerMsgs__virtual>::create(&mut *tor, info, io, [0u8; 20], None, std::ptr::null_mut())
                };
                HELD_MSGS.with(|h| h.borrow_mut().insert(key, msgs));
                tx.send(()).unwrap();
    });
    rx.recv_timeout(test_deadline(std::time::Duration::from_secs(10))).expect("peer msgs created on the session thread");

    // read the first length-prefixed message off the other end of the socket pair
    test_end.set_read_timeout(Some(std::time::Duration::from_millis(100))).unwrap();
    let mut got: Vec<u8> = Vec::new();
    let deadline = std::time::Instant::now() + test_deadline(std::time::Duration::from_secs(10));
    let mut v: Vec<u8> = Vec::new();
    while std::time::Instant::now() < deadline {
        let mut buf = [0u8; 4096];
        let r = match std::io::Read::read(&mut test_end, &mut buf) {
            Ok(r) => r,
            // nothing readable within the 100 ms timeout (same as poll returning 0)
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut | std::io::ErrorKind::Interrupted) => continue,
            Err(_) => break,
        };
        if r == 0 {
            break;
        }
        got.extend_from_slice(&buf[..r]);
        if got.len() >= 4 {
            let len = u32::from_be_bytes([got[0], got[1], got[2], got[3]]) as usize;
            if got.len() >= 4 + len {
                // payload: id 20 (ltep), ext id 0 (handshake), then the bencoded dict
                assert_eq!(got[4], 20);
                assert_eq!(got[5], 0);
                let dict = &got[6..4 + len];
                let key = b"1:v";
                let pos = dict.windows(key.len()).position(|w| w == key).expect("v key in handshake");
                let rest = &dict[pos + key.len()..];
                let colon = rest.iter().position(|&c| c == b':').unwrap();
                let n: usize = std::str::from_utf8(&rest[..colon]).unwrap().parse().unwrap();
                v = rest[colon + 1..colon + 1 + n].to_vec();
                break;
            }
        }
    }

    // drop the peer on the session thread, then close our end
    let (done_tx, done_rx) = mpsc::channel::<()>();
    // SAFETY: session is live for the whole test.
    unsafe {
        tr_session::run_in_session_thread(session, move || {
            drop(HELD_MSGS.with(|h| h.borrow_mut().remove(&key)));
            done_tx.send(()).unwrap();
        }, ());
    }
    done_rx.recv_timeout(test_deadline(std::time::Duration::from_secs(10))).expect("peer msgs dropped on the session thread");
    drop(test_end);
    v
}

TEST_F!(SessionTest, phase4_ltep_handshake_v_is_static_text, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let expected: Vec<u8> = [TR_NAME, &b" "[..], USERAGENT_PREFIX].concat();
    EXPECT_EQ!(b"Transmission 4.1.4".to_vec(), expected);
    // repeat so a freed temporary has every chance of having been reused before serialisation
    for _ in 0..25 {
        let v = ltep_handshake_v_via_socketpair(this, tor);
        EXPECT_EQ!(expected.clone(), v);
    }
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// ---- Rust-only section: BUG-04 remote-input bounds (PW-B1, PW-B2, PW-B5, PW-B6, PW-B7, PW-B8). No upstream
// counterpart; the decisions are the pure checks that the peer message handlers call (peer_msgs.rs).
use crate::block_info::tr_block_info;
use crate::peer_msgs::{have_index_accepted, ltep_ext_id, ltep_port, max_message_len, metadata_piece_fits, piece_index_in_range, request_fits_in_piece, MAX_LTEP_MESSAGE_LEN, MAX_PIECES_WITHOUT_METAINFO};

// PW-B2: a message length is capped per id as soon as the id is known, so a 0x7FFFFFFF prefix never buffers.
TEST!(PeerMsgs, boundsMessageLenCapped, {
    // piece: 9 + BlockSize, bitfield: 1 + ceil(pieces / 8), LTEP and unknown ids: 1 MiB
    assert_eq!(max_message_len(None, 7), 9 + tr_block_info::BlockSize);
    assert_eq!(max_message_len(Some(3), 5), 2);
    assert_eq!(max_message_len(Some(9), 5), 3);
    assert_eq!(max_message_len(None, 5), 1 + MAX_PIECES_WITHOUT_METAINFO.div_ceil(8));
    assert_eq!(max_message_len(None, 20), MAX_LTEP_MESSAGE_LEN);
    assert!(max_message_len(None, 250) <= 1 << 20);
});

// PW-B1: without metainfo a Have above the cap is refused, and Haves within the cap are still accepted.
TEST!(PeerMsgs, boundsHaveIndexCapWithoutMetainfo, {
    assert!(!have_index_accepted(0xFFFF_FFF0, None));
    assert!(!have_index_accepted(MAX_PIECES_WITHOUT_METAINFO, None));
    assert!(have_index_accepted(MAX_PIECES_WITHOUT_METAINFO - 1, None));
    assert!(have_index_accepted(0, None));
    assert!(have_index_accepted(2, Some(3)));
    assert!(!have_index_accepted(3, Some(3)));
});

// PW-B8: a peer-supplied piece index must name a real piece before piece_loc is used.
TEST!(PeerMsgs, boundsPieceIndexInRange, {
    assert!(piece_index_in_range(0, 3));
    assert!(piece_index_in_range(2, 3));
    assert!(!piece_index_in_range(3, 3));
    assert!(!piece_index_in_range(0xFFFF_FFFE, 3));
});

// PW-B6: offset + length is compared without u32 wrap.
TEST!(PeerMsgs, boundsRequestEndNoWrap, {
    // 0xFFFFC001 + 0x4000 wraps to 0x1 in u32 but ends far past a 16 KiB piece
    assert!(!request_fits_in_piece(0xFFFF_C001, 0x4000, 0x4000 * 3));
    assert!(!request_fits_in_piece(0x8000_0000, 0x8000_0000, 0x4000 * 3));
    assert!(request_fits_in_piece(0x4000 - 0x4000, 0x4000, 0x4000 * 3));
    assert!(request_fits_in_piece(0x2000, 0x2000, 0x4000));
});

// PW-B5: a huge ut_metadata piece index is rejected without overflow or panic.
TEST!(PeerMsgs, boundsMetadataPieceNoOverflow, {
    assert!(!metadata_piece_fits(i64::MAX / 2, 16, 1 << 20));
    assert!(!metadata_piece_fits(-1, 16, 1 << 20));
    assert!(metadata_piece_fits(0, 16, 1 << 20));
});

// PW-B7: LTEP port is 1..=65535 and extension ids are 0..=255; anything else is absent.
TEST!(PeerMsgs, boundsLtepPortAndExtId, {
    assert_eq!(ltep_port(65536), None);
    assert_eq!(ltep_port(70000), None);
    assert_eq!(ltep_port(0), None);
    assert_eq!(ltep_port(51413), Some(51413));
    assert_eq!(ltep_port(65535), Some(65535));
    assert_eq!(ltep_ext_id(256), None);
    assert_eq!(ltep_ext_id(300), None);
    assert_eq!(ltep_ext_id(-1), None);
    assert_eq!(ltep_ext_id(1), Some(1));
});

// ---- BUG-04 entry-point tests: wire bytes go through the real dispatcher (can_read -> process_peer_message), the
// same route tools/difftest's peer driver uses. They fail on the parent code, which has no such checks.
use crate::peer_common::{tr_peer__virtual, tr_peer_event, tr_peer_event__Type};
use crate::peer_msgs::tr_peerMsgsImpl;
use std::sync::Mutex;

type SeenEvents = Mutex<std::collections::HashMap<usize, Vec<(u8, i32, u32)>>>;
// events per feed, keyed by the callback data value (a plain id), so the callback needs no pointer deref
static BUG04_SEEN: std::sync::OnceLock<SeenEvents> = std::sync::OnceLock::new();
static BUG04_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

fn bug04_cb(peer: *mut (dyn tr_peerMsgs__virtual + 'static), ev: &tr_peer_event, data: *mut std::ffi::c_void) {
    let seen = BUG04_SEEN.get_or_init(Default::default);
    seen.lock().unwrap().entry(data as usize).or_default().push((ev.r#type.0, ev.err, ev.pieceIndex));
    // RW-13b: the same event with the peer's state as the callback sees it at that moment
    // SAFETY: peer is the live peer that is publishing this event, on the session thread.
    let (has, active) = unsafe { ((*peer).has().count(), (*peer).base_peer_msgs().base.active_requests.count()) };
    let port = if ev.r#type == tr_peer_event__Type::ClientGotPort { ev.port.host() } else { 0 };
    RW13B_SEEN.get_or_init(Default::default).lock().unwrap().entry(data as usize).or_default().push((ev.r#type.0, ev.err, ev.pieceIndex, ev.offset, ev.length, has, active, port));
}

/// type, err, pieceIndex, offset, length, pieces the peer has at the event, outstanding requests at the event, port.
type Rw13bEvent = (u8, i32, u32, u32, u32, usize, usize, u16);
static RW13B_SEEN: std::sync::OnceLock<Mutex<std::collections::HashMap<usize, Vec<Rw13bEvent>>>> = std::sync::OnceLock::new();

struct Bug04Out {
    out: Vec<u8>,
    events: Vec<(u8, i32, u32)>,
    rich: Vec<Rw13bEvent>,
    have_count: usize,
    active_left: bool,
    ut_pex_sendable: bool,
}

fn bug04_msg(id: u8, words: &[u32], tail: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&((1 + 4 * words.len() + tail.len()) as u32).to_be_bytes());
    v.push(id);
    for w in words {
        v.extend_from_slice(&w.to_be_bytes());
    }
    v.extend_from_slice(tail);
    v
}

/// Builds a peer over a socket pair, optionally marks `active` as an outstanding request, writes `wire` to the other
/// end and returns what the dispatcher published and the resulting state.
fn bug04_feed(this: &mut SessionTest, tor: *mut tr_torrent, fext: bool, active: Option<u32>, wire: &[u8]) -> Bug04Out {
    bug04_feed_with(this, tor, fext, false, active, Rw13aAct::None, wire, Rw13aAct::None)
}

/// A step the RW-13a golden tests run on the peer, on the session thread: before the wire is fed (`pre`, right after the
/// peer is built) or after the dispatcher has consumed it (`post`).
#[derive(Clone, Copy)]
enum Rw13aAct {
    None,
    Call(fn(&mut tr_peerMsgsImpl)),
    Pex,
}

fn rw13a_act(act: Rw13aAct, imp: &mut tr_peerMsgsImpl) {
    match act {
        Rw13aAct::None => {}
        Rw13aAct::Call(f) => f(imp),
        // SAFETY: imp is live for the call; send_ut_pex takes a raw receiver.
        Rw13aAct::Pex => unsafe { tr_peerMsgsImpl::send_ut_pex(imp) },
    }
}

#[allow(clippy::too_many_arguments)]
fn bug04_feed_with(this: &mut SessionTest, tor: *mut tr_torrent, fext: bool, ltep: bool, active: Option<u32>, pre: Rw13aAct, wire: &[u8], post: Rw13aAct) -> Bug04Out {
    use std::io::Read;
    use std::io::Write;
    use std::os::unix::io::IntoRawFd;
    // non-blocking, else the enabled peer io would block the session thread on an empty socket
    let (ours, theirs) = std::os::unix::net::UnixStream::pair().unwrap();
    theirs.set_nonblocking(true).unwrap();
    let fd = theirs.into_raw_fd();
    let id = BUG04_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let session = this.session_;
    let (tx, rx) = mpsc::channel::<()>();
    // the torrent is re-resolved by id on the session thread; everything touching libevent objects runs there
    let tor_id = torr_mut(tor).id();
    let session_ptr = crate::session::SessionPtr::new(session);
    run_for_torrent(session, tor_id, move |tor| {
                let session = session_ptr.get();
                let addr = tr_socket_address::from_string(b"127.0.0.1:51413").unwrap();
                let info = std::rc::Rc::new(std::cell::RefCell::new(tr_peer_info::new__2(addr.address().clone(), 0, TR_PEER_FROM_INCOMING, Box::new(|| tr_port::from_host(51413)))));
                // SAFETY: session and tor are live, io is owned by the peer msgs created here, and the msgs object is the tr_peerMsgsImpl just created, used on the session thread.
                let msgs = unsafe {
                    let socket = tr_peer_socket::new__2(&*session, &addr, fd);
                    let io = tr_peerIo::new_incoming(session, Some(&(*session).top_bandwidth_), socket);
                    (*io.get()).set_supports_fext(fext);
                    (*io.get()).set_supports_ltep(ltep);
                    let m = <dyn tr_peerMsgs__virtual>::create(&mut *tor, info, io.clone(), [0u8; 20], Some(bug04_cb), id as *mut std::ffi::c_void);
                    rw13a_act(pre, &mut *(m.get_unsized() as *mut tr_peerMsgsImpl));
                    (*io.get()).set_enabled(TR_UP, true);
                    (*io.get()).set_enabled(TR_DOWN, true);
                    if let Some(b) = active {
                        (*(m.get_unsized() as *mut tr_peerMsgsImpl)).base.base.active_requests.set(b as usize, true);
                    }
                    m
                };
                HELD_MSGS.with(|h| h.borrow_mut().insert(id, msgs));
                tx.send(()).unwrap();
    });
    rx.recv_timeout(test_deadline(std::time::Duration::from_secs(10))).expect("peer msgs created on the session thread");
    (&ours).write_all(wire).unwrap();
    // HK-28: our end is non-blocking from here; what the peer wrote is accumulated in out, so the post step can be waited for by its bytes
    ours.set_nonblocking(true).unwrap();
    let mut out = Vec::new();
    std::thread::sleep(std::time::Duration::from_millis(900));
    if !matches!(post, Rw13aAct::None) {
        // the post step runs on the session thread; its bytes are flushed by the event loop before the peer is dropped
        // HK-28 (review): the bytes that arrived before the post step are drained on the session thread, immediately before
        // the post step, so no pulse can flush an earlier queued message between the drain and the post step; the post
        // step's message is then the first to make out grow past `before`
        let ours2 = ours.try_clone().unwrap();
        let (ptx, prx) = mpsc::channel::<Vec<u8>>();
        run_for_torrent(session, tor_id, move |_tor| {
            let mut early = Vec::new();
            let _ = (&ours2).read_to_end(&mut early);
            HELD_MSGS.with(|h| {
                let h = h.borrow();
                let msgs = h.get(&id).expect("peer msgs parked on the session thread");
                // SAFETY: msgs is the tr_peerMsgsImpl created above, alive until the drop below, used on the session thread.
                rw13a_act(post, unsafe { &mut *(msgs.get_unsized() as *mut tr_peerMsgsImpl) });
            });
            ptx.send(early).unwrap();
        });
        out.extend(prx.recv_timeout(test_deadline(std::time::Duration::from_secs(10))).expect("post step ran"));
        let before = out.len();
        // HK-28: a message under 128 bytes leaves only on the next bandwidth pulse (500 ms period), so a fixed 500 ms sleep
        // raced it; wait for the bytes instead (every caller's post step sends a message). The result is not asserted: if
        // nothing arrives within the deadline the callers' assertions on the bytes fail with the contents.
        waitFor(&mut || { let _ = (&ours).read_to_end(&mut out); out.len() > before }, crate::shim::milliseconds(2000));
    }

    let (otx, orx) = mpsc::channel::<(usize, bool, bool)>();
    // SAFETY: session is live for the whole test; msgs is parked on, read on and dropped on the session thread only.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                let msgs = HELD_MSGS.with(|h| h.borrow_mut().remove(&id)).expect("peer msgs parked on the session thread");
                // SAFETY: msgs is the tr_peerMsgsImpl created above, alive until the drop below, used on the session thread.
                let imp = unsafe { &*(msgs.get_unsized() as *mut tr_peerMsgsImpl) };
                let left = active.is_some_and(|b| imp.base.base.active_requests.test(b as usize));
                otx.send((imp.has().count(), left, imp.can_send_ut_pex())).unwrap();
                drop(msgs);
            },
            (),
        );
    }
    let (have_count, active_left, ut_pex_sendable) = orx.recv_timeout(test_deadline(std::time::Duration::from_secs(10))).expect("probe ran");
    let events = BUG04_SEEN.get_or_init(Default::default).lock().unwrap().remove(&id).unwrap_or_default();
    let rich = RW13B_SEEN.get_or_init(Default::default).lock().unwrap().remove(&id).unwrap_or_default();
    // everything the peer wrote (the socket pair holds it after the drop; our end is non-blocking for the drain)
    let _ = (&ours).read_to_end(&mut out);
    Bug04Out { out, events, rich, have_count, active_left, ut_pex_sendable }
}

const BUG04_ERR: u8 = tr_peer_event__Type::Error.0;
const BUG04_REJ: u8 = tr_peer_event__Type::ClientGotRej.0;

// PW-B1: without metainfo a huge Have is ignored (the parent grows have_ to the index and sets the bit).
TEST_F!(SessionTest, bug04_entry_have_huge_without_metainfo, |this| {
    let tor = this.zeroTorrentMagnetInit();
    ASSERT_TRUE!(!tor.is_null());
    let out = bug04_feed(this, tor, false, None, &bug04_msg(4, &[0x0FFF_FFF0], &[]));
    EXPECT_EQ!(0, out.have_count);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// PW-B2: a 0x7FFFFFFF length prefix on an unknown/LTEP id is refused with EMSGSIZE before it is buffered.
TEST_F!(SessionTest, bug04_entry_message_length_cap, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let mut wire = 0x7FFF_FFFFu32.to_be_bytes().to_vec();
    wire.push(20);
    let out = bug04_feed(this, tor, false, None, &wire);
    EXPECT_TRUE!(out.events.iter().any(|e| e.0 == BUG04_ERR && e.1 == libc::EMSGSIZE));
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// PW-B8: FextReject whose offset runs past its piece must not unset the request of the aliased block (index 0 +
// offset 81920 is block 5, which belongs to piece 2); the in-piece spelling of the same block still does.
TEST_F!(SessionTest, bug04_entry_fext_reject_offset_outside_piece, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let bad = bug04_feed(this, tor, true, Some(5), &bug04_msg(16, &[0, 81920, 16384], &[]));
    EXPECT_TRUE!(bad.active_left);
    EXPECT_TRUE!(!bad.events.iter().any(|e| e.0 == BUG04_REJ));
    let good = bug04_feed(this, tor, true, Some(5), &bug04_msg(16, &[2, 16384, 16384], &[]));
    EXPECT_TRUE!(!good.active_left);
    EXPECT_TRUE!(good.events.iter().any(|e| e.0 == BUG04_REJ));
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// PW-B8: Piece with a piece index past the last piece, or an offset past its piece, is refused with ERANGE.
TEST_F!(SessionTest, bug04_entry_piece_index_and_offset_outside_piece, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let block = vec![0u8; 16384];
    for (index, offset) in [(0u32, 81920u32), (33, 0), (0x8000_0000, 0)] {
        let out = bug04_feed(this, tor, false, None, &bug04_msg(7, &[index, offset], &block));
        EXPECT_TRUE!(out.events.iter().any(|e| e.0 == BUG04_ERR && e.1 == libc::ERANGE));
    }
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// PW-B5: a ut_metadata Data message with a huge piece index must not overflow (debug panic on the parent).
TEST_F!(SessionTest, bug04_entry_ut_metadata_piece_overflow, |this| {
    let tor = this.zeroTorrentMagnetInit();
    ASSERT_TRUE!(!tor.is_null());
    let mut tail = vec![3u8];
    tail.extend_from_slice(b"d8:msg_typei1e5:piecei4611686018427387903e10:total_sizei100ee");
    tail.extend_from_slice(&[0u8; 8]);
    let out = bug04_feed(this, tor, false, None, &bug04_msg(20, &[], &tail));
    EXPECT_TRUE!(!out.events.iter().any(|e| e.0 == BUG04_ERR));
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// PW-B7: an LTEP handshake with p = 70000 gives no GotPort, and ut_pex = 300 leaves ut_pex_id_ at 0 (observed as can_send_ut_pex).
TEST_F!(SessionTest, bug04_entry_ltep_port_and_ids_out_of_range, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let mut tail = vec![0u8];
    tail.extend_from_slice(b"d1:md6:ut_pexi300ee1:pi70000ee");
    let out = bug04_feed(this, tor, false, None, &bug04_msg(20, &[], &tail));
    EXPECT_TRUE!(!out.events.iter().any(|e| e.0 == tr_peer_event__Type::ClientGotPort.0));
    EXPECT_TRUE!(!out.ut_pex_sendable);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// PW-B8: offset must start inside the piece and offset + length must not pass its end.
TEST!(PeerMsgs, boundsBlockRangeInPiece, {
    use crate::peer_msgs::block_range_in_piece;
    assert!(block_range_in_piece(0, 16384, 32768));
    assert!(block_range_in_piece(16384, 16384, 32768));
    assert!(!block_range_in_piece(32768, 0, 32768));
    assert!(!block_range_in_piece(81920, 16384, 32768));
    assert!(!block_range_in_piece(16384, 16385, 32768));
    assert!(!block_range_in_piece(u32::MAX, u64::MAX, 32768));
});

// BUG-38 (B31): the Bitfield and Piece payload paths read through as_slice / to_slice / reserve_slice. Wire bytes go
// through the real dispatcher; the payload is also split across two writes to cross the reserve_slice/commit loop.
TEST_F!(SessionTest, bug38_entry_bitfield_payload_slice_path, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let piece_count = torr_mut(tor).piece_count() as usize;
    let mut bits = vec![0u8; piece_count.div_ceil(8)];
    bits[0] = 0b1010_0000;
    let out = bug04_feed(this, tor, false, None, &bug04_msg(5, &[], &bits));
    EXPECT_EQ!(2, out.have_count);
    EXPECT_TRUE!(!out.events.iter().any(|e| e.0 == BUG04_ERR));
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

TEST_F!(SessionTest, bug38_entry_piece_payload_slice_path, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    // whole block in one message (the to_slice into a fresh block buffer), then two half blocks at offsets 0 and 8192 of piece 1
    let block = vec![0xA5u8; 16384];
    let half = vec![0x5Au8; 8192];
    let mut wire = bug04_msg(7, &[0, 0], &block);
    wire.extend_from_slice(&bug04_msg(7, &[1, 0], &half));
    wire.extend_from_slice(&bug04_msg(7, &[1, 8192], &half));
    let out = bug04_feed(this, tor, false, None, &wire);
    EXPECT_TRUE!(!out.events.iter().any(|e| e.0 == BUG04_ERR));
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// ---- RW-13a golden tests (wire bytes of every message kind sent, and what the dispatcher does with every id), written
// against the code before the typed writer so they pin the bytes the rewrite must keep.
use crate::peer_msgs::peer_request;

fn rw13a_msg(id: u8, body: &[u8]) -> Vec<u8> {
    let mut v = ((1 + body.len()) as u32).to_be_bytes().to_vec();
    v.push(id);
    v.extend_from_slice(body);
    v
}

/// Splits a byte stream into its length-prefixed messages (keepalives are empty vectors).
fn rw13a_split(mut b: &[u8]) -> Vec<Vec<u8>> {
    let mut v = Vec::new();
    while b.len() >= 4 {
        let n = 4 + u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize;
        assert!(b.len() >= n, "truncated message in the output stream");
        v.push(b[..n].to_vec());
        b = &b[n..];
    }
    assert!(b.is_empty());
    v
}

fn rw13a_cat(msgs: &[Vec<u8>]) -> Vec<u8> {
    msgs.concat()
}

/// The LTEP handshake of the zero torrent (844 byte info dict, session port 51413, peer address 127.0.0.1).
fn rw13a_ltep_handshake(upload_only: u8) -> Vec<u8> {
    let mut body = vec![0u8];
    body.extend_from_slice(b"d1:ei1e1:md11:ut_metadatai3e6:ut_pexi1ee13:metadata_sizei844e1:pi51413e4:reqqi2000e11:upload_onlyi");
    body.extend_from_slice(upload_only.to_string().as_bytes());
    body.extend_from_slice(b"e1:v18:Transmission 4.1.46:yourip4:\x7f\x00\x00\x01e");
    rw13a_msg(20, &body)
}

const RW13A_REQ: [u8; 12] = [0, 0, 0, 3, 0, 0, 0x40, 0, 0, 0, 0x40, 0];

// every plain message the peer can send, in one run (fext on: the constructor sends HaveNone first, the last step again)
TEST_F!(SessionTest, rw13a_send_plain_messages_bytes, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let o = bug04_feed_with(
        this,
        tor,
        true,
        false,
        None,
        Rw13aAct::Call(|p| {
            let r = peer_request { index: 3, offset: 16384, length: 16384 };
            p.protocol_send_have(7);
            p.protocol_send_choke(true);
            p.protocol_send_choke(false);
            p.protocol_send_interest(true);
            p.protocol_send_interest(false);
            p.protocol_send_keepalive();
            p.protocol_send_dht_port(tr_port::from_host(51413));
            p.protocol_send_request(&r);
            p.protocol_send_cancel(&r);
            p.protocol_send_reject(&r);
            p.protocol_send_bitfield();
        }),
        &[],
        Rw13aAct::None,
    );
    let expected = rw13a_cat(&[
        rw13a_msg(15, &[]),
        rw13a_msg(4, &[0, 0, 0, 7]),
        rw13a_msg(0, &[]),
        rw13a_msg(1, &[]),
        rw13a_msg(2, &[]),
        rw13a_msg(3, &[]),
        vec![0, 0, 0, 0],
        rw13a_msg(9, &[0xC8, 0xD5]),
        rw13a_msg(6, &RW13A_REQ),
        rw13a_msg(8, &RW13A_REQ),
        rw13a_msg(16, &RW13A_REQ),
        rw13a_msg(15, &[]),
    ]);
    EXPECT_EQ!(expected, o.out);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// a complete torrent: HaveAll with fext, a bitfield (33 pieces = 5 bytes, high bit first) without
TEST_F!(SessionTest, rw13a_send_have_all_and_bitfield_bytes, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    ASSERT_TRUE!(!tor.is_null());
    let o = bug04_feed_with(this, tor, true, false, None, Rw13aAct::Call(|p| p.protocol_send_bitfield()), &[], Rw13aAct::None);
    EXPECT_EQ!(rw13a_cat(&[rw13a_msg(14, &[]), rw13a_msg(14, &[])]), o.out);
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::Call(|p| p.protocol_send_bitfield()), &[], Rw13aAct::None);
    let bits = rw13a_msg(5, &[0xFF, 0xFF, 0xFF, 0xFF, 0x80]);
    EXPECT_EQ!(rw13a_cat(&[bits.clone(), bits]), o.out);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// the LTEP handshake is the constructor's first message when the io supports LTEP
TEST_F!(SessionTest, rw13a_send_ltep_handshake_bytes, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    ASSERT_TRUE!(!tor.is_null());
    let o = bug04_feed_with(this, tor, false, true, None, Rw13aAct::None, &[], Rw13aAct::None);
    EXPECT_EQ!(rw13a_cat(&[rw13a_ltep_handshake(1), rw13a_msg(5, &[0xFF, 0xFF, 0xFF, 0xFF, 0x80])]), o.out);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// a Request from an unchoked peer is answered with a Piece (id 7, index, offset, block) after the Unchoke
TEST_F!(SessionTest, rw13a_send_piece_bytes, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    ASSERT_TRUE!(!tor.is_null());
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::Call(|p| p.set_choke(false)), &rw13a_msg(6, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0]), Rw13aAct::None);
    let mut piece_body = vec![0u8; 8];
    piece_body.extend_from_slice(&[0u8; 16384]);
    let expected = rw13a_cat(&[rw13a_msg(5, &[0xFF, 0xFF, 0xFF, 0xFF, 0x80]), rw13a_msg(1, &[]), rw13a_msg(7, &piece_body)]);
    EXPECT_EQ!(expected.len(), o.out.len());
    EXPECT_EQ!(expected, o.out);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// ut_pex after an LTEP handshake naming ut_pex = 7: a message to LTEP id 7 with an empty dictionary body; a peer-made
// handshake with p = 70000 is answered with our own handshake first
TEST_F!(SessionTest, rw13a_send_ut_pex_bytes, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let theirs = rw13a_msg(20, b"\x00d1:md6:ut_pexi7eee");
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::None, &theirs, Rw13aAct::Pex);
    let sent = rw13a_split(&o.out);
    EXPECT_EQ!(rw13a_ltep_handshake(0), sent[0]);
    EXPECT_EQ!(3, sent.len());
    // the message after the handshake is the one sent on receipt; the one after the post step is ut_pex proper
    EXPECT_EQ!(rw13a_msg(20, b"\x07de"), sent[2]);
    EXPECT_TRUE!(o.ut_pex_sendable);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// ut_metadata: a Data message (msg_type 1, piece, total_size, then the piece bytes) and a Reject (msg_type 2)
TEST_F!(SessionTest, rw13a_send_ut_metadata_data_and_reject_bytes, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    ASSERT_TRUE!(!tor.is_null());
    let theirs = |piece: &str| [rw13a_msg(20, b"\x00d1:md11:ut_metadatai5eee"), rw13a_msg(20, &[&b"\x03d8:msg_typei0e5:piecei"[..], piece.as_bytes(), &b"ee"[..]].concat())].concat();
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::None, &theirs("0"), Rw13aAct::Call(|p| { p.add_next_metadata_piece(); }));
    let sent = rw13a_split(&o.out);
    // bitfield, our handshake, the data message
    EXPECT_EQ!(3, sent.len());
    let data = &sent[2];
    let head = b"\x14\x05d8:msg_typei1e5:piecei0e10:total_sizei844ee";
    EXPECT_EQ!(((head.len() + 844) as u32).to_be_bytes().to_vec(), data[..4].to_vec());
    EXPECT_EQ!(head.to_vec(), data[4..4 + head.len()].to_vec());
    // the payload is the info dictionary itself
    EXPECT_EQ!(844, data.len() - 4 - head.len());
    EXPECT_EQ!(b"d5:filesld6:length".to_vec(), data[4 + head.len()..4 + head.len() + 18].to_vec());
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::None, &theirs("999"), Rw13aAct::Call(|p| { p.add_next_metadata_piece(); }));
    let sent = rw13a_split(&o.out);
    EXPECT_EQ!(rw13a_msg(20, b"\x05d8:msg_typei2e5:piecei999ee"), *sent.last().unwrap());
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// ut_metadata on a magnet: our Request (msg_type 0) for piece 0, and the Reject we send for a peer's request
TEST_F!(SessionTest, rw13a_send_ut_metadata_request_and_reject_bytes, |this| {
    let tor = this.zeroTorrentMagnetInit();
    ASSERT_TRUE!(!tor.is_null());
    let hs = rw13a_msg(20, b"\x00d1:md11:ut_metadatai5ee13:metadata_sizei100ee");
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::None, &hs, Rw13aAct::Call(|p| p.maybe_send_metadata_requests(1_000_000)));
    EXPECT_EQ!(rw13a_msg(20, b"\x05d8:msg_typei0e5:piecei0ee"), *rw13a_split(&o.out).last().unwrap());
    let wire = [hs, rw13a_msg(20, b"\x03d8:msg_typei0e5:piecei0ee")].concat();
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::None, &wire, Rw13aAct::None);
    EXPECT_EQ!(rw13a_msg(20, b"\x05d8:msg_typei2e5:piecei0ee"), *rw13a_split(&o.out).last().unwrap());
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// every message id through the dispatcher: events published, pieces recorded and bytes answered, with right and wrong
// lengths, with and without the fast extension, and unknown ids (event 14 is Error: 90 = EMSGSIZE, 34 = ERANGE)
TEST_F!(SessionTest, rw13a_parse_every_id, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let msgsize = (14u8, libc::EMSGSIZE, 0u32);
    let req = [0u8, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0x40, 0];
    let reject = rw13a_msg(16, &req);
    // (name, fext, wire, events, pieces had afterwards, bytes sent in answer)
    let cases: Vec<(&str, bool, Vec<u8>, Vec<(u8, i32, u32)>, usize, Vec<u8>)> = vec![
        ("choke", false, rw13a_msg(0, &[]), vec![(1, 0, 0)], 0, vec![]),
        ("choke-fext", true, rw13a_msg(0, &[]), vec![], 0, vec![]),
        ("choke-bad", false, rw13a_msg(0, &[0]), vec![msgsize], 0, vec![]),
        ("unchoke", false, rw13a_msg(1, &[]), vec![], 0, vec![]),
        ("unchoke-bad", false, rw13a_msg(1, &[0, 0]), vec![msgsize], 0, vec![]),
        ("interested", false, rw13a_msg(2, &[]), vec![], 0, vec![]),
        ("not-interested", false, rw13a_msg(3, &[]), vec![], 0, vec![]),
        ("interested-bad", false, rw13a_msg(2, &[1]), vec![msgsize], 0, vec![]),
        ("have", false, rw13a_msg(4, &[0, 0, 0, 2]), vec![(8, 0, 2)], 1, vec![]),
        ("have-3-bytes", false, rw13a_msg(4, &[0, 0, 0]), vec![msgsize], 0, vec![]),
        ("have-5-bytes", false, rw13a_msg(4, &[0, 0, 0, 2, 0]), vec![msgsize], 0, vec![]),
        ("have-out-of-range", false, rw13a_msg(4, &[0, 0, 0, 200]), vec![(14, libc::ERANGE, 0)], 0, vec![]),
        ("bitfield-wrong-size", false, rw13a_msg(5, &[0xFF]), vec![msgsize], 0, vec![]),
        ("bitfield-empty", false, rw13a_msg(5, &[]), vec![msgsize], 0, vec![]),
        ("request-choked", false, rw13a_msg(6, &req), vec![], 0, vec![]),
        ("request-short", false, rw13a_msg(6, &req[..11]), vec![msgsize], 0, vec![]),
        ("request-choked-fext", true, rw13a_msg(6, &req), vec![], 0, reject.clone()),
        ("cancel", false, rw13a_msg(8, &req), vec![], 0, vec![]),
        ("cancel-short", false, rw13a_msg(8, &req[..4]), vec![msgsize], 0, vec![]),
        ("cancel-unknown-fext", true, rw13a_msg(8, &req), vec![], 0, vec![]),
        ("port", false, rw13a_msg(9, &[0xC8, 0xD5]), vec![], 0, vec![]),
        ("port-short", false, rw13a_msg(9, &[0xC8]), vec![msgsize], 0, vec![]),
        ("suggest-fext", true, rw13a_msg(13, &[0, 0, 0, 1]), vec![(4, 0, 1)], 0, vec![]),
        ("suggest-no-fext", false, rw13a_msg(13, &[0, 0, 0, 1]), vec![msgsize], 0, vec![]),
        ("have-all-fext", true, rw13a_msg(14, &[]), vec![(9, 0, 0)], 33, vec![]),
        ("have-all-no-fext", false, rw13a_msg(14, &[]), vec![msgsize], 0, vec![]),
        ("have-all-payload", true, rw13a_msg(14, &[0]), vec![msgsize], 0, vec![]),
        ("have-none-fext", true, rw13a_msg(15, &[]), vec![(10, 0, 0)], 0, vec![]),
        ("have-none-no-fext", false, rw13a_msg(15, &[]), vec![msgsize], 0, vec![]),
        ("reject-fext", true, rw13a_msg(16, &req), vec![], 0, vec![]),
        ("reject-no-fext", false, rw13a_msg(16, &req), vec![msgsize], 0, vec![]),
        ("allowed-fast-fext", true, rw13a_msg(17, &[0, 0, 0, 1]), vec![(3, 0, 1)], 0, vec![]),
        ("allowed-fast-no-fext", false, rw13a_msg(17, &[0, 0, 0, 1]), vec![msgsize], 0, vec![]),
        ("ltep-without-ext-id", false, rw13a_msg(20, &[]), vec![msgsize], 0, vec![]),
        ("ltep-unknown-ext-id", false, rw13a_msg(20, &[77, b'd', b'e']), vec![], 0, vec![]),
        ("ltep-ut-pex-id-ours", false, rw13a_msg(20, &[1, b'd', b'e']), vec![], 0, vec![]),
        ("ltep-ut-metadata-id-ours", false, rw13a_msg(20, &[3, b'd', b'e']), vec![], 0, vec![]),
        ("unknown-id-99", false, rw13a_msg(99, &[0]), vec![msgsize], 0, vec![]),
        ("unknown-id-12", false, rw13a_msg(12, &[]), vec![msgsize], 0, vec![]),
        ("unknown-id-18-fext", true, rw13a_msg(18, &[]), vec![msgsize], 0, vec![]),
        ("piece-short", false, rw13a_msg(7, &[0, 0, 0, 0]), vec![msgsize], 0, vec![]),
        ("piece-over-block-size", false, rw13a_msg(7, &[vec![0u8; 8], vec![0u8; 16385]].concat()), vec![msgsize], 0, vec![]),
        ("keepalive", false, vec![0, 0, 0, 0], vec![], 0, vec![]),
    ];
    for (name, fext, wire, events, have, answer) in cases {
        eprintln!("rw13a case {name}");
        let o = bug04_feed_with(this, tor, fext, false, None, Rw13aAct::None, &wire, Rw13aAct::None);
        // with fext on, the constructor's HaveNone comes first
        let ctor = if fext { rw13a_msg(15, &[]) } else { vec![] };
        EXPECT_EQ!(events, o.events);
        EXPECT_EQ!(have, o.have_count);
        EXPECT_EQ!([ctor, answer].concat(), o.out);
    }
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// ---- RW-13b golden tests: the events a peer sees (in order, with the peer state at the moment of each event) and the bytes
// answered, for every kind of input, written against the code before the event queue so they pin what the rewrite must keep.
// The fields of Rw13bEvent: type, err, pieceIndex, offset, length, pieces the peer has, outstanding requests, port.
const fn rw13b_t(t: tr_peer_event__Type) -> u8 {
    t.0
}
const RW13B_ERR_OFF: i32 = 0;

fn rw13b_ev(t: tr_peer_event__Type, piece: u32, offset: u32, length: u32, has: usize, active: usize) -> Rw13bEvent {
    (rw13b_t(t), RW13B_ERR_OFF, piece, offset, length, has, active, 0)
}

fn rw13b_unwrap_events(o: &Bug04Out) -> Vec<Rw13bEvent> {
    o.rich.clone()
}

// a Choke without the fast extension is published while the peer still holds its outstanding requests (the wishlist reads
// them from the callback); with the fast extension nothing is published and the requests stay
TEST_F!(SessionTest, rw13b_choke_event_sees_outstanding_requests, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let o = bug04_feed_with(this, tor, false, false, Some(5), Rw13aAct::None, &rw13a_msg(0, &[]), Rw13aAct::None);
    EXPECT_EQ!(vec![rw13b_ev(tr_peer_event__Type::ClientGotChoke, 0, 0, 0, 0, 1)], rw13b_unwrap_events(&o));
    EXPECT_TRUE!(!o.active_left);
    EXPECT_EQ!(Vec::<u8>::new(), o.out);
    let o = bug04_feed_with(this, tor, true, false, Some(5), Rw13aAct::None, &rw13a_msg(0, &[]), Rw13aAct::None);
    EXPECT_EQ!(Vec::<Rw13bEvent>::new(), rw13b_unwrap_events(&o));
    EXPECT_TRUE!(o.active_left);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// Have, Bitfield, HaveAll, HaveNone: the event order and the pieces the peer has when each is published
TEST_F!(SessionTest, rw13b_have_bitfield_have_all_none_events, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let piece_count = torr_mut(tor).piece_count() as usize;
    let mut bits = vec![0u8; piece_count.div_ceil(8)];
    bits[0] = 0b1010_0000;
    let wire = rw13a_cat(&[
        rw13a_msg(4, &[0, 0, 0, 2]),
        rw13a_msg(4, &[0, 0, 0, 2]), // twice: published once
        rw13a_msg(5, &bits),
        rw13a_msg(14, &[]),
        rw13a_msg(4, &[0, 0, 0, 3]), // already has everything: not published
        rw13a_msg(15, &[]),
        rw13a_msg(4, &[0, 0, 0, 3]),
    ]);
    let o = bug04_feed_with(this, tor, true, false, None, Rw13aAct::None, &wire, Rw13aAct::None);
    let expected = vec![
        rw13b_ev(tr_peer_event__Type::ClientGotHave, 2, 0, 0, 1, 0),
        rw13b_ev(tr_peer_event__Type::ClientGotBitfield, 0, 0, 0, 2, 0),
        rw13b_ev(tr_peer_event__Type::ClientGotHaveAll, 0, 0, 0, piece_count, 0),
        rw13b_ev(tr_peer_event__Type::ClientGotHaveNone, 0, 0, 0, 0, 0),
        rw13b_ev(tr_peer_event__Type::ClientGotHave, 3, 0, 0, 1, 0),
    ];
    EXPECT_EQ!(expected, rw13b_unwrap_events(&o));
    EXPECT_EQ!(1, o.have_count);
    // the fast-extension constructor's HaveNone is the only thing sent
    EXPECT_EQ!(rw13a_msg(15, &[]), o.out);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// Suggest, AllowedFast, Reject (fext) and the errors: events in wire order, a Reject of an outstanding request unsets it first
TEST_F!(SessionTest, rw13b_fext_events_in_wire_order, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let wire = rw13a_cat(&[
        rw13a_msg(13, &[0, 0, 0, 4]),
        rw13a_msg(17, &[0, 0, 0, 5]),
        rw13a_msg(16, &[0, 0, 0, 2, 0, 0, 0x40, 0, 0, 0, 0x40, 0]),
        rw13a_msg(16, &[0, 0, 0, 2, 0, 0, 0x40, 0, 0, 0, 0x40, 0]), // no longer outstanding: nothing
        rw13a_msg(4, &[0, 0, 0, 200]),
    ]);
    let o = bug04_feed_with(this, tor, true, false, Some(5), Rw13aAct::None, &wire, Rw13aAct::None);
    let err = (rw13b_t(tr_peer_event__Type::Error), libc::ERANGE, 0, 0, 0, 0, 0, 0);
    let expected = vec![
        rw13b_ev(tr_peer_event__Type::ClientGotSuggest, 4, 0, 0, 0, 1),
        rw13b_ev(tr_peer_event__Type::ClientGotAllowedFast, 5, 0, 0, 0, 1),
        rw13b_ev(tr_peer_event__Type::ClientGotRej, 2, 0, 0, 0, 0),
        err,
    ];
    // the Reject event carries the block's piece, offset and length; the active count is read after the request was unset
    EXPECT_EQ!(expected.len(), o.rich.len());
    for (i, e) in expected.iter().enumerate() {
        if i == 2 {
            EXPECT_EQ!((e.0, e.1, e.5, e.6), (o.rich[i].0, o.rich[i].1, o.rich[i].5, o.rich[i].6));
            EXPECT_EQ!((2, 16384, 16384), (o.rich[i].2, o.rich[i].3, o.rich[i].4));
        } else {
            EXPECT_EQ!(*e, o.rich[i]);
        }
    }
    EXPECT_TRUE!(!o.active_left);
    EXPECT_EQ!(rw13a_msg(15, &[]), o.out);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// Piece data: GotPieceData for every message (with the request still outstanding), GotBlock once the block is complete (the
// request is unset by then). A whole block in one message gives both events; the first half of a block gives GotPieceData
// only (the io then waits for more data, so the second half in the same write is not read)
TEST_F!(SessionTest, rw13b_piece_data_and_block_events, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let block = vec![0xA5u8; 16384];
    let half = vec![0x5Au8; 8192];
    let mut wire = bug04_msg(7, &[0, 0], &block);
    wire.extend_from_slice(&bug04_msg(7, &[1, 0], &half));
    let o = bug04_feed_with(this, tor, false, false, Some(0), Rw13aAct::None, &wire, Rw13aAct::None);
    let got = rw13b_unwrap_events(&o);
    let data = rw13b_t(tr_peer_event__Type::ClientGotPieceData);
    let blk = rw13b_t(tr_peer_event__Type::ClientGotBlock);
    EXPECT_EQ!(3, got.len());
    EXPECT_EQ!((data, 16384, 1), (got[0].0, got[0].4, got[0].6));
    EXPECT_EQ!((blk, 0, 0, 16384, 0), (got[1].0, got[1].2, got[1].3, got[1].4, got[1].6));
    EXPECT_EQ!((data, 8192, 0), (got[2].0, got[2].4, got[2].6));
    EXPECT_TRUE!(!got.iter().any(|e| e.0 == rw13b_t(tr_peer_event__Type::Error)));
    EXPECT_TRUE!(!o.active_left);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// a Cancel of a request the peer made is answered with a Reject on a fast-extension connection (BEP 6), not without it; a
// Cancel of a request that is not queued is not answered; no event is published for any of them
TEST_F!(SessionTest, rw13b_cancel_fext_reject_path, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
    ASSERT_TRUE!(!tor.is_null());
    let cancel_body = [0u8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0];
    let other_body = [0u8, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0x40, 0];
    let wire = rw13a_cat(&[rw13a_msg(8, &other_body), rw13a_msg(8, &cancel_body), rw13a_msg(8, &cancel_body)]);
    let o = bug04_feed_with(this, tor, true, false, None, Rw13aAct::Call(|p| p.test_push_peer_request(peer_request { index: 0, offset: 0, length: 16384 })), &wire, Rw13aAct::None);
    EXPECT_EQ!(Vec::<Rw13bEvent>::new(), o.rich);
    // constructor HaveAll (complete torrent), then exactly one Reject
    EXPECT_EQ!(rw13a_cat(&[rw13a_msg(14, &[]), rw13a_msg(16, &cancel_body)]), o.out);
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::Call(|p| p.test_push_peer_request(peer_request { index: 0, offset: 0, length: 16384 })), &rw13a_msg(8, &cancel_body), Rw13aAct::None);
    EXPECT_EQ!(Vec::<Rw13bEvent>::new(), o.rich);
    EXPECT_EQ!(rw13a_msg(5, &[0xFF, 0xFF, 0xFF, 0xFF, 0x80]), o.out);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// ut_pex: the message sent on receipt of the peer's LTEP handshake (sent[1]) and the one the timer sends (sent[2])
TEST_F!(SessionTest, rw13b_ut_pex_sent_on_receipt_of_handshake, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let theirs = rw13a_msg(20, b"\x00d1:md6:ut_pexi7eee");
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::None, &theirs, Rw13aAct::Pex);
    let sent = rw13a_split(&o.out);
    EXPECT_EQ!(3, sent.len());
    EXPECT_EQ!(rw13a_ltep_handshake(0), sent[0]);
    EXPECT_EQ!(rw13a_msg(20, b"\x07de"), sent[1]);
    EXPECT_EQ!(rw13a_msg(20, b"\x07de"), sent[2]);
    EXPECT_EQ!(Vec::<Rw13bEvent>::new(), o.rich);
    EXPECT_TRUE!(o.ut_pex_sendable);
    // a private torrent never sends ut_pex: the handshake is answered and nothing else
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// LTEP handshake: GotPort is published (port from the dictionary) before our own handshake answer is written; the
// handshake answer is the only thing sent besides ut_pex
TEST_F!(SessionTest, rw13b_ltep_handshake_port_event_then_reply, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let theirs = rw13a_msg(20, b"\x00d4:ipv44:\x0a\x00\x00\x011:md6:ut_pexi7ee1:pi6881e4:reqqi50e1:v4:Test6:yourip4:\x7f\x00\x00\x01e");
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::None, &theirs, Rw13aAct::None);
    EXPECT_EQ!(vec![(rw13b_t(tr_peer_event__Type::ClientGotPort), 0, 0, 0, 0, 0, 0, 6881)], o.rich);
    let sent = rw13a_split(&o.out);
    EXPECT_EQ!(2, sent.len());
    EXPECT_EQ!(rw13a_ltep_handshake(0), sent[0]);
    EXPECT_EQ!(rw13a_msg(20, b"\x07de"), sent[1]);
    EXPECT_TRUE!(o.ut_pex_sendable);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// ut_metadata on a magnet: the peer's handshake, a Reject from it, a Data for a piece out of range and a Request we cannot
// serve: no event is published, and the Request is answered with a Reject
TEST_F!(SessionTest, rw13b_metadata_messages_events_and_bytes, |this| {
    let tor = this.zeroTorrentMagnetInit();
    ASSERT_TRUE!(!tor.is_null());
    let wire = rw13a_cat(&[
        rw13a_msg(20, b"\x00d1:md11:ut_metadatai5ee13:metadata_sizei100ee"),
        rw13a_msg(20, b"\x03d8:msg_typei2e5:piecei0ee"),
        rw13a_msg(20, b"\x03d8:msg_typei1e5:piecei7e10:total_sizei100ee"),
        rw13a_msg(20, b"\x03d8:msg_typei0e5:piecei3ee"),
    ]);
    let o = bug04_feed_with(this, tor, false, false, None, Rw13aAct::None, &wire, Rw13aAct::None);
    EXPECT_EQ!(Vec::<Rw13bEvent>::new(), o.rich);
    let sent = rw13a_split(&o.out);
    EXPECT_EQ!(rw13a_msg(20, b"\x05d8:msg_typei2e5:piecei3ee"), *sent.last().unwrap());
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// sending a Cancel for an outstanding request publishes SentCancel (the request already unset) and writes the Cancel
TEST_F!(SessionTest, rw13b_cancel_block_request_event_and_bytes, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let o = bug04_feed_with(this, tor, false, false, Some(5), Rw13aAct::None, &[], Rw13aAct::Call(|p| {
        p.maybe_cancel_block_request(5);
        p.maybe_cancel_block_request(5); // no longer outstanding: nothing
    }));
    let got = rw13b_unwrap_events(&o);
    EXPECT_EQ!(1, got.len());
    EXPECT_EQ!((rw13b_t(tr_peer_event__Type::ClientSentCancel), 2, 16384, 16384, 0), (got[0].0, got[0].2, got[0].3, got[0].4, got[0].6));
    EXPECT_EQ!(rw13a_msg(8, &[0, 0, 0, 2, 0, 0, 0x40, 0, 0, 0, 0x40, 0]), o.out);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// request_blocks publishes one SentRequest per span (the requests set by then) after writing the Requests; a later
// check_request_timeout past the deadline cancels each (SentCancel in block order) and writes the Cancels; the events
// keep their order and the Requests and Cancels their bytes
TEST_F!(SessionTest, rw13b_request_blocks_and_timeout_events_and_bytes, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let o = bug04_feed_with(
        this,
        tor,
        false,
        false,
        None,
        Rw13aAct::Call(|p| p.set_interested(true)),
        &rw13a_msg(1, &[]),
        Rw13aAct::Call(|p| {
            tr_peer__virtual::request_blocks(p, &[tr_block_span_t { begin: 0, end: 2 }, tr_block_span_t { begin: 4, end: 5 }]);
            p.check_request_timeout(crate::utils::tr_time() + 100_000);
        }),
    );
    let got = rw13b_unwrap_events(&o);
    let sent_req = rw13b_t(tr_peer_event__Type::ClientSentRequest);
    let sent_cancel = rw13b_t(tr_peer_event__Type::ClientSentCancel);
    EXPECT_EQ!(vec![sent_req, sent_req, sent_cancel, sent_cancel, sent_cancel], got.iter().map(|e| e.0).collect::<Vec<_>>());
    // (the outstanding-request count at each Sent* event is not pinned: the consumers of SentRequest and SentCancel, the
    // wishlist's on_sent_request and on_sent_cancel, do not read the peer; the count at GotChoke, GotRej and GotBlock is)
    EXPECT_EQ!((0, 0, 32768), (got[0].2, got[0].3, got[0].4));
    EXPECT_EQ!((2, 0, 16384), (got[1].2, got[1].3, got[1].4));
    let req = |i: u32, off: u32| rw13a_msg(6, &[i.to_be_bytes(), off.to_be_bytes(), 16384u32.to_be_bytes()].concat());
    let can = |i: u32, off: u32| rw13a_msg(8, &[i.to_be_bytes(), off.to_be_bytes(), 16384u32.to_be_bytes()].concat());
    EXPECT_EQ!(rw13a_cat(&[rw13a_msg(2, &[]), req(0, 0), req(0, 16384), req(2, 0), can(0, 0), can(0, 16384), can(2, 0)]), o.out);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});
