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
// tr_swarm (peer-mgr.h) and tr_swarmGetStats for peer_common.rs (LC); unimplemented until the peer-mgr translation.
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
    peer: &tr_peer,
    numwant: usize,
) -> Vec<tr_block_span_t> {
    unimplemented!("forward stub: tr_peerMgrGetNextRequests")
}

pub fn tr_swarmGetStats(swarm: *const tr_swarm) -> tr_swarm_stats {
    unimplemented!("forward stub: tr_swarmGetStats")
}
