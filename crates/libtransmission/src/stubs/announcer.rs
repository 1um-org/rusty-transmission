// FORWARD-STUB (D-022): libtransmission/announcer.h (declarations at lines 98-103); replaced by the translation in wave 4 (4g)
use crate::torrent::*;
use crate::*;

// [deviation: peer_mgr.655]
pub const TR_ANN_UP: i32 = 0;
pub const TR_ANN_DOWN: i32 = 1;
pub const TR_ANN_CORRUPT: i32 = 2;

// [deviation: peer_mgr.655]
pub fn tr_announcerAddBytes(_tor: *mut tr_torrent, _type: i32, _n_bytes: u32) {
    unimplemented!("forward stub: tr_announcerAddBytes")
}
