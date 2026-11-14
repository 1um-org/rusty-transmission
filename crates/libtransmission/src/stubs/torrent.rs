// FORWARD-STUB (D-022): libtransmission/torrent.h, torrent.cc; replaced by the translation in wave 5
use crate::torrent_ctor::*;
use crate::transmission::*;
use crate::*;

pub struct tr_torrent {
    pub session: *mut tr_session,
}

pub fn tr_torrentNew(
    ctor: Option<&mut tr_ctor>,
    setme_duplicate: Option<&mut *mut tr_torrent>,
) -> *mut tr_torrent {
    unimplemented!("forward stub: tr_torrentNew")
}
pub fn tr_torrentVerify(torrent: *mut tr_torrent) {
    unimplemented!("forward stub: tr_torrentVerify")
}
