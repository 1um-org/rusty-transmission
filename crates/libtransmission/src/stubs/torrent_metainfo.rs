// FORWARD-STUB (D-022): libtransmission/torrent-metainfo.h, torrent-metainfo.cc; replaced by the translation in wave 5
use crate::transmission::*;
use crate::*;

pub struct tr_torrent_metainfo {
    _opaque: [u8; 0],
}

impl tr_torrent_metainfo {
    pub fn file_count(&self) -> tr_file_index_t {
        unimplemented!("forward stub: tr_torrent_metainfo::file_count")
    }
    pub fn file_subpath(&self, i: tr_file_index_t) -> &Vec<u8> {
        unimplemented!("forward stub: tr_torrent_metainfo::file_subpath")
    }
    pub fn file_size(&self, i: tr_file_index_t) -> u64 {
        unimplemented!("forward stub: tr_torrent_metainfo::file_size")
    }
    pub fn total_size(&self) -> u64 {
        unimplemented!("forward stub: tr_torrent_metainfo::total_size")
    }
    pub fn piece_size(&self) -> u32 {
        unimplemented!("forward stub: tr_torrent_metainfo::piece_size")
    }
}
