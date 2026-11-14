// FORWARD-STUB (D-022): libtransmission/transmission.h; replaced by the translation in wave 1
use crate::variant::*;
use crate::*;
use std::ffi::c_char;

pub const TR_RATIO_NA: i32 = -1;
pub const TR_RATIO_INF: i32 = -2;

pub type tr_mode_t = u16;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_encryption_mode(pub u8);
pub const TR_CLEAR_PREFERRED: tr_encryption_mode = tr_encryption_mode(0);
pub const TR_ENCRYPTION_PREFERRED: tr_encryption_mode = tr_encryption_mode(1);
pub const TR_ENCRYPTION_REQUIRED: tr_encryption_mode = tr_encryption_mode(2);

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_verify_added_mode(pub u8);
pub const TR_VERIFY_ADDED_FAST: tr_verify_added_mode = tr_verify_added_mode(0);
pub const TR_VERIFY_ADDED_FULL: tr_verify_added_mode = tr_verify_added_mode(1);

pub type tr_file_index_t = usize;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_ctorMode(pub u8);
pub const TR_FALLBACK: tr_ctorMode = tr_ctorMode(0);
pub const TR_FORCE: tr_ctorMode = tr_ctorMode(1);

pub struct tr_session {
    _opaque: [u8; 0],
}

impl tr_session {
    pub fn am_in_session_thread(&self) -> bool {
        unimplemented!("forward stub: tr_session::am_in_session_thread")
    }
}

pub fn tr_sessionInit(
    config_dir: &[u8],
    message_queueing_enabled: bool,
    settings: &tr_variant,
) -> *mut tr_session {
    unimplemented!("forward stub: tr_sessionInit")
}
pub fn tr_sessionClose(session: Option<&mut tr_session>, timeout_secs: usize) {
    unimplemented!("forward stub: tr_sessionClose")
}
pub fn tr_sessionGetDownloadDir(session: &tr_session) -> *const c_char {
    unimplemented!("forward stub: tr_sessionGetDownloadDir")
}
pub fn tr_sessionGetIncompleteDir(session: &tr_session) -> *const c_char {
    unimplemented!("forward stub: tr_sessionGetIncompleteDir")
}
pub fn tr_sessionIsIncompleteDirEnabled(session: &tr_session) -> bool {
    unimplemented!("forward stub: tr_sessionIsIncompleteDirEnabled")
}
