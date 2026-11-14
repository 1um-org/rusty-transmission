// FORWARD-STUB (D-022): libtransmission/open-files.h, open-files.cc; replaced by the translation in a later wave
use crate::*;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_open_files__Preallocation(pub u8);
impl tr_open_files__Preallocation {
    pub const None: tr_open_files__Preallocation = tr_open_files__Preallocation(0);
    pub const Sparse: tr_open_files__Preallocation = tr_open_files__Preallocation(1);
    pub const Full: tr_open_files__Preallocation = tr_open_files__Preallocation(2);
}
