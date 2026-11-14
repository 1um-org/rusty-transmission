// FORWARD-STUB (D-022): libtransmission/torrent-ctor.h, torrent-ctor.cc; replaced by the translation in wave 5
use crate::error::*;
use crate::session::*;
use crate::torrent::*;
use crate::torrent_magnet::*;
use crate::torrent_metainfo::*;
use crate::transmission::*;
use crate::variant::*;
use crate::*;
use std::ffi::{c_char, c_void};

pub struct tr_ctor {
    _opaque: [u8; 0],
}

impl tr_ctor {
    pub fn set_metainfo_from_magnet_link(
        &mut self,
        magnet_link: &[u8],
        error: Option<&mut tr_error>,
    ) -> bool {
        unimplemented!("forward stub: tr_ctor::set_metainfo_from_magnet_link")
    }
    pub fn set_verify_done_callback(&mut self, callback: Box<dyn Fn(*mut tr_torrent)>) {
        unimplemented!("forward stub: tr_ctor::set_verify_done_callback")
    }
    pub fn set_metainfo_from_file(
        &mut self,
        filename: &[u8],
        error: Option<&mut tr_error>,
    ) -> bool {
        unimplemented!("forward stub: tr_ctor::set_metainfo_from_file")
    }
}

pub fn tr_ctorNew(session: *const tr_session) -> *mut tr_ctor {
    unimplemented!("forward stub: tr_ctorNew")
}
pub fn tr_ctorFree(ctor: *mut tr_ctor) {
    unimplemented!("forward stub: tr_ctorFree")
}
pub fn tr_ctorSetMetainfo(
    ctor: &mut tr_ctor,
    metainfo: *const c_char,
    len: usize,
    error: Option<&mut tr_error>,
) -> bool {
    unimplemented!("forward stub: tr_ctorSetMetainfo")
}
pub fn tr_ctorSetPaused(ctor: &mut tr_ctor, mode: tr_ctorMode, paused: bool) {
    unimplemented!("forward stub: tr_ctorSetPaused")
}
pub fn tr_ctorGetMetainfo(ctor: &tr_ctor) -> *const tr_torrent_metainfo {
    unimplemented!("forward stub: tr_ctorGetMetainfo")
}

pub fn tr_ctorGetDeleteSource(ctor: *const tr_ctor, setme_do_delete: *mut bool) -> bool {
    unimplemented!("forward stub: tr_ctorGetDeleteSource")
}

pub fn tr_ctorSetDeleteSource(ctor: *mut tr_ctor, delete_source: bool) {
    unimplemented!("forward stub: tr_ctorSetDeleteSource")
}

pub fn tr_ctorSetMetainfoFromMagnetLink(
    ctor: *mut tr_ctor,
    magnet: *const c_char,
    error: *mut tr_error,
) -> bool {
    unimplemented!("forward stub: tr_ctorSetMetainfoFromMagnetLink")
}

pub fn tr_ctorSetMetainfoFromFile(
    ctor: *mut tr_ctor,
    filename: *const c_char,
    error: *mut tr_error,
) -> bool {
    unimplemented!("forward stub: tr_ctorSetMetainfoFromFile")
}

pub fn tr_ctorGetPeerLimit(ctor: *const tr_ctor, mode: tr_ctorMode, setme_count: *mut u16) -> bool {
    unimplemented!("forward stub: tr_ctorGetPeerLimit")
}

pub fn tr_ctorSetPeerLimit(ctor: *mut tr_ctor, mode: tr_ctorMode, limit: u16) {
    unimplemented!("forward stub: tr_ctorSetPeerLimit")
}

pub fn tr_ctorGetDownloadDir(
    ctor: *const tr_ctor,
    mode: tr_ctorMode,
    setme_download_dir: &mut *mut c_char,
) -> bool {
    unimplemented!("forward stub: tr_ctorGetDownloadDir")
}

pub fn tr_ctorSetDownloadDir(ctor: *mut tr_ctor, mode: tr_ctorMode, directory: *const c_char) {
    unimplemented!("forward stub: tr_ctorSetDownloadDir")
}

pub fn tr_ctorSetIncompleteDir(ctor: *mut tr_ctor, directory: *const c_char) {
    unimplemented!("forward stub: tr_ctorSetIncompleteDir")
}

pub fn tr_ctorGetPaused(
    ctor: *const tr_ctor,
    mode: tr_ctorMode,
    setme_is_paused: *mut bool,
) -> bool {
    unimplemented!("forward stub: tr_ctorGetPaused")
}

pub fn tr_ctorSetFilePriorities(
    ctor: *mut tr_ctor,
    files: *const tr_file_index_t,
    n_files: tr_file_index_t,
    priority: tr_priority_t,
) {
    unimplemented!("forward stub: tr_ctorSetFilePriorities")
}

pub fn tr_ctorSetFilesWanted(
    ctor: *mut tr_ctor,
    files: *const tr_file_index_t,
    n_files: tr_file_index_t,
    wanted: bool,
) {
    unimplemented!("forward stub: tr_ctorSetFilesWanted")
}

pub fn tr_ctorGetSourceFile(ctor: *const tr_ctor) -> *const c_char {
    unimplemented!("forward stub: tr_ctorGetSourceFile")
}
