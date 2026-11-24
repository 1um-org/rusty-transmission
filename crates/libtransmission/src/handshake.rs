use crate::*;
use std::ffi::c_void;
//@ rewritten-from: libtransmission/handshake.h
// This file Copyright © Mnemosyne LLC.
// It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
// or any future license endorsed by Mnemosyne LLC.
// License text can be found in the licenses/ folder.
//
// RW-12: the handshake is a typed state machine. `step()` consumes what is buffered for the current
// state and returns a `Step`; the extern trampolines (`can_read`, `on_error`, the timer) borrow the
// handshake and the io, step, drop both borrows, and only then call `on_done` (through a `Finish`
// that owns everything it needs), exactly once.
use crate::bitfield::*;
use crate::clients::*;
use crate::crypto_utils::*;
use crate::error::*;
use crate::log::*;
use crate::net::*;
use crate::peer_io::*;
use crate::peer_mse::*;
use crate::shim::milliseconds;
use crate::timer::*;
use crate::tr_assert::*;
use crate::tr_buffer::*;
use crate::tr_macros::*;
use crate::transmission::*;

pub type tr_handshake__DH = DH;

#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_handshake__Result {
    pub io: shim::SharedPtr<tr_peerIo>,
    pub peer_id: Option<tr_peer_id_t>,
    pub read_anything_from_peer: bool,
    pub is_connected: bool,
}

pub type tr_handshake__DoneFunc = Box<dyn FnMut(&tr_handshake__Result) -> bool>;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_handshake__Mediator__TorrentInfo {
    pub info_hash: tr_sha1_digest_t,
    pub client_peer_id: tr_peer_id_t,
    pub id: tr_torrent_id_t,
    pub is_done: bool,
    pub is_running: bool,
}

pub trait tr_handshake__Mediator {
    fn torrent(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo>;
    fn torrent_from_obfuscated(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo>;
    // [deviation: timer.001] RW-19 S5 (RW-17b): `&self` returning `&dyn TimerMaker` (upstream non-const pure virtual)
    fn timer_maker(&self) -> &dyn TimerMaker;
    fn allows_dht(&self) -> bool;
    // Fills a prefix of setme (whose length is the maximum) with random padding and returns its length.
    fn pad(&self, setme: &mut [u8]) -> usize;
    fn private_key(&self) -> DH__private_key_bigend_t {
        DH::randomPrivateKey()
    }
    fn set_utp_failed(&mut self, info_hash: &tr_sha1_digest_t, socket_address: &tr_socket_address);
}

pub type tr_handshake__vc_t = [u8; 8];
pub type key_bigend_t = DH__key_bigend_t;

/// What the handshake waits for next.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum tr_handshake__State {
    AwaitingHandshake,
    AwaitingPeerId,
    AwaitingYa,
    AwaitingPadA,
    AwaitingCryptoProvide,
    AwaitingPadC,
    AwaitingIa,
    AwaitingYb,
    AwaitingVc,
    AwaitingCryptoSelect,
    AwaitingPadD,
}
use tr_handshake__State as State;

impl State {
    fn name(self) -> &'static str {
        match self {
            State::AwaitingHandshake => "awaiting handshake",
            State::AwaitingPeerId => "awaiting peer id",
            State::AwaitingYa => "awaiting ya",
            State::AwaitingPadA => "awaiting pad a",
            State::AwaitingCryptoProvide => "awaiting crypto provide",
            State::AwaitingPadC => "awaiting pad c",
            State::AwaitingIa => "awaiting ia",
            State::AwaitingYb => "awaiting yb",
            State::AwaitingVc => "awaiting vc",
            State::AwaitingCryptoSelect => "awaiting crypto select",
            State::AwaitingPadD => "awaiting pad d",
        }
    }
}

/// The outcome of one `step()`.
enum Step {
    /// The state changed and more may be buffered: step again.
    Now,
    /// Not enough data yet.
    Later,
    /// The handshake is over; the flag is `Result::is_connected`.
    Done(bool),
}

/// Everything needed to report the result, owned apart from the handshake so `on_done` runs with no borrow of it alive.
struct Finish {
    on_done: tr_handshake__DoneFunc,
    result: tr_handshake__Result,
}

impl Finish {
    /// Calls `on_done`; the answer maps to the io's `ReadState`.
    fn fire(mut self) -> bool {
        (self.on_done)(&self.result)
    }
}

/// Outcome of scanning the buffer for a marker.
enum Scan {
    Found,
    Later,
    Missing,
}

/// A trace line tagged with the io's display name.
macro_rules! hs_trace {
    ($io:expr, $($fmt:tt)+) => {
        tr_logAddTrace!(bformat!($($fmt)+), &bformat!("handshake {}", shim::B(&$io.display_name())))
    };
}

// short-term class which manages the handshake phase of a tr_peerIo
pub struct tr_handshake {
    have_sent_bittorrent_handshake_: bool,
    have_read_anything_from_peer_: bool,
    ia_len_: u16,
    pad_d_len_: u16,
    pad_c_len_: u16,
    pad_b_len_: u16,
    pad_a_len_: u16,
    crypto_provide_: u32,
    crypto_select_: u32,
    encrypted_vc_: Option<tr_handshake__vc_t>,
    encryption_mode_: tr_encryption_mode,
    state_: State,
    // INVARIANT: the HandshakeMediator owned by tr_peerMgr (MediatorBox, last field); every handshake is dropped before it.
    mediator_: *mut (dyn tr_handshake__Mediator + 'static),
    timeout_timer_: Option<Box<dyn Timer>>,
    peer_io_: shim::SharedPtr<tr_peerIo>,
    peer_id_: Option<tr_peer_id_t>,
    on_done_: tr_handshake__DoneFunc,
    dh_: Option<tr_handshake__DH>,
}

impl Drop for tr_handshake {
    fn drop(&mut self) {
        self.maybe_recycle_dh();
    }
}

impl tr_handshake {
    pub const HandshakeName: [u8; 20] = [19, b'B', b'i', b't', b'T', b'o', b'r', b'r', b'e', b'n', b't', b' ', b'p', b'r', b'o', b't', b'o', b'c', b'o', b'l'];
    pub const HandshakeFlagsBytes: usize = 8;
    pub const HandshakeFlagsBits: usize = 64;
    pub const LtepFlag: usize = 43;
    pub const FextFlag: usize = 61;
    pub const DhtFlag: usize = 63;
    pub const HandshakeSize: usize = Self::HandshakeName.len() + Self::HandshakeFlagsBytes + std::mem::size_of::<tr_sha1_digest_t>() + std::mem::size_of::<tr_peer_id_t>();
    pub const IncomingHandshakeLen: usize = Self::HandshakeName.len() + Self::HandshakeFlagsBytes + std::mem::size_of::<tr_sha1_digest_t>();
    pub const CryptoProvidePlaintext: u32 = 0x01;
    pub const CryptoProvideRC4: u32 = 0x02;
    pub const PadaMaxlen: u16 = 512;
    pub const PadbMaxlen: u16 = 512;
    pub const PadcMaxlen: u16 = 512;
    pub const PaddMaxlen: u16 = 512;
    pub const VC: tr_handshake__vc_t = [0; 8];
    const DhPoolMaxSize: usize = 32;
    const HandshakeTimeoutSec: shim::seconds = shim::seconds(30);

    pub fn pad_len_from_buffer_size(n: usize) -> u16 {
        n.min(u16::MAX as usize) as u16
    }
}
const _: () = assert!(tr_handshake::HandshakeSize == 68);
const _: () = assert!(tr_handshake::IncomingHandshakeLen == 48);
//@ rewritten-from: libtransmission/handshake.cc

// [deviation: handshake.001]
static tr_handshake__dh_pool: std::sync::Mutex<Vec<tr_handshake__DH>> = std::sync::Mutex::new(Vec::new());

impl tr_handshake {
    // INVARIANT: mediator is peer_mgr.handshake_mediator_.as_mediator_ptr(), valid for the life of the manager.
    pub fn new(mediator: *mut (dyn tr_handshake__Mediator + 'static), peer_io: shim::SharedPtr<tr_peerIo>, mode_in: tr_encryption_mode, on_done: tr_handshake__DoneFunc) -> Box<Self> {
        // The callbacks and the timer registered below keep this address, so it comes from Box::into_raw and the Box is rebuilt from it at the end.
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            dh_: None,
            peer_id_: None,
            on_done_: on_done,
            peer_io_: peer_io,
            timeout_timer_: None,
            mediator_: mediator,
            state_: State::AwaitingHandshake,
            encryption_mode_: mode_in,
            encrypted_vc_: None,
            crypto_select_: 0,
            crypto_provide_: 0,
            pad_a_len_: 0,
            pad_b_len_: 0,
            pad_c_len_: 0,
            pad_d_len_: 0,
            ia_len_: 0,
            have_read_anything_from_peer_: false,
            have_sent_bittorrent_handshake_: false,
        }));
        // SAFETY: this_ptr comes from Box::into_raw above and is the only pointer to the handshake while this block runs; the peer io it owns a share of is alive and distinct from it.
        unsafe {
            let this = &mut *this_ptr;
            let io = &mut *this.peer_io_.get();
            // [deviation: timer.002] BUG-95: the timer callback must be Send; the pointer travels as a SendPtr (a bare address)
            let this_sp = shim::SendPtr::new(this_ptr);
            let timer = this.mediator().timer_maker().create__2(Box::new(move || {
                // SAFETY: the timer is owned by the handshake, so the handshake is alive whenever it fires, and no other borrow of it is live inside a timer callback; the borrow ends with this statement, before on_done runs (it may free the handshake). The handshake is made on the session thread and the timer fires there (tests: the test thread).
                let finish = unsafe { (*this_sp.get()).timeout_finish() };
                finish.fire();
            }));
            this.timeout_timer_ = timer;
            this.timeout_timer_.as_mut().unwrap().start_single_shot(milliseconds::from(Self::HandshakeTimeoutSec));
            io.set_callbacks(Some(Self::can_read), None, Some(Self::on_error), this_ptr as *mut c_void);
            if io.is_incoming() {
                this.state_ = State::AwaitingYa;
            } else if this.encryption_mode_ != TR_CLEAR_PREFERRED {
                this.send_ya(io);
            } else {
                hs_trace!(io, "sending plain handshake");
                this.send_handshake(io);
                this.state_ = State::AwaitingHandshake;
            }
        }
        // SAFETY: this_ptr came from Box::into_raw in this constructor and is consumed exactly once here.
        unsafe { Box::from_raw(this_ptr) }
    }

    fn mediator(&self) -> &dyn tr_handshake__Mediator {
        // SAFETY: the mediator outlives this handshake, as in upstream.
        unsafe { &*self.mediator_ }
    }

    fn mediator_mut(&mut self) -> &mut dyn tr_handshake__Mediator {
        // SAFETY: as above; the caller of the handshake guarantees no one else uses the mediator during a callback.
        unsafe { &mut *self.mediator_ }
    }

    // --- DH pool

    fn pop_dh_pool() -> Option<tr_handshake__DH> {
        let mut dh_pool = tr_handshake__dh_pool.lock().unwrap_or_else(|e| e.into_inner());
        // [deviation: handshake.002]
        dh_pool.pop()
    }

    fn push_dh_pool(dh: tr_handshake__DH) {
        let mut dh_pool = tr_handshake__dh_pool.lock().unwrap_or_else(|e| e.into_inner());
        // [deviation: handshake.003]
        if dh_pool.len() < Self::DhPoolMaxSize {
            dh_pool.push(dh);
        }
    }

    fn get_dh(&mut self) -> &mut tr_handshake__DH {
        if self.dh_.is_none() {
            let popped = Self::pop_dh_pool();
            let fallback = DH::new(&self.mediator().private_key());
            self.dh_ = Some(popped.unwrap_or(fallback));
        }
        self.dh_.as_mut().unwrap()
    }

    fn maybe_recycle_dh(&mut self) {
        if self.have_read_anything_from_peer_ {
            return;
        }
        if let Some(dh) = self.dh_.take() {
            Self::push_dh_pool(dh);
        }
    }

    // --- sending

    fn send_public_key_and_pad(&mut self, io: &mut tr_peerIo, pad_max: u16) -> u16 {
        let public_key = self.get_dh().publicKey();
        let key_len = public_key.len();
        let mut outbuf = vec![0u8; key_len + pad_max as usize];
        outbuf[..key_len].copy_from_slice(&public_key);
        let pad_len = self.mediator().pad(&mut outbuf[key_len..]);
        io.write_bytes(&outbuf[..key_len + pad_len], false);
        pad_len as u16
    }

    fn send_ya(&mut self, io: &mut tr_peerIo) {
        self.pad_a_len_ = self.send_public_key_and_pad(io, Self::PadaMaxlen);
        hs_trace!(io, "sent MSE handshake (Ya)... len(PadA) = {}", self.pad_a_len_);
        self.state_ = State::AwaitingYb;
    }

    /// The 68-byte BitTorrent handshake, or None when the torrent is gone or stopped.
    fn build_handshake_message(&self, io: &tr_peerIo) -> Option<Vec<u8>> {
        let info_hash: tr_sha1_digest_t = *io.torrent_hash();
        TR_ASSERT_MSG!(info_hash != tr_sha1_digest_t::default(), b"build_handshake_message requires an info_hash");
        let info = self.mediator().torrent(&info_hash).filter(|info| info.is_running)?;
        let mut flags = tr_bitfield::new(Self::HandshakeFlagsBits);
        flags.set(Self::LtepFlag, true);
        flags.set(Self::FextFlag, true);
        if self.mediator().allows_dht() {
            flags.set(Self::DhtFlag, true);
        }
        let mut msg = Vec::with_capacity(Self::HandshakeSize);
        msg.extend_from_slice(&Self::HandshakeName);
        msg.extend_from_slice(flags.raw().as_ref());
        msg.extend_from_slice(&info_hash);
        msg.extend_from_slice(&info.client_peer_id);
        Some(msg)
    }

    fn send_handshake(&mut self, io: &mut tr_peerIo) -> bool {
        let Some(msg) = self.build_handshake_message(io) else {
            return false;
        };
        TR_ASSERT!(msg.len() == Self::HandshakeSize);
        io.write_bytes(&msg, false);
        self.have_sent_bittorrent_handshake_ = true;
        true
    }

    fn crypto_provide(&self) -> u32 {
        match self.encryption_mode_ {
            TR_ENCRYPTION_REQUIRED | TR_ENCRYPTION_PREFERRED => Self::CryptoProvideRC4,
            TR_CLEAR_PREFERRED => Self::CryptoProvideRC4 | Self::CryptoProvidePlaintext,
            _ => 0,
        }
    }

    fn get_crypto_select(encryption_mode: tr_encryption_mode, crypto_provide: u32) -> u32 {
        let choices: &[u32] = match encryption_mode {
            TR_ENCRYPTION_REQUIRED => &[Self::CryptoProvideRC4],
            TR_ENCRYPTION_PREFERRED => &[Self::CryptoProvideRC4, Self::CryptoProvidePlaintext],
            TR_CLEAR_PREFERRED => &[Self::CryptoProvidePlaintext, Self::CryptoProvideRC4],
            _ => &[],
        };
        choices.iter().copied().find(|choice| crypto_provide & choice != 0).unwrap_or(0)
    }

    /// Reads the peer's public key if enough is buffered; false means wait for more.
    fn read_peer_public_key(&mut self, io: &mut tr_peerIo, who: &str) -> bool {
        let mut peer_public_key: key_bigend_t = [0; DH::KeySize];
        hs_trace!(io, "in {}... need {}, have {}", who, peer_public_key.len(), io.read_buffer_size());
        if io.read_buffer_size() < peer_public_key.len() {
            return false;
        }
        self.have_read_anything_from_peer_ = true;
        io.read_bytes(&mut peer_public_key);
        self.get_dh().setPeerPublicKey(&peer_public_key);
        true
    }

    /// Discards bytes one at a time (counting them in `skipped`, at most `max`) until the buffer starts with `needle`.
    fn skip_to(io: &mut tr_peerIo, needle: &[u8], skipped: &mut u16, max: u16, who: &str, what: &str) -> Scan {
        while *skipped <= max {
            if io.read_buffer_size() < needle.len() {
                hs_trace!(io, "in {}... need {}, read {}, have {}", who, needle.len(), *skipped, io.read_buffer_size());
                return Scan::Later;
            }
            if io.read_buffer_starts_with(needle) {
                return Scan::Found;
            }
            io.read_buffer_discard(1);
            *skipped = skipped.wrapping_add(1);
        }
        hs_trace!(io, "couldn't find {}", what);
        Scan::Missing
    }

    // --- the state machine

    /// Consumes what is buffered for the current state.
    fn step(&mut self, io: &mut tr_peerIo) -> Step {
        match self.state_ {
            State::AwaitingHandshake => self.read_handshake(io),
            State::AwaitingPeerId => self.read_peer_id(io),
            State::AwaitingYa => self.read_ya(io),
            State::AwaitingPadA => self.read_pad_a(io),
            State::AwaitingCryptoProvide => self.read_crypto_provide(io),
            State::AwaitingPadC => self.read_pad_c(io),
            State::AwaitingIa => self.read_ia(io),
            State::AwaitingYb => self.read_yb(io),
            State::AwaitingVc => self.read_vc(io),
            State::AwaitingCryptoSelect => self.read_crypto_select(io),
            State::AwaitingPadD => self.read_pad_d(io),
        }
    }

    /// Steps until the state machine needs more data or ends.
    fn run(&mut self, io: &mut tr_peerIo) -> Option<Finish> {
        hs_trace!(io, "handling can_read; state is [{}]", shim::B(self.state_.name().as_bytes()));
        loop {
            match self.step(io) {
                Step::Now => {}
                Step::Later => return None,
                Step::Done(is_connected) => return Some(self.finish(io, is_connected)),
            }
        }
    }

    /// Detaches the io callbacks and hands back what `on_done` needs; later calls get a no-op `on_done`.
    fn finish(&mut self, io: &mut tr_peerIo, is_connected: bool) -> Finish {
        io.clear_callbacks();
        self.maybe_recycle_dh();
        // [deviation: handshake.154]
        let on_done = std::mem::replace(&mut self.on_done_, Box::new(|_: &tr_handshake__Result| false));
        Finish {
            on_done,
            result: tr_handshake__Result { io: self.peer_io_.clone(), peer_id: self.peer_id_, read_anything_from_peer: self.have_read_anything_from_peer_, is_connected },
        }
    }

    fn read_yb(&mut self, io: &mut tr_peerIo) -> Step {
        if io.read_buffer_size() < Self::HandshakeName.len() {
            return Step::Later;
        }
        if io.read_buffer_starts_with(&Self::HandshakeName) {
            hs_trace!(io, "in read_yb... got a plain incoming handshake");
            self.state_ = State::AwaitingHandshake;
            return Step::Now;
        }
        if !self.read_peer_public_key(io, "read_yb") {
            return Step::Later;
        }
        // [upstream-bug: UB-handshake-101]
        // [deviation: handshake.202]
        self.pad_b_len_ = Self::pad_len_from_buffer_size(io.read_buffer_size());
        if self.pad_b_len_ > Self::PadbMaxlen {
            return Step::Done(false);
        }
        io.read_buffer_discard(self.pad_b_len_ as usize);
        let info_hash: tr_sha1_digest_t = *io.torrent_hash();
        TR_ASSERT_MSG!(info_hash != [0; 20], b"readYb requires an info_hash");
        // HASH('req1', S), HASH('req2', SKEY) xor HASH('req3', S): in the clear
        let secret = *self.get_dh().secret();
        let req2 = tr_sha1::digest((sv!("req2"), info_hash));
        let req3 = tr_sha1::digest((sv!("req3"), secret));
        let mut outbuf = tr_sha1::digest((sv!("req1"), secret)).to_vec();
        outbuf.extend(req2.iter().zip(req3.iter()).map(|(a, b)| a ^ b));
        io.write_bytes(&outbuf, false);
        // ENCRYPT(VC, crypto_provide, len(PadC), PadC, len(IA)), then IA = our handshake
        self.crypto_provide_ = self.crypto_provide();
        let is_incoming = io.is_incoming();
        io.encrypt_init(is_incoming, self.get_dh(), &info_hash);
        let mut tail = Self::VC.to_vec();
        tail.extend_from_slice(&self.crypto_provide_.to_be_bytes());
        tail.extend_from_slice(&0u16.to_be_bytes());
        self.ia_len_ = Self::HandshakeSize as u16;
        tail.extend_from_slice(&self.ia_len_.to_be_bytes());
        let Some(msg) = self.build_handshake_message(io) else {
            return Step::Done(false);
        };
        self.have_sent_bittorrent_handshake_ = true;
        tail.extend_from_slice(&msg);
        io.write_bytes(&tail, false);
        self.state_ = State::AwaitingVc;
        Step::Later
    }

    fn read_vc(&mut self, io: &mut tr_peerIo) -> Step {
        let info_hash: tr_sha1_digest_t = *io.torrent_hash();
        TR_ASSERT_MSG!(info_hash != [0; 20], b"read_vc requires an info_hash");
        if self.encrypted_vc_.is_none() {
            let mut filter = Filter::new();
            filter.encrypt_init(true, self.get_dh(), &info_hash);
            let mut encrypted_vc = [0u8; 8];
            filter.encrypt(&Self::VC, &mut encrypted_vc);
            self.encrypted_vc_ = Some(encrypted_vc);
        }
        let encrypted_vc = self.encrypted_vc_.unwrap();
        match Self::skip_to(io, &encrypted_vc, &mut self.pad_b_len_, Self::PadbMaxlen, "read_vc", "ENCRYPT(VC)") {
            Scan::Later => Step::Later,
            Scan::Missing => Step::Done(false),
            Scan::Found => {
                hs_trace!(io, "found ENCRYPT(VC)!");
                let is_incoming = io.is_incoming();
                io.decrypt_init(is_incoming, self.get_dh(), &info_hash);
                io.read_buffer_discard(encrypted_vc.len());
                self.state_ = State::AwaitingCryptoSelect;
                Step::Now
            }
        }
    }

    fn read_crypto_select(&mut self, io: &mut tr_peerIo) -> Step {
        if io.read_buffer_size() < std::mem::size_of::<u32>() + std::mem::size_of::<u16>() {
            return Step::Later;
        }
        io.read_uint32(&mut self.crypto_select_);
        hs_trace!(io, "crypto select is {}", self.crypto_select_);
        if self.crypto_select_ & self.crypto_provide_ == 0 {
            hs_trace!(io, "peer selected an encryption option we didn't offer");
            return Step::Done(false);
        }
        io.read_uint16(&mut self.pad_d_len_);
        hs_trace!(io, "len(PadD) is {}", self.pad_d_len_);
        if self.pad_d_len_ > Self::PaddMaxlen {
            hs_trace!(io, "MSE handshake: len(PadD) is too long");
            return Step::Done(false);
        }
        self.state_ = State::AwaitingPadD;
        Step::Now
    }

    fn read_pad_d(&mut self, io: &mut tr_peerIo) -> Step {
        hs_trace!(io, "PadD: need {}, got {}", self.pad_d_len_, io.read_buffer_size());
        if io.read_buffer_size() < self.pad_d_len_ as usize {
            return Step::Later;
        }
        io.read_buffer_discard(self.pad_d_len_ as usize);
        if self.crypto_select_ == Self::CryptoProvidePlaintext {
            io.encrypt_disable();
            io.decrypt_disable(0);
        }
        self.state_ = State::AwaitingHandshake;
        Step::Now
    }

    fn read_handshake(&mut self, io: &mut tr_peerIo) -> Step {
        const Needlen: usize = tr_handshake::IncomingHandshakeLen;
        hs_trace!(io, "read_handshake: need {}, got {}", Needlen, io.read_buffer_size());
        if io.read_buffer_size() < Needlen {
            return Step::Later;
        }
        let is_incoming = io.is_incoming();
        if is_incoming && self.ia_len_ > 0 {
            // the handshake came in the IA of an MSE handshake: nothing to check
        } else if io.read_buffer_starts_with(&Self::HandshakeName) {
            if self.encryption_mode_ == TR_ENCRYPTION_REQUIRED {
                hs_trace!(io, "peer is unencrypted, and we're disallowing that");
                return Step::Done(false);
            }
            if self.crypto_select_ == Self::CryptoProvideRC4 {
                hs_trace!(io, "peer is unencrypted, and that does not agree with our handshake");
                return Step::Done(false);
            }
        } else if self.crypto_select_ == Self::CryptoProvidePlaintext {
            hs_trace!(io, "peer is encrypted, and that does not agree with our handshake");
            return Step::Done(false);
        }
        self.have_read_anything_from_peer_ = true;
        let mut name = [0u8; 20];
        io.read_bytes(&mut name);
        if name != Self::HandshakeName {
            hs_trace!(io, "handshake prefix not correct");
            return Step::Done(false);
        }
        let mut reserved = [0u8; Self::HandshakeFlagsBytes];
        io.read_bytes(&mut reserved);
        let mut flags = tr_bitfield::new(Self::HandshakeFlagsBits);
        flags.set_raw_slice(&reserved);
        io.set_supports_dht(flags.test(Self::DhtFlag));
        io.set_supports_ltep(flags.test(Self::LtepFlag));
        io.set_supports_fext(flags.test(Self::FextFlag));
        let mut hash: tr_sha1_digest_t = [0; 20];
        io.read_bytes(&mut hash);
        if !self.mediator().torrent(&hash).is_some_and(|info| info.is_running) {
            hs_trace!(io, "peer is trying to connect to us for a torrent we aren't running.");
            return Step::Done(false);
        }
        if is_incoming && *io.torrent_hash() == [0; 20] {
            io.set_torrent_hash(&hash);
        } else if *io.torrent_hash() != hash {
            hs_trace!(io, "peer returned the wrong hash. wtf?");
            return Step::Done(false);
        }
        if !self.have_sent_bittorrent_handshake_ {
            hs_trace!(io, "sending handshake in reply");
            if !self.send_handshake(io) {
                return Step::Done(false);
            }
        }
        self.state_ = State::AwaitingPeerId;
        Step::Now
    }

    fn read_peer_id(&mut self, io: &mut tr_peerIo) -> Step {
        const Needlen: usize = std::mem::size_of::<tr_peer_id_t>();
        hs_trace!(io, "read_peer_id: need {}, got {}", Needlen, io.read_buffer_size());
        if io.read_buffer_size() < Needlen {
            return Step::Later;
        }
        let mut peer_id: tr_peer_id_t = [0; 20];
        io.read_bytes(&mut peer_id);
        self.peer_id_ = Some(peer_id);
        let mut client = [0u8; 128];
        tr_clientForId_buf(&mut client, peer_id);
        let client_name = client.split(|b| *b == 0).next().unwrap_or_default();
        hs_trace!(io, "peer-id is '{}' ... isIncoming is {}", shim::B(client_name), io.is_incoming());
        let info = self.mediator().torrent(io.torrent_hash());
        let connected_to_self = info.is_some_and(|info| info.client_peer_id == peer_id);
        Step::Done(!connected_to_self)
    }

    fn read_ya(&mut self, io: &mut tr_peerIo) -> Step {
        if io.read_buffer_size() < Self::HandshakeName.len() {
            return Step::Later;
        }
        if io.read_buffer_starts_with(&Self::HandshakeName) {
            hs_trace!(io, "in read_ya... got a plain incoming handshake");
            self.state_ = State::AwaitingHandshake;
            return Step::Now;
        }
        if !self.read_peer_public_key(io, "read_ya") {
            return Step::Later;
        }
        // [upstream-bug: UB-handshake-102]
        // [deviation: handshake.203]
        self.pad_a_len_ = Self::pad_len_from_buffer_size(io.read_buffer_size());
        if self.pad_a_len_ > Self::PadaMaxlen {
            return Step::Done(false);
        }
        io.read_buffer_discard(self.pad_a_len_ as usize);
        self.pad_b_len_ = self.send_public_key_and_pad(io, Self::PadbMaxlen);
        hs_trace!(io, "sent B->A: Diffie Hellman Yb, PadB... len(PadB) = {}", self.pad_b_len_);
        self.state_ = State::AwaitingPadA;
        Step::Later
    }

    fn read_pad_a(&mut self, io: &mut tr_peerIo) -> Step {
        let needle = tr_sha1::digest((sv!("req1"), self.get_dh().secret()));
        match Self::skip_to(io, &needle, &mut self.pad_a_len_, Self::PadaMaxlen, "read_pad_a", "HASH('req1', S)") {
            Scan::Later => Step::Later,
            Scan::Missing => Step::Done(false),
            Scan::Found => {
                hs_trace!(io, "found HASH('req1', S)!");
                io.read_buffer_discard(needle.len());
                self.state_ = State::AwaitingCryptoProvide;
                Step::Now
            }
        }
    }

    fn read_crypto_provide(&mut self, io: &mut tr_peerIo) -> Step {
        const Needlen: usize = std::mem::size_of::<tr_sha1_digest_t>() + tr_handshake::VC.len() + std::mem::size_of::<u32>() + std::mem::size_of::<u16>();
        if io.read_buffer_size() < Needlen {
            return Step::Later;
        }
        hs_trace!(io, "reading obfuscated torrent hash...");
        let mut x_or = tr_sha1_digest_t::default();
        io.read_bytes(&mut x_or);
        let req3 = tr_sha1::digest((sv!("req3"), self.get_dh().secret()));
        let mut obfuscated_hash = tr_sha1_digest_t::default();
        for (out, (x, r)) in obfuscated_hash.iter_mut().zip(x_or.iter().zip(req3.iter())) {
            *out = x ^ r;
        }
        let Some(info) = self.mediator().torrent_from_obfuscated(&obfuscated_hash).filter(|info| info.is_running) else {
            hs_trace!(io, "we are not running that torrent...");
            return Step::Done(false);
        };
        hs_trace!(io, "got INCOMING connection's MSE handshake for torrent [{}]", info.id);
        io.set_torrent_hash(&info.info_hash);
        let info_hash: tr_sha1_digest_t = *io.torrent_hash();
        TR_ASSERT_MSG!(info_hash != tr_sha1_digest_t::default(), b"read_crypto_provide requires an info_hash");
        let is_incoming = io.is_incoming();
        io.decrypt_init(is_incoming, self.get_dh(), &info_hash);
        let mut vc_in = tr_handshake__vc_t::default();
        io.read_bytes(&mut vc_in);
        if vc_in != Self::VC {
            hs_trace!(io, "peer's VC is not all 0");
            return Step::Done(false);
        }
        io.read_uint32(&mut self.crypto_provide_);
        hs_trace!(io, "crypto_provide is {}", self.crypto_provide_);
        io.read_uint16(&mut self.pad_c_len_);
        hs_trace!(io, "len(PadC) is {}", self.pad_c_len_);
        if self.pad_c_len_ > Self::PadcMaxlen {
            hs_trace!(io, "peer's PadC is too big");
            return Step::Done(false);
        }
        self.state_ = State::AwaitingPadC;
        Step::Now
    }

    fn read_pad_c(&mut self, io: &mut tr_peerIo) -> Step {
        let needlen = self.pad_c_len_ as usize + std::mem::size_of::<u16>();
        if io.read_buffer_size() < needlen {
            return Step::Later;
        }
        io.read_buffer_discard(self.pad_c_len_ as usize);
        io.read_uint16(&mut self.ia_len_);
        hs_trace!(io, "len(IA) is {}", self.ia_len_);
        self.state_ = State::AwaitingIa;
        Step::Now
    }

    fn read_ia(&mut self, io: &mut tr_peerIo) -> Step {
        let needlen = self.ia_len_ as usize;
        hs_trace!(io, "reading IA... have {}, need {}", io.read_buffer_size(), needlen);
        if io.read_buffer_size() < needlen {
            return Step::Later;
        }
        let info_hash: tr_sha1_digest_t = *io.torrent_hash();
        TR_ASSERT_MSG!(info_hash != tr_sha1_digest_t::default(), b"read_ia requires an info_hash");
        let is_incoming = io.is_incoming();
        io.encrypt_init(is_incoming, self.get_dh(), &info_hash);
        hs_trace!(io, "sending vc");
        let mut outbuf = Self::VC.to_vec();
        self.crypto_select_ = Self::get_crypto_select(self.encryption_mode_, self.crypto_provide_);
        if self.crypto_select_ == 0 {
            hs_trace!(io, "peer didn't offer an encryption mode we like.");
            return Step::Done(false);
        }
        hs_trace!(io, "selecting crypto mode '{}'", self.crypto_select_);
        outbuf.extend_from_slice(&self.crypto_select_.to_be_bytes());
        hs_trace!(io, "sending pad d");
        outbuf.extend_from_slice(&0u16.to_be_bytes());
        io.write_bytes(&outbuf, false);
        if self.crypto_select_ == Self::CryptoProvidePlaintext {
            io.encrypt_disable();
            io.decrypt_disable(self.ia_len_ as usize);
        }
        self.state_ = State::AwaitingHandshake;
        Step::Now
    }

    // --- callbacks

    fn can_read(peer_io: *mut tr_peerIo, vhandshake: *mut c_void, piece: &mut usize) -> ReadState {
        *piece = 0;
        // SAFETY: vhandshake is the handshake registered by the ctor, alive while the callbacks are set, and peer_io is the live io calling us; both borrows end with this statement.
        let finish = unsafe { (*(vhandshake as *mut tr_handshake)).run(&mut *peer_io) };
        match finish.map(Finish::fire) {
            None => ReadState::Later,
            Some(true) => ReadState::Break,
            Some(false) => ReadState::Err,
        }
    }

    fn on_error(io: *mut tr_peerIo, error: &tr_error, vhandshake: *mut c_void) {
        // SAFETY: as in can_read; both borrows end with this statement, before on_done runs.
        let finish = unsafe { (*(vhandshake as *mut tr_handshake)).handle_error(&mut *io, error) };
        if let Some(finish) = finish {
            finish.fire();
        }
    }

    fn timeout_finish(&mut self) -> Finish {
        // SAFETY: peer_io_ is alive for as long as this handshake and is a different object from it.
        let io = unsafe { &mut *self.peer_io_.get() };
        hs_trace!(io, "timer expired");
        self.finish(io, false)
    }

    /// Retries over a fresh connection when the failed one allows it; None means a retry is under way.
    fn handle_error(&mut self, io: &mut tr_peerIo, error: &tr_error) -> Option<Finish> {
        self.maybe_recycle_dh();
        let awaiting_yb = self.state_ == State::AwaitingYb;
        if io.is_utp() && !io.is_incoming() && awaiting_yb {
            let info_hash: tr_sha1_digest_t = *io.torrent_hash();
            let known = self.mediator().torrent(&info_hash).is_some();
            if (error.code() == libc::ETIMEDOUT || error.code() == libc::ECONNREFUSED) && known {
                self.mediator_mut().set_utp_failed(&info_hash, io.socket_address());
            }
            if io.reconnect() {
                hs_trace!(io, "uTP connection failed, trying TCP...");
                if self.encryption_mode_ != TR_CLEAR_PREFERRED {
                    self.send_ya(io);
                } else {
                    self.retry_plain(io);
                }
                return None;
            }
        } else if awaiting_yb && self.encryption_mode_ != TR_ENCRYPTION_REQUIRED && io.reconnect() {
            hs_trace!(io, "MSE handshake failed, trying plaintext...");
            self.retry_plain(io);
            return None;
        }
        hs_trace!(io, "handshake socket err: {} ({})", shim::B(error.message()), error.code());
        Some(self.finish(io, false))
    }

    fn retry_plain(&mut self, io: &mut tr_peerIo) {
        self.send_handshake(io);
        self.state_ = State::AwaitingHandshake;
    }
}
