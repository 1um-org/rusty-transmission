// FORWARD-STUB (D-022): libtransmission/peer-io.h, peer-io.cc; replaced by the translation in a later wave
use crate::*;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_preferred_transport(pub u8);
pub const TR_PREFER_UTP: tr_preferred_transport = tr_preferred_transport(0);
pub const TR_PREFER_TCP: tr_preferred_transport = tr_preferred_transport(1);
pub const TR_NUM_PREFERRED_TRANSPORT: tr_preferred_transport = tr_preferred_transport(2);
