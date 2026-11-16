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

fn ltep_handshake_v_via_socketpair(this: &mut SessionTest, tor: *mut tr_torrent) -> Vec<u8> {
    let mut fds = [0i32; 2];
    // SAFETY: fds is a two-int array, as socketpair requires.
    let rc = unsafe { libc::socketpair(libc::AF_UNIX, libc::SOCK_STREAM, 0, fds.as_mut_ptr()) };
    assert_eq!(rc, 0);
    let session = this.session_;
    let tor_ptr = shim::AssertSend(tor);
    let session_ptr = shim::AssertSend(session);
    let (tx, rx) = mpsc::channel::<shim::AssertSend<shim::SharedPtr<dyn tr_peerMsgs__virtual>>>();
    let fd = fds[0];
    // Everything that touches libevent objects (timers, the io) runs on the session thread, as in the daemon.
    // SAFETY: session is live for the whole test.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move |(tor_ptr, session_ptr, tx): (shim::AssertSend<*mut tr_torrent>, shim::AssertSend<*mut tr_session>, mpsc::Sender<shim::AssertSend<shim::SharedPtr<dyn tr_peerMsgs__virtual>>>)| {
                let (tor, session) = (tor_ptr.into_inner(), session_ptr.into_inner());
                let addr = tr_socket_address::from_string(b"127.0.0.1:51413").unwrap();
                let info = shim::make_shared(tr_peer_info::new__2(addr.address().clone(), 0, TR_PEER_FROM_INCOMING, Box::new(|| tr_port::from_host(51413))));
                // SAFETY: session and tor are live; the io is owned by the peer msgs created below.
                let msgs = unsafe {
                    let socket = tr_peer_socket::new__2(&*session, &addr, fd);
                    let io = tr_peerIo::new_incoming(session, &mut (*session).top_bandwidth_ as *mut tr_bandwidth, socket);
                    (*io.get()).set_supports_ltep(true);
                    <dyn tr_peerMsgs__virtual>::create(&mut *tor, info, io, [0u8; 20], None, std::ptr::null_mut())
                };
                tx.send(shim::AssertSend(msgs)).unwrap();
            },
            ((tor_ptr, session_ptr, tx),),
        );
    }
    let msgs = rx.recv_timeout(std::time::Duration::from_secs(10)).expect("peer msgs created on the session thread");

    // read the first length-prefixed message off the other end of the socket pair
    let mut got: Vec<u8> = Vec::new();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let mut v: Vec<u8> = Vec::new();
    while std::time::Instant::now() < deadline {
        let mut pfd = libc::pollfd { fd: fds[1], events: libc::POLLIN, revents: 0 };
        // SAFETY: pfd is one valid pollfd.
        let n = unsafe { libc::poll(&mut pfd, 1, 100) };
        if n <= 0 {
            continue;
        }
        let mut buf = [0u8; 4096];
        // SAFETY: buf is writable for buf.len() bytes.
        let r = unsafe { libc::read(fds[1], buf.as_mut_ptr() as *mut std::ffi::c_void, buf.len()) };
        if r <= 0 {
            break;
        }
        got.extend_from_slice(&buf[..r as usize]);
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
        tr_session::run_in_session_thread(session, move |(msgs, done_tx): (shim::AssertSend<shim::SharedPtr<dyn tr_peerMsgs__virtual>>, mpsc::Sender<()>)| {
            drop(msgs);
            done_tx.send(()).unwrap();
        }, ((msgs, done_tx),));
    }
    done_rx.recv_timeout(std::time::Duration::from_secs(10)).expect("peer msgs dropped on the session thread");
    // SAFETY: fds[1] is our end of the pair and is closed once.
    unsafe { libc::close(fds[1]) };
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
    tr_torrentRemove(tor, false, None, std::ptr::null_mut());
});
