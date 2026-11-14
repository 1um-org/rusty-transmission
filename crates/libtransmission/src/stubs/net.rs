// FORWARD-STUB (D-022): libtransmission/net.h, net.cc; replaced by the translation in a later wave
use crate::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_port {
    hport_: u16,
}

impl tr_port {
    pub fn from_host(hport: u16) -> tr_port {
        unimplemented!("forward stub: tr_port::from_host")
    }
    pub fn host(&self) -> u16 {
        unimplemented!("forward stub: tr_port::host")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_diffserv_t {
    value_: i32,
}

impl tr_diffserv_t {
    pub fn new__2(value: i32) -> tr_diffserv_t {
        unimplemented!("forward stub: tr_diffserv_t::new__2")
    }
    pub fn from_string(name: &[u8]) -> Option<tr_diffserv_t> {
        unimplemented!("forward stub: tr_diffserv_t::from_string")
    }
    pub fn toString(&self) -> Vec<u8> {
        unimplemented!("forward stub: tr_diffserv_t::toString")
    }
}
