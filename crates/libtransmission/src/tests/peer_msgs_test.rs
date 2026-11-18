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
    // SAFETY: tor is the live torrent of this test
    let tor_id = unsafe { (*tor).id() };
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
    rx.recv_timeout(std::time::Duration::from_secs(10)).expect("peer msgs created on the session thread");

    // read the first length-prefixed message off the other end of the socket pair
    test_end.set_read_timeout(Some(std::time::Duration::from_millis(100))).unwrap();
    let mut got: Vec<u8> = Vec::new();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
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
    done_rx.recv_timeout(std::time::Duration::from_secs(10)).expect("peer msgs dropped on the session thread");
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
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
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
use crate::peer_common::{tr_peer_event, tr_peer_event__Type};
use crate::peer_msgs::tr_peerMsgsImpl;
use std::sync::Mutex;

type SeenEvents = Mutex<std::collections::HashMap<usize, Vec<(u8, i32, u32)>>>;
// events per feed, keyed by the callback data value (a plain id), so the callback needs no pointer deref
static BUG04_SEEN: std::sync::OnceLock<SeenEvents> = std::sync::OnceLock::new();
static BUG04_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

fn bug04_cb(_peer: *mut (dyn tr_peerMsgs__virtual + 'static), ev: &tr_peer_event, data: *mut std::ffi::c_void) {
    let seen = BUG04_SEEN.get_or_init(Default::default);
    seen.lock().unwrap().entry(data as usize).or_default().push((ev.r#type.0, ev.err, ev.pieceIndex));
}

struct Bug04Out {
    events: Vec<(u8, i32, u32)>,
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
    // SAFETY: tor is the live torrent of this test
    let tor_id = unsafe { (*tor).id() };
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
                    let m = <dyn tr_peerMsgs__virtual>::create(&mut *tor, info, io.clone(), [0u8; 20], Some(bug04_cb), id as *mut std::ffi::c_void);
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
    rx.recv_timeout(std::time::Duration::from_secs(10)).expect("peer msgs created on the session thread");
    (&ours).write_all(wire).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(900));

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
    let (have_count, active_left, ut_pex_sendable) = orx.recv_timeout(std::time::Duration::from_secs(10)).expect("probe ran");
    let events = BUG04_SEEN.get_or_init(Default::default).lock().unwrap().remove(&id).unwrap_or_default();
    Bug04Out { events, have_count, active_left, ut_pex_sendable }
}

const BUG04_ERR: u8 = tr_peer_event__Type::Error.0;
const BUG04_REJ: u8 = tr_peer_event__Type::ClientGotRej.0;

// PW-B1: without metainfo a huge Have is ignored (the parent grows have_ to the index and sets the bit).
TEST_F!(SessionTest, bug04_entry_have_huge_without_metainfo, |this| {
    let tor = this.zeroTorrentMagnetInit();
    ASSERT_TRUE!(!tor.is_null());
    let out = bug04_feed(this, tor, false, None, &bug04_msg(4, &[0x0FFF_FFF0], &[]));
    EXPECT_EQ!(0, out.have_count);
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
});

// PW-B2: a 0x7FFFFFFF length prefix on an unknown/LTEP id is refused with EMSGSIZE before it is buffered.
TEST_F!(SessionTest, bug04_entry_message_length_cap, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    let mut wire = 0x7FFF_FFFFu32.to_be_bytes().to_vec();
    wire.push(20);
    let out = bug04_feed(this, tor, false, None, &wire);
    EXPECT_TRUE!(out.events.iter().any(|e| e.0 == BUG04_ERR && e.1 == libc::EMSGSIZE));
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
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
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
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
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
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
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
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
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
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
    // SAFETY: tor is non-null (asserted above) and live for the whole test; piece_count only reads metainfo.
    let piece_count = unsafe { (*tor).piece_count() } as usize;
    let mut bits = vec![0u8; piece_count.div_ceil(8)];
    bits[0] = 0b1010_0000;
    let out = bug04_feed(this, tor, false, None, &bug04_msg(5, &[], &bits));
    EXPECT_EQ!(2, out.have_count);
    EXPECT_TRUE!(!out.events.iter().any(|e| e.0 == BUG04_ERR));
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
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
    tr_torrentRemove(torr_mut(tor), false, None, std::ptr::null_mut());
});
