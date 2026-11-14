// FORWARD-STUB (D-022): libtransmission/peer-mgr.h, peer-mgr.cc; replaced by the translation in a later wave
use crate::net::*;
use crate::torrent::*;
use crate::transmission::*;
// [deviation: peer_mgr.001]
use crate::peer_common::*;
use crate::*;
use std::ffi::c_void;

#[derive(Clone, Copy, Default)]
pub struct tr_pex {
    pub socket_address: tr_socket_address,
    pub flags: u8,
}

impl tr_pex {
    pub fn from_compact_ipv4(
        _compact: *const c_void,
        _compact_len: usize,
        _added_f: *const u8,
        _added_f_len: usize,
    ) -> Vec<tr_pex> {
        unimplemented!("forward stub: tr_pex::from_compact_ipv4")
    }

    pub fn from_compact_ipv6(
        _compact: *const c_void,
        _compact_len: usize,
        _added_f: *const u8,
        _added_f_len: usize,
    ) -> Vec<tr_pex> {
        unimplemented!("forward stub: tr_pex::from_compact_ipv6")
    }
}

// [deviation: peer_mgr.001]
// tr_swarm (peer-mgr.h) and tr_swarmGetStats for peer_common.rs (LC); unimplemented!() until the peer-mgr translation, except the tr_pex comparisons (below), which follow upstream operator== / operator<.
pub struct tr_swarm {
    _opaque: [u8; 0],
}

// [deviation: peer_mgr.002]
// tr_peer ctor (peer-common.h:208, defined in peer-mgr.cc) and tr_peerMgrGetNextRequests (peer-mgr.h:692) for webseed.rs (4b).
impl tr_peer {
    pub fn new(tor: &tr_torrent) -> tr_peer {
        unimplemented!("forward stub: tr_peer::new")
    }
}

// [deviation: peer_mgr.002]
pub fn tr_peerMgrGetNextRequests(
    torrent: *mut tr_torrent,
    peer: *const tr_peer,
    numwant: usize,
) -> Vec<tr_block_span_t> {
    unimplemented!("forward stub: tr_peerMgrGetNextRequests")
}

pub fn tr_swarmGetStats(swarm: *const tr_swarm) -> tr_swarm_stats {
    unimplemented!("forward stub: tr_swarmGetStats")
}

// [deviation: peer_msgs.402]
// tr_peer_info (peer-mgr.h:61), tr_pex comparison (peer-mgr.h:663), TR_PEERS_* (peer-mgr.h:698) and
// tr_peerMgrAddPex / tr_peerMgrGetPeers (peer-mgr.h:696, 704) for peer_msgs.rs (4d); unimplemented!() until the peer-mgr translation, except the tr_pex comparisons (below), which follow upstream operator== / operator<.
pub struct tr_peer_info {
    _opaque: [u8; 0],
}

impl tr_peer_info {
    pub fn set_connected(&mut self, _now: i64, _connected: bool, _is_disconnecting: bool) {
        unimplemented!("forward stub: tr_peer_info::set_connected")
    }

    pub fn ban(&mut self) {
        unimplemented!("forward stub: tr_peer_info::ban")
    }

    pub fn set_encryption_preferred(&mut self, _is_preferred: bool) {
        unimplemented!("forward stub: tr_peer_info::set_encryption_preferred")
    }

    pub fn set_utp_supported(&mut self) {
        unimplemented!("forward stub: tr_peer_info::set_utp_supported")
    }

    pub fn set_holepunch_supported(&mut self, _is_supported: bool) {
        unimplemented!("forward stub: tr_peer_info::set_holepunch_supported")
    }

    pub fn set_upload_only(&mut self, _is_upload_only: bool) {
        unimplemented!("forward stub: tr_peer_info::set_upload_only")
    }

    pub fn maybe_update_canonical_priority(&mut self, _addr: tr_address) {
        unimplemented!("forward stub: tr_peer_info::maybe_update_canonical_priority")
    }

    pub fn listen_socket_address(&self) -> tr_socket_address {
        unimplemented!("forward stub: tr_peer_info::listen_socket_address")
    }

    pub fn pex_flags(&self) -> u8 {
        unimplemented!("forward stub: tr_peer_info::pex_flags")
    }

    pub fn set_seed(&mut self, _is_seed: bool) {
        unimplemented!("forward stub: tr_peer_info::set_seed")
    }

    pub fn set_latest_piece_data_time(&mut self, _now: i64) {
        unimplemented!("forward stub: tr_peer_info::set_latest_piece_data_time")
    }
}

impl tr_pex {
    // SAFETY: the caller passes a valid pointer and length for the pex slice, as the C++ contract requires; this stub is never reached.
    pub unsafe fn to_compact__2<OutputIt: crate::shim::OutputIt<u8>>(
        out: OutputIt,
        _pex: *const tr_pex,
        _n_pex: usize,
    ) -> OutputIt {
        unimplemented!("forward stub: tr_pex::to_compact__2")
    }
}

impl PartialEq for tr_pex {
    // peer-mgr.h:659 `operator==`: compare(that) == 0 (D-088)
    fn eq(&self, other: &tr_pex) -> bool {
        self.socket_address.compare(&other.socket_address) == 0
    }
}

impl PartialOrd for tr_pex {
    // peer-mgr.h:663 `operator<`: compare(that) < 0; glue per operators rule (D-088)
    fn partial_cmp(&self, other: &tr_pex) -> Option<std::cmp::Ordering> {
        let c = self.socket_address.compare(&other.socket_address);
        if c < 0 {
            Some(std::cmp::Ordering::Less)
        } else if other.socket_address.compare(&self.socket_address) < 0 {
            Some(std::cmp::Ordering::Greater)
        } else {
            Some(std::cmp::Ordering::Equal)
        }
    }
}

pub const TR_PEERS_CONNECTED: u8 = 0;
pub const TR_PEERS_INTERESTING: u8 = 1;

pub fn tr_peerMgrAddPex(
    _tor: *mut tr_torrent,
    _from: tr_peer_from,
    _pex: *const tr_pex,
    _n_pex: usize,
) -> usize {
    unimplemented!("forward stub: tr_peerMgrAddPex")
}

pub fn tr_peerMgrGetPeers(
    _tor: *const tr_torrent,
    _address_type: u8,
    _peer_list_mode: u8,
    _max_count: usize,
) -> Vec<tr_pex> {
    unimplemented!("forward stub: tr_peerMgrGetPeers")
}
