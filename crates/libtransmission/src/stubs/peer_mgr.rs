// FORWARD-STUB (D-022): libtransmission/peer-mgr.h, peer-mgr.cc; replaced by the translation in a later wave
use crate::net::*;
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
