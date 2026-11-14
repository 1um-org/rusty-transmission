// FORWARD-STUB (D-022): libtransmission/torrent-magnet.h, torrent-magnet.cc; replaced by the translation in wave 5
use crate::error::*;
use crate::session::*;
use crate::torrent::*;
use crate::torrent_ctor::*;
use crate::torrent_metainfo::*;
use crate::transmission::*;
use crate::variant::*;
use crate::*;
use std::ffi::{c_char, c_void};

pub fn tr_torrentGetMagnetLink(tor: *const tr_torrent) -> Vec<u8> {
    unimplemented!("forward stub: tr_torrentGetMagnetLink")
}

pub fn tr_torrentGetMagnetLinkToBuf(tor: *const tr_torrent, buf: *mut u8, buflen: usize) -> usize {
    unimplemented!("forward stub: tr_torrentGetMagnetLinkToBuf")
}
