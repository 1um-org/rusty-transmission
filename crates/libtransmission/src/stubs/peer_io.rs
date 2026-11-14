// FORWARD-STUB (D-022): libtransmission/peer-io.h, peer-io.cc; replaced by the translation in a later wave
// [deviation: peer_io.001]
use crate::transmission::*;
use crate::*;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_preferred_transport(pub u8);
pub const TR_PREFER_UTP: tr_preferred_transport = tr_preferred_transport(0);
pub const TR_PREFER_TCP: tr_preferred_transport = tr_preferred_transport(1);
pub const TR_NUM_PREFERRED_TRANSPORT: tr_preferred_transport = tr_preferred_transport(2);

// [deviation: peer_io.001]
// tr_peerIo (peer-io.h, wave 4): the type only, for bandwidth.cc (LC). Members are added with the translation.
pub struct tr_peerIo {
    _opaque: [u8; 0],
}

// [deviation: peer_io.001]
impl tr_peerIo {
    // [deviation: peer_io.002]
    pub fn utp_init(ctx: *mut tr_libutp_sys::utp_context) {
        unimplemented!("forward stub: tr_peerIo::utp_init")
    }
    pub fn set_priority(&mut self, priority: tr_priority_t) {
        unimplemented!("forward stub: tr_peerIo::set_priority")
    }
    pub fn priority(&self) -> tr_priority_t {
        unimplemented!("forward stub: tr_peerIo::priority")
    }
    pub fn flush(&mut self, dir: tr_direction, byte_limit: usize) -> usize {
        unimplemented!("forward stub: tr_peerIo::flush")
    }
    pub fn flush_outgoing_protocol_msgs(&mut self) {
        unimplemented!("forward stub: tr_peerIo::flush_outgoing_protocol_msgs")
    }
    pub fn set_enabled(&mut self, dir: tr_direction, is_enabled: bool) {
        unimplemented!("forward stub: tr_peerIo::set_enabled")
    }
    pub fn has_bandwidth_left(&self, dir: tr_direction) -> bool {
        unimplemented!("forward stub: tr_peerIo::has_bandwidth_left")
    }
}
