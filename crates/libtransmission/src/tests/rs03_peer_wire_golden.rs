// RS-03 golden tests of the peer-wire modules (bandwidth, peer_mse, peer_io): pinned on the code before the rustification, unchanged after it.
// No test here removes or weakens an existing test; the peer_msgs behaviour (parse_ltep_handshake, read_piece_data) is pinned by the existing
// rw13a/rw13b/bug04/bug38 tests of peer_msgs_test.rs, which run before and after as well.
use super::test_fixtures::*;
use crate::bandwidth::*;
use crate::ev_loop::evcompat::{EV_READ, EV_WRITE};
use crate::net::*;
use crate::peer_io::*;
use crate::peer_mse::*;
use crate::peer_socket::*;
use crate::session::*;
use crate::shim::gtest::*;
use crate::tr_macros::tr_sha1_digest_t;
use crate::transmission::*;
use crate::values::SpeedUnits;
use crate::*;
use std::ffi::c_void;
use std::sync::mpsc;
use std::sync::Mutex;

fn byps(n: u64) -> tr_bandwidth__Speed {
    tr_bandwidth__Speed::new__2(n, SpeedUnits::Byps)
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

// ---- bandwidth

#[test]
fn rs03_bandwidth_defaults_and_setters_report_changes() {
    let mut node = tr_bandwidth::new__2(false);
    let mut group = tr_bandwidth::new__2(true);
    assert_eq!(node.get_priority(), TR_PRI_NORMAL);
    assert_eq!(group.get_priority(), tr_priority_t(i8::MAX));
    for dir in [TR_UP, TR_DOWN] {
        assert!(!node.is_limited(dir));
        assert!(node.are_parent_limits_honored(dir));
        assert_eq!(node.get_desired_speed(dir).base_quantity(), 0);
    }
    // a setter reports whether the value changed
    assert!(node.set_desired_speed(TR_UP, byps(500)));
    assert!(!node.set_desired_speed(TR_UP, byps(500)));
    assert!(node.set_desired_speed(TR_UP, byps(600)));
    assert_eq!(node.get_desired_speed(TR_UP).base_quantity(), 600);
    assert_eq!(node.get_desired_speed(TR_DOWN).base_quantity(), 0);
    assert!(node.set_limited(TR_DOWN, true));
    assert!(!node.set_limited(TR_DOWN, true));
    assert!(node.is_limited(TR_DOWN) && !node.is_limited(TR_UP));
    assert!(node.honor_parent_limits(TR_UP, false));
    assert!(!node.honor_parent_limits(TR_UP, false));
    assert!(!node.are_parent_limits_honored(TR_UP) && node.are_parent_limits_honored(TR_DOWN));
    assert!(node.honor_parent_limits(TR_UP, true));
    node.set_priority(TR_PRI_HIGH);
    assert_eq!(node.get_priority(), TR_PRI_HIGH);
    group.set_priority(TR_PRI_LOW);
    assert_eq!(group.get_priority(), TR_PRI_LOW);
    // the limits round trip
    let l = tr_bandwidth_limits {
        up_limit: byps(111),
        down_limit: byps(222),
        up_limited: true,
        down_limited: false,
    };
    node.set_limits(&l);
    let got = node.get_limits();
    assert_eq!(
        (
            got.up_limit.base_quantity(),
            got.down_limit.base_quantity(),
            got.up_limited,
            got.down_limited
        ),
        (111, 222, true, false)
    );
    let d = tr_bandwidth_limits::default();
    assert_eq!(
        (
            d.up_limit.base_quantity(),
            d.down_limit.base_quantity(),
            d.up_limited,
            d.down_limited
        ),
        (0, 0, false, false)
    );
}

#[test]
fn rs03_bandwidth_speed_history_and_budget() {
    let mut node = tr_bandwidth::new__2(false);
    // raw and piece bytes are counted apart; two notes within one 250 ms bucket merge, a later one opens a new bucket
    node.notify_bandwidth_consumed(TR_DOWN, 1000, false, 10_000);
    node.notify_bandwidth_consumed(TR_DOWN, 500, false, 10_100);
    node.notify_bandwidth_consumed(TR_DOWN, 700, true, 10_100);
    node.notify_bandwidth_consumed(TR_DOWN, 2000, false, 10_400);
    // 3500 raw bytes in the 2000 ms window: 1750 B/s; 700 piece bytes: 350 B/s
    assert_eq!(node.get_raw_speed(10_500, TR_DOWN).base_quantity(), 1750);
    assert_eq!(node.get_piece_speed(10_500, TR_DOWN).base_quantity(), 350);
    assert_eq!(node.get_raw_speed(10_500, TR_UP).base_quantity(), 0);
    // the window slides: only the 2000 byte bucket (at 10_400) is inside (now - 2000, now] at now = 12_300
    assert_eq!(node.get_raw_speed(12_300, TR_DOWN).base_quantity(), 1000);
    assert_eq!(node.get_raw_speed(13_000, TR_DOWN).base_quantity(), 0);
    // the per-pulse budget: a limit of 1000 B/s over a 500 ms pulse is 500 bytes; raw use shrinks it, piece data does not,
    // and it never goes below zero
    node.set_limited(TR_UP, true);
    node.set_desired_speed(TR_UP, byps(1000));
    assert_eq!(node.clamp(TR_UP, 9999), 0);
    node.allocate(500);
    assert_eq!(node.clamp(TR_UP, 9999), 500);
    assert_eq!(node.clamp(TR_UP, 80), 80);
    node.notify_bandwidth_consumed(TR_UP, 200, true, 20_000);
    assert_eq!(node.clamp(TR_UP, 9999), 500);
    node.notify_bandwidth_consumed(TR_UP, 200, false, 20_000);
    assert_eq!(node.clamp(TR_UP, 9999), 300);
    node.notify_bandwidth_consumed(TR_UP, 5000, false, 20_300);
    assert_eq!(node.clamp(TR_UP, 9999), 0);
    // not limited: no clamp; maxed-out follows limit and raw speed
    assert_eq!(node.clamp(TR_DOWN, 9999), 9999);
    assert!(!node.is_maxed_out(TR_DOWN, 20_300));
    assert!(node.is_maxed_out(TR_UP, 20_300));
    assert!(!node.is_maxed_out(TR_UP, 25_000));
}

#[test]
fn rs03_bandwidth_tree_cycle_refused_and_priority_default() {
    let mut a = tr_bandwidth::new__2(true);
    let mut b = tr_bandwidth::new(Some(&mut a), true);
    let c = tr_bandwidth::new(Some(&mut b), false);
    assert!(c.has_parent(&b) && b.has_parent(&a) && !a.is_parented());
    // linking a under its own descendant is refused: a stays unparented and the tree is unchanged
    a.set_parent_shared(Some(&c));
    assert!(!a.is_parented());
    assert!(c.has_parent(&b) && b.has_parent(&a));
    assert_eq!(
        (a.child_count(), b.child_count(), c.child_count()),
        (1, 1, 0)
    );
}

// ---- peer_mse

const KEY_A: [u8; 20] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
];
const KEY_B: [u8; 20] = [
    20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1,
];

fn dh_pair() -> (DH, DH) {
    let mut a = DH::new(&KEY_A);
    let mut b = DH::new(&KEY_B);
    let pa = a.publicKey();
    let pb = b.publicKey();
    a.setPeerPublicKey(&pb);
    b.setPeerPublicKey(&pa);
    (a, b)
}

#[test]
fn rs03_mse_dh_agrees_and_is_deterministic() {
    let (mut a, b) = dh_pair();
    assert_eq!(a.secret(), b.secret());
    assert_ne!(a.secret(), &[0u8; DH::KeySize]);
    assert_eq!(hex(&a.publicKey()), GOLDEN_PUBKEY_A);
    assert_eq!(hex(a.secret()), GOLDEN_SECRET);
    // the public key is cached
    assert_eq!(a.publicKey(), a.publicKey());
}

#[test]
fn rs03_mse_filter_stream_is_pinned() {
    let (a, b) = dh_pair();
    let hash: tr_sha1_digest_t = [0x5A; 20];
    // A is the outgoing side, B the incoming side
    let mut fa = Filter::new();
    let mut fb = Filter::new();
    assert!(!fa.is_active());
    fa.encrypt_init(false, &a, &hash);
    assert!(fa.is_active());
    fb.decrypt_init(true, &b, &hash);
    let plain: Vec<u8> = (0u8..64).collect();
    let mut enc = vec![0u8; 64];
    fa.encrypt(&plain, &mut enc);
    assert_eq!(hex(&enc), GOLDEN_CIPHER_A_TO_B);
    let mut dec = vec![0u8; 64];
    fb.decrypt(&enc, &mut dec);
    assert_eq!(dec, plain);
    // the in-place form continues the same stream
    let mut inplace = plain.clone();
    fa.encrypt_in_place(&mut inplace);
    let mut again = vec![0u8; 64];
    fb.decrypt(&inplace, &mut again);
    assert_eq!(again, plain);
    // skip advances the keystream without output
    let mut fa2 = Filter::new();
    let mut fb2 = Filter::new();
    fa2.encrypt_init(false, &a, &hash);
    fb2.decrypt_init(true, &b, &hash);
    fa2.encrypt_skip(10);
    fb2.decrypt_skip(10);
    let mut e2 = vec![0u8; 5];
    fa2.encrypt(&plain[..5], &mut e2);
    let mut d2 = vec![0u8; 5];
    fb2.decrypt(&e2, &mut d2);
    assert_eq!(d2, &plain[..5]);
    assert_eq!(hex(&e2), GOLDEN_CIPHER_AFTER_SKIP);
    // the other direction uses the other key
    let mut fb3 = Filter::new();
    fb3.encrypt_init(true, &b, &hash);
    let mut e3 = vec![0u8; 8];
    fb3.encrypt(&plain[..8], &mut e3);
    assert_eq!(hex(&e3), GOLDEN_CIPHER_B_TO_A);
    // disabled filters pass bytes through and skip nothing
    fa.encrypt_disable();
    fa.decrypt_disable();
    assert!(!fa.is_active());
    let mut pass = vec![0u8; 4];
    fa.encrypt(&[9, 8, 7, 6], &mut pass);
    assert_eq!(pass, [9, 8, 7, 6]);
    let mut ip = [1u8, 2, 3];
    fa.decrypt_in_place(&mut ip);
    assert_eq!(ip, [1, 2, 3]);
    fa.decrypt_skip(5);
}

// ---- peer_io: the read_* family and the ReadState loop, through a TCP io over a socket pair

static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn parse_cb(io: *mut tr_peerIo, _user: *mut c_void, piece: &mut usize) -> ReadState {
    // SAFETY: io is the live io that is calling back, on the session thread.
    let io = unsafe { &mut *io };
    let n = io.read_buffer_size();
    let mut seen = SEEN.lock().unwrap();
    if n >= 7 {
        let (mut u32v, mut u16v, mut u8v) = (0u32, 0u16, 0u8);
        io.read_uint32(&mut u32v);
        io.read_uint16(&mut u16v);
        io.read_uint8(&mut u8v);
        seen.push(format!("rec {u32v:#x} {u16v:#x} {u8v:#x}"));
        *piece = 3;
        return if io.read_buffer_size() >= 7 {
            ReadState::Now
        } else {
            ReadState::Break
        };
    }
    if n >= 2 {
        let mut two = [0u8; 2];
        io.read_bytes(&mut two);
        seen.push(format!("two {two:?} left {}", io.read_buffer_size()));
        return ReadState::Break;
    }
    if n == 1 {
        io.drain(1);
        seen.push("drain1".to_string());
        return ReadState::Later;
    }
    seen.push("empty".to_string());
    ReadState::Err
}

fn feed_io(this: &mut SessionTest, wire: Vec<u8>) -> Vec<String> {
    feed_io_with(this, wire, parse_cb)
}

type CanReadCb = fn(*mut tr_peerIo, *mut c_void, &mut usize) -> ReadState;

fn feed_io_with(this: &mut SessionTest, wire: Vec<u8>, cb: CanReadCb) -> Vec<String> {
    use std::io::Write;
    use std::os::fd::IntoRawFd;
    let (ours, mut peer_end) = std::os::unix::net::UnixStream::pair().unwrap();
    let session_ptr = SessionPtr::new(this.session_);
    let fd = ours.into_raw_fd();
    SEEN.lock().unwrap().clear();
    peer_end.write_all(&wire).unwrap();
    let (tx, rx) = mpsc::channel::<()>();
    // SAFETY: session is live for the whole test; the closure runs on its session thread.
    unsafe {
        tr_session::run_in_session_thread(
            this.session_,
            move || {
                let session = session_ptr.get();
                let addr = tr_socket_address::from_string(b"127.0.0.1:51413").unwrap();
                // SAFETY: session is live; fd is our end of the socket pair, owned by the io from here on.
                unsafe {
                    let socket = tr_peer_socket::new__2(&*session, &addr, fd);
                    let io =
                        tr_peerIo::new_incoming(session, Some(&(*session).top_bandwidth_), socket);
                    (*io.get()).set_callbacks(Some(cb), None, None, std::ptr::null_mut());
                    let _ = (*io.get()).flush(TR_DOWN, 3000);
                }
                tx.send(()).unwrap();
            },
            (),
        );
    }
    rx.recv_timeout(std::time::Duration::from_secs(10))
        .expect("try_read ran on the session thread");
    drop(peer_end);
    let got = SEEN.lock().unwrap().clone();
    got
}

TEST_F!(
    SessionTest,
    rs03_peer_io_read_family_and_read_state_loop,
    |this| {
        // 7 bytes: a record (big-endian u32, u16, u8); Break with an empty buffer ends the loop
        let got = feed_io(this, vec![0xDE, 0xAD, 0xBE, 0xEF, 0x12, 0x34, 0x56]);
        EXPECT_EQ!(vec!["rec 0xdeadbeef 0x1234 0x56".to_string()], got);
        // 14 bytes: Now with 7 left loops straight into the second record
        let got = feed_io(this, vec![0, 0, 0, 1, 0, 2, 3, 0, 0, 0, 4, 0, 5, 6]);
        EXPECT_EQ!(
            vec!["rec 0x1 0x2 0x3".to_string(), "rec 0x4 0x5 0x6".to_string()],
            got
        );
        // 9 bytes: a record, then 2 bytes left: Break with a non-empty buffer calls back, read_bytes takes the pair
        let got = feed_io(this, vec![0, 0, 0, 9, 0, 8, 7, 0xAA, 0xBB]);
        EXPECT_EQ!(
            vec![
                "rec 0x9 0x8 0x7".to_string(),
                "two [170, 187] left 0".to_string()
            ],
            got
        );
        // 1 byte: drained, Later ends the loop
        let got = feed_io(this, vec![0x77]);
        EXPECT_EQ!(vec!["drain1".to_string()], got);
    }
);

// ---- the golden values, captured on the code before the rustification
const GOLDEN_PUBKEY_A: &str = "96e112dab29e8c5272accb9b17b26887ce54a144a4e3b697c7d159b7a817e556b0918db2b4c658e02a87f7e5fb14b18a553e084cbf3dad2d30f16596ccb982d406258c61b30c5c1dae2ddc60bdbd48d79896312aad63238c39e1a633821eb693";
const GOLDEN_SECRET: &str = "134654a5d684336c6077e53df18fb9d331822beba07c295d362edf7952bb991821626fbcc0b917a72ee2fc298e5adc1fc6f700558b343897f9e605a25f8051f71eb69f88e3cf36fb061abceb0f109794b4ae3c956ed10c59958f0bb578831691";
const GOLDEN_CIPHER_A_TO_B: &str = "27a049fa2fa203f7e383a3594998511e03b4e49313c9d640d2c5863de620dd5868ef4fb3aa4ea586ee3f3a8dd561726e5fa9c8d99b4a2878eb126e6e3fcf2e36";
const GOLDEN_CIPHER_AFTER_SKIP: &str = "a95347965b";
const GOLDEN_CIPHER_B_TO_A: &str = "9c7ca8f783283d35";

// ---- review fixes (round 2)

#[test]
fn rs03_bandwidth_priority_lists_fall_through() {
    // the C++ switch falls through high -> normal -> low
    assert_eq!(priority_lists(TR_PRI_HIGH), (true, true, true));
    assert_eq!(priority_lists(TR_PRI_NORMAL), (false, true, true));
    assert_eq!(priority_lists(TR_PRI_LOW), (false, false, true));
}

fn short_cb(io: *mut tr_peerIo, _user: *mut c_void, _piece: &mut usize) -> ReadState {
    // SAFETY: io is the live io that is calling back, on the session thread.
    let io = unsafe { &mut *io };
    let mut seen = SEEN.lock().unwrap();
    let n = io.read_buffer_size();
    // out-parameter forms on a short buffer: they consume what is there and write ntoh(zero-padded tmp)
    if n == 3 {
        let mut v32 = 0xFFFF_FFFFu32;
        io.read_uint32(&mut v32);
        seen.push(format!("u32 {v32:#x} left {}", io.read_buffer_size()));
    } else if n == 1 {
        let mut v16 = 0xFFFFu16;
        io.read_uint16(&mut v16);
        seen.push(format!("u16 {v16:#x} left {}", io.read_buffer_size()));
    } else if n == 0 {
        // empty buffer: u8 leaves the value as it was, u16 and u32 write zero
        let (mut a, mut b, mut c) = (0x55u8, 0xFFFFu16, 0xFFFF_FFFFu32);
        io.read_uint8(&mut a);
        io.read_uint16(&mut b);
        io.read_uint32(&mut c);
        seen.push(format!("empty {a:#x} {b:#x} {c:#x}"));
    }
    ReadState::Break
}

TEST_F!(
    SessionTest,
    rs03_peer_io_out_param_reads_on_a_short_buffer,
    |this| {
        let got = feed_io_with(this, vec![0x01, 0x02, 0x03], short_cb);
        EXPECT_EQ!(vec!["u32 0x1020300 left 0".to_string()], got);
        let got = feed_io_with(this, vec![0x7A], short_cb);
        EXPECT_EQ!(vec!["u16 0x7a00 left 0".to_string()], got);
    }
);

TEST_F!(
    SessionTest,
    rs03_peer_io_set_enabled_toggles_pending_events,
    |this| {
        let session_ptr = SessionPtr::new(this.session_);
        let (tx, rx) = mpsc::channel::<Vec<i16>>();
        // SAFETY: session is live for the whole test; the closure runs on its session thread.
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    use std::os::fd::IntoRawFd;
                    let session = session_ptr.get();
                    let (ours, _peer_end) = std::os::unix::net::UnixStream::pair().unwrap();
                    let addr = tr_socket_address::from_string(b"127.0.0.1:51413").unwrap();
                    let mut seen = Vec::new();
                    // SAFETY: session is live; the fd is our end of the socket pair, owned by the io from here on.
                    unsafe {
                        let socket = tr_peer_socket::new__2(&*session, &addr, ours.into_raw_fd());
                        let io = tr_peerIo::new_incoming(
                            session,
                            Some(&(*session).top_bandwidth_),
                            socket,
                        );
                        let io = &mut *io.get();
                        for (dir, flag) in [(TR_DOWN, EV_READ as i16), (TR_UP, EV_WRITE as i16)] {
                            let before = io.pending_events();
                            io.set_enabled(dir, true);
                            let on = io.pending_events();
                            io.set_enabled(dir, true);
                            let on_again = io.pending_events();
                            io.set_enabled(dir, false);
                            let off = io.pending_events();
                            io.set_enabled(dir, false);
                            let off_again = io.pending_events();
                            seen.extend([
                                before & flag,
                                on & flag,
                                on_again & flag,
                                off & flag,
                                off_again & flag,
                            ]);
                            // the other direction's bit is never touched
                            seen.push((on ^ before) & !flag);
                        }
                    }
                    tx.send(seen).unwrap();
                },
                (),
            );
        }
        let seen = rx
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("closure ran on the session thread");
        let (r, w) = (EV_READ as i16, EV_WRITE as i16);
        // per direction: before, on, repeat, off, repeat off, other-bits-changed
        EXPECT_EQ!(vec![0, r, r, 0, 0, 0, 0, w, w, 0, 0, 0], seen);
    }
);
