// RW-15b golden tests (not translated from upstream; no line format, no ledger row): they pin what the swarm does with
// the events of a real peer (handshake done ok or failed, bitfield, have, choke, unchoke, piece data and block, error,
// LTEP port) as seen from outside: the bytes our client writes to the remote end and the peer-manager facade (peer
// stats, torrent stats, connected peers). The remote end is a socket pair handed to the peer manager as an incoming
// connection; the test plays the remote peer. They pass unchanged before and after the event queue drain.
use super::test_fixtures::*;
use crate::error::tr_error;
use crate::net::*;
use crate::peer_mgr::*;
use crate::peer_socket::tr_peer_socket;
use crate::session::*;
use crate::shim::gtest::*;
use crate::torrent::*;
use crate::transmission::*;
use crate::*;
use std::io::{Read, Write};
use std::os::unix::io::IntoRawFd;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

const BLOCK: u32 = 16384;
const WAIT: Duration = Duration::from_secs(10);

const CHOKE: u8 = 0;
const UNCHOKE: u8 = 1;
const INTERESTED: u8 = 2;
const HAVE: u8 = 4;
const BITFIELD: u8 = 5;
const REQUEST: u8 = 6;
const PIECE: u8 = 7;
const CANCEL: u8 = 8;
const LTEP: u8 = 20;

fn on_session<T: Send + 'static>(session: usize, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel::<T>();
    // SAFETY: session is the live session of the fixture; the call blocks on rx below until the closure has run.
    unsafe {
        tr_session::run_in_session_thread(
            session as *mut tr_session,
            move || {
                let _ = tx.send(f());
            },
            (),
        )
    };
    rx.recv_timeout(Duration::from_secs(20))
        .expect("session thread did not run the closure")
}

fn poll(mut f: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    f()
}

// A paused torrent of four pieces of one block each, all zeros, so every piece a test delivers verifies.
fn small_torrent(this: &mut SessionTest, name: &[u8]) -> *mut tr_torrent {
    let zero_block_sha1: [u8; 20] = [
        0x89, 0x72, 0x56, 0xb6, 0x70, 0x9e, 0x1a, 0x4d, 0xa9, 0xda, 0xba, 0x92, 0xb6, 0xbd, 0xe3,
        0x9c, 0xcf, 0xcc, 0xd8, 0xc1,
    ];
    let mut benc: Vec<u8> = b"d4:infod6:lengthi65536e4:name".to_vec();
    benc.extend_from_slice(format!("{}:", name.len()).as_bytes());
    benc.extend_from_slice(name);
    benc.extend_from_slice(b"12:piece lengthi16384e6:pieces80:");
    for _ in 0..4 {
        benc.extend_from_slice(&zero_block_sha1);
    }
    benc.extend_from_slice(b"ee");
    let mut ctor = tr_ctorNew(this.session());
    let mut error = tr_error::new();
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
    tor
}

fn start(this: &mut SessionTest, tor: *mut tr_torrent) {
    // SAFETY: tor is the live fixture torrent with no reference to it live (the fn's contract)
    unsafe { tr_torrentStart(tor) };
    let addr = tor as usize;
    let session = this.session_ as usize;
    let running = move || {
        // SAFETY: addr is the live torrent (owned by the session); the closure runs on the session thread.
        on_session(session, move || unsafe {
            (*(addr as *mut tr_torrent)).is_running()
        })
    };
    assert!(poll(running), "torrent did not start");
}

fn remove(this: &mut SessionTest, tor: *mut tr_torrent) {
    let id = tr_torrentId(torr(tor));
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
    let sess = this.session();
    assert!(poll(|| tr_torrentFindFromId(sess, id).is_none()));
}

/// The test's end of a peer connection: it plays the remote peer.
struct Remote {
    s: UnixStream,
    buf: Vec<u8>,
    eof: bool,
    port: u16,
}

const RESERVED_NONE: [u8; 8] = [0; 8];
const RESERVED_LTEP: [u8; 8] = [0, 0, 0, 0, 0, 0x10, 0, 0];

impl Remote {
    /// Hands a socket pair to the peer manager as an incoming connection from 127.0.0.1:`port` and writes a plaintext
    /// handshake for `hash`.
    fn connect(session: usize, hash: &[u8; 20], port: u16, reserved: [u8; 8]) -> Remote {
        let (ours, theirs) = UnixStream::pair().unwrap();
        theirs.set_nonblocking(true).unwrap();
        let fd = theirs.into_raw_fd();
        on_session(session, move || {
            let session = session as *mut tr_session;
            let addr =
                tr_socket_address::from_string(format!("127.0.0.1:{port}").as_bytes()).unwrap();
            // SAFETY: session is the live fixture session and this runs on its thread; fd is a fresh socket the peer socket owns.
            unsafe {
                let socket = tr_peer_socket::new__2(&*session, &addr, fd);
                tr_session::addIncoming(session, socket);
            }
        });
        ours.set_read_timeout(Some(Duration::from_millis(50)))
            .unwrap();
        let mut r = Remote {
            s: ours,
            buf: Vec::new(),
            eof: false,
            port,
        };
        let mut hs = vec![19u8];
        hs.extend_from_slice(b"BitTorrent protocol");
        hs.extend_from_slice(&reserved);
        hs.extend_from_slice(hash);
        hs.extend_from_slice(format!("-RW15B-{port:013}").as_bytes());
        r.s.write_all(&hs).unwrap();
        r
    }

    fn pump(&mut self) {
        let mut tmp = [0u8; 65536];
        match self.s.read(&mut tmp) {
            Ok(0) => self.eof = true,
            Ok(n) => self.buf.extend_from_slice(&tmp[..n]),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => self.eof = true,
        }
    }

    /// Our client's handshake reply (68 bytes).
    fn handshake(&mut self) -> Vec<u8> {
        let deadline = Instant::now() + WAIT;
        while self.buf.len() < 68 && !self.eof && Instant::now() < deadline {
            self.pump();
        }
        assert!(self.buf.len() >= 68, "no handshake reply");
        self.buf.drain(..68).collect()
    }

    /// The complete messages read so far (keep-alives skipped).
    fn take_msgs(&mut self) -> Vec<(u8, Vec<u8>)> {
        let mut out = Vec::new();
        loop {
            if self.buf.len() < 4 {
                break;
            }
            let len = u32::from_be_bytes(self.buf[..4].try_into().unwrap()) as usize;
            if self.buf.len() < 4 + len {
                break;
            }
            let msg: Vec<u8> = self.buf.drain(..4 + len).skip(4).collect();
            if len > 0 {
                out.push((msg[0], msg[1..].to_vec()));
            }
        }
        out
    }

    /// Reads messages until `done` holds for all of them read in this call (or the wait ends); returns them in order.
    fn wait_for(&mut self, mut done: impl FnMut(&[(u8, Vec<u8>)]) -> bool) -> Vec<(u8, Vec<u8>)> {
        let deadline = Instant::now() + WAIT;
        let mut all = Vec::new();
        loop {
            all.extend(self.take_msgs());
            if done(&all) || self.eof || Instant::now() >= deadline {
                return all;
            }
            self.pump();
        }
    }

    fn wait_eof(&mut self) -> bool {
        let deadline = Instant::now() + WAIT;
        while !self.eof && Instant::now() < deadline {
            self.pump();
        }
        self.eof
    }

    fn send(&mut self, id: u8, payload: &[u8]) {
        let mut v = ((payload.len() + 1) as u32).to_be_bytes().to_vec();
        v.push(id);
        v.extend_from_slice(payload);
        self.s.write_all(&v).unwrap();
    }

    fn send_piece(&mut self, piece: u32) {
        let mut p = piece.to_be_bytes().to_vec();
        p.extend_from_slice(&0u32.to_be_bytes());
        p.extend(std::iter::repeat_n(0u8, BLOCK as usize));
        self.send(PIECE, &p);
    }
}

fn count(msgs: &[(u8, Vec<u8>)], id: u8) -> usize {
    msgs.iter().filter(|m| m.0 == id).count()
}

/// The (index, begin, length) of every Request in `msgs`, in wire order.
fn requests(msgs: &[(u8, Vec<u8>)]) -> Vec<(u32, u32, u32)> {
    msgs.iter()
        .filter(|m| m.0 == REQUEST)
        .map(|m| {
            let w = |i: usize| u32::from_be_bytes(m.1[i..i + 4].try_into().unwrap());
            (w(0), w(4), w(8))
        })
        .collect()
}

fn sorted(mut v: Vec<(u32, u32, u32)>) -> Vec<(u32, u32, u32)> {
    v.sort_unstable();
    v
}

fn position(msgs: &[(u8, Vec<u8>)], id: u8, payload: &[u8]) -> Option<usize> {
    msgs.iter().position(|m| m.0 == id && m.1 == payload)
}

fn hash_of(tor: *mut tr_torrent) -> [u8; 20] {
    *torr(tor).info_hash()
}

/// `f` over the peer stats of the peer connected from 127.0.0.1:`port`, if it is connected.
fn stat_of<T>(tor: *mut tr_torrent, port: u16, f: impl Fn(&tr_peer_stat) -> T) -> Option<T> {
    tr_peerMgrPeerStats(torr(tor))
        .iter()
        .find(|s| s.port == port)
        .map(f)
}

fn connected(tor: *mut tr_torrent) -> u16 {
    tor_stat(tor).peersConnected
}

fn block_req(piece: u32) -> (u32, u32, u32) {
    (piece, 0, BLOCK)
}

// Handshake done: an unknown info hash and a paused torrent add no peer and close the connection; a good handshake on a
// running torrent adds one incoming peer to that torrent's swarm, choked and not interesting yet.
TEST_F!(SessionTest, rw15b_handshake_done_ok_and_failures, |this| {
    let tor = small_torrent(this, b"rw15b-a");
    let paused = small_torrent(this, b"rw15b-b");
    start(this, tor);
    let session = this.session_ as usize;

    let mut unknown = Remote::connect(session, &[0x55; 20], 40001, RESERVED_NONE);
    EXPECT_TRUE!(unknown.wait_eof());
    EXPECT_EQ!(0usize, tr_peerMgrPeerStats(torr(tor)).len());

    let mut to_paused = Remote::connect(session, &hash_of(paused), 40002, RESERVED_NONE);
    EXPECT_TRUE!(to_paused.wait_eof());
    EXPECT_EQ!(0usize, tr_peerMgrPeerStats(torr(paused)).len());
    EXPECT_EQ!(0u16, connected(paused));

    let mut r = Remote::connect(session, &hash_of(tor), 40003, RESERVED_NONE);
    let reply = r.handshake();
    EXPECT_EQ!(&b"\x13BitTorrent protocol"[..], &reply[..20]);
    EXPECT_EQ!(&hash_of(tor)[..], &reply[28..48]);
    ASSERT_TRUE!(poll(|| connected(tor) == 1));
    EXPECT_EQ!(
        1u16,
        tor_stat(tor).peersFrom[TR_PEER_FROM_INCOMING.0 as usize]
    );
    let st = stat_of(tor, r.port, |s| {
        (
            s.isIncoming,
            s.from,
            s.clientIsChoked,
            s.clientIsInterested,
            s.peerIsChoked,
            s.progress,
        )
    });
    EXPECT_EQ!(
        Some((true, TR_PEER_FROM_INCOMING.0, true, false, true, 0.0f32)),
        st
    );
    EXPECT_FALSE!(r.eof);

    remove(this, tor);
    remove(this, paused);
});

// Bitfield and Have update the peer's pieces and make us interested; Unchoke lets the swarm hand out the blocks the peer
// has; Choke (no fast extension) drops them and gives them back to the wishlist, so the next Unchoke requests the same
// blocks again; a Piece completes its piece (block counted for the peer, bytes downloaded, Have sent to the peer).
TEST_F!(
    SessionTest,
    rw15b_bitfield_have_choke_unchoke_piece,
    |this| {
        let tor = small_torrent(this, b"rw15b-c");
        start(this, tor);
        let session = this.session_ as usize;
        let mut r = Remote::connect(session, &hash_of(tor), 40011, RESERVED_NONE);
        r.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 1));
        let port = r.port;
        let progress = move || stat_of(tor, port, |s| s.progress);

        r.send(BITFIELD, &[0b1010_0000]); // pieces 0 and 2
        ASSERT_TRUE!(poll(|| progress() == Some(0.5)));
        EXPECT_EQ!(2 * BLOCK as u64, tr_peerMgrGetDesiredAvailable(torr(tor)));
        let msgs = r.wait_for(|m| count(m, INTERESTED) > 0);
        EXPECT_EQ!(1usize, count(&msgs, INTERESTED));
        ASSERT_TRUE!(poll(
            || stat_of(tor, port, |s| s.clientIsInterested) == Some(true)
        ));

        r.send(HAVE, &1u32.to_be_bytes());
        ASSERT_TRUE!(poll(|| progress() == Some(0.75)));
        EXPECT_EQ!(3 * BLOCK as u64, tr_peerMgrGetDesiredAvailable(torr(tor)));

        r.send(UNCHOKE, &[]);
        let msgs = r.wait_for(|m| requests(m).len() >= 3);
        EXPECT_EQ!(
            vec![block_req(0), block_req(1), block_req(2)],
            sorted(requests(&msgs))
        );
        ASSERT_TRUE!(poll(|| stat_of(tor, port, |s| (
            s.clientIsChoked,
            s.activeReqsToPeer
        )) == Some((false, 3))));

        r.send(CHOKE, &[]);
        ASSERT_TRUE!(poll(|| stat_of(tor, port, |s| (
            s.clientIsChoked,
            s.activeReqsToPeer
        )) == Some((true, 0))));

        r.send(UNCHOKE, &[]);
        let msgs = r.wait_for(|m| requests(m).len() >= 3);
        EXPECT_EQ!(
            vec![block_req(0), block_req(1), block_req(2)],
            sorted(requests(&msgs))
        );
        ASSERT_TRUE!(poll(|| stat_of(tor, port, |s| (
            s.clientIsChoked,
            s.activeReqsToPeer
        )) == Some((false, 3))));

        r.send_piece(0);
        ASSERT_TRUE!(poll(|| stat_of(tor, port, |s| (
            s.blocksToClient,
            s.activeReqsToPeer
        )) == Some((1, 2))));
        ASSERT_TRUE!(poll(|| tor_stat(tor).haveValid == BLOCK as u64));
        EXPECT_EQ!(BLOCK as u64, tor_stat(tor).downloadedEver);
        let msgs = r.wait_for(|m| position(m, HAVE, &0u32.to_be_bytes()).is_some());
        EXPECT_TRUE!(position(&msgs, HAVE, &0u32.to_be_bytes()).is_some());
        EXPECT_EQ!(2 * BLOCK as u64, tr_peerMgrGetDesiredAvailable(torr(tor)));
        EXPECT_FALSE!(r.eof);

        remove(this, tor);
    }
);

// A block from one peer cancels the request another peer holds for it: the swarm handles the block event, the other
// peer writes a Cancel (before the Have of the completed piece) and counts it, and keeps its other requests.
TEST_F!(
    SessionTest,
    rw15b_got_block_cancels_other_peers_request,
    |this| {
        let tor = small_torrent(this, b"rw15b-d");
        start(this, tor);
        let session = this.session_ as usize;
        let mut b = Remote::connect(session, &hash_of(tor), 40021, RESERVED_NONE);
        b.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 1));
        b.send(BITFIELD, &[0b1111_0000]);
        b.wait_for(|m| count(m, INTERESTED) > 0);
        b.send(UNCHOKE, &[]);
        let msgs = b.wait_for(|m| requests(m).len() >= 4);
        EXPECT_EQ!(
            vec![block_req(0), block_req(1), block_req(2), block_req(3)],
            sorted(requests(&msgs))
        );
        let bport = b.port;
        ASSERT_TRUE!(poll(
            || stat_of(tor, bport, |s| s.activeReqsToPeer) == Some(4)
        ));

        let mut a = Remote::connect(session, &hash_of(tor), 40022, RESERVED_NONE);
        a.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 2));
        a.send_piece(2);

        let cancel: Vec<u8> =
            [2u32.to_be_bytes(), 0u32.to_be_bytes(), BLOCK.to_be_bytes()].concat();
        let msgs = b.wait_for(|m| position(m, HAVE, &2u32.to_be_bytes()).is_some());
        let at_cancel = position(&msgs, CANCEL, &cancel);
        let at_have = position(&msgs, HAVE, &2u32.to_be_bytes());
        EXPECT_TRUE!(at_cancel.is_some());
        EXPECT_TRUE!(at_have.is_some());
        EXPECT_TRUE!(at_cancel < at_have);
        EXPECT_EQ!(1usize, count(&msgs, CANCEL));
        let aport = a.port;
        ASSERT_TRUE!(poll(|| stat_of(tor, aport, |s| s.blocksToClient) == Some(1)));
        ASSERT_TRUE!(poll(|| stat_of(tor, bport, |s| (
            s.cancelsToPeer,
            s.activeReqsToPeer,
            s.blocksToClient
        )) == Some((1, 3, 0))));
        ASSERT_TRUE!(poll(|| tor_stat(tor).haveValid == BLOCK as u64));
        EXPECT_EQ!(BLOCK as u64, tor_stat(tor).downloadedEver);
        EXPECT_FALSE!(a.eof || b.eof);

        remove(this, tor);
    }
);

// Error events: an oversize message (EMSGSIZE) and a hang-up (ENOTCONN) each mark the peer for disconnection and the
// swarm drops it; the other peer stays.
TEST_F!(
    SessionTest,
    rw15b_error_events_disconnect_the_peer,
    |this| {
        let tor = small_torrent(this, b"rw15b-e");
        start(this, tor);
        let session = this.session_ as usize;
        let mut stay = Remote::connect(session, &hash_of(tor), 40031, RESERVED_NONE);
        stay.handshake();
        let mut big = Remote::connect(session, &hash_of(tor), 40032, RESERVED_NONE);
        big.handshake();
        let mut gone = Remote::connect(session, &hash_of(tor), 40033, RESERVED_NONE);
        gone.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 3));

        big.s.write_all(&[0x01, 0, 0, 0, PIECE]).unwrap(); // 16 MiB Piece: over the limit as soon as its length is read
        EXPECT_TRUE!(big.wait_eof());
        ASSERT_TRUE!(poll(
            || connected(tor) == 2 && stat_of(tor, 40032, |_| ()).is_none()
        ));

        drop(gone);
        ASSERT_TRUE!(poll(
            || connected(tor) == 1 && stat_of(tor, 40033, |_| ()).is_none()
        ));
        EXPECT_TRUE!(stat_of(tor, 40031, |_| ()).is_some());
        EXPECT_FALSE!(stay.eof);

        remove(this, tor);
    }
);

// LTEP handshake with a listen port: the swarm moves the incoming peer's info to its listen address (GotPort), so the
// connected peers list shows that port and the known pool counts it.
TEST_F!(
    SessionTest,
    rw15b_ltep_port_event_sets_listen_port,
    |this| {
        let tor = small_torrent(this, b"rw15b-f");
        start(this, tor);
        let session = this.session_ as usize;
        let mut r = Remote::connect(session, &hash_of(tor), 40041, RESERVED_LTEP);
        r.handshake();
        ASSERT_TRUE!(poll(|| connected(tor) == 1));
        let ports = || -> Vec<u16> {
            tr_peerMgrGetPeers(torr(tor), TR_AF_INET.0, TR_PEERS_CONNECTED, 50)
                .iter()
                .map(|p| p.socket_address.port().host())
                .collect()
        };
        let before = ports();
        let known_before = tor_stat(tor).knownPeersFrom;
        EXPECT_EQ!(1usize, before.len());
        EXPECT_NE!(Some(&6881u16), before.first());

        let mut ltep = vec![0u8];
        ltep.extend_from_slice(b"d1:md6:ut_pexi1ee1:pi6881ee");
        r.send(LTEP, &ltep);
        ASSERT_TRUE!(poll(|| ports() == vec![6881u16]));
        let known_after = tor_stat(tor).knownPeersFrom;
        EXPECT_EQ!(
            known_before[TR_PEER_FROM_INCOMING.0 as usize] + 1,
            known_after[TR_PEER_FROM_INCOMING.0 as usize]
        );
        EXPECT_EQ!(1u16, connected(tor));
        EXPECT_FALSE!(r.eof);

        remove(this, tor);
    }
);

// RW-15c golden tests: a child module, so they reuse the harness above (A75, D-8120).
#[path = "rw15c_regress.rs"]
mod rw15c_regress;

// RW-15d golden tests: a child module, so they reuse the harness above (A78, D-8410).
#[path = "rw15d_regress.rs"]
mod rw15d_regress;

// RW-15e golden tests: a child module, so they reuse the harness above (A82, RW-15e phase 1).
#[path = "rw15e_regress.rs"]
mod rw15e_regress;

// RW-15f golden tests: a child module, so they reuse the harness above (A86, RW-15f step 1).
#[path = "rw15f_regress.rs"]
mod rw15f_regress;
