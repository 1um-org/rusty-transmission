#![forbid(unsafe_code)]

use tr_codec::CodecError;
use tr_codec::wire::bt_msg::BLOCK_SIZE;

use super::ltep_state::ExtensionKind;
use super::{PeerWire, WireOptions};

#[derive(Clone, Copy)]
pub(super) enum Delivery {
    Normal,
    Choke(bool),
    Interested(bool),
    Dht,
    Fast,
    Extension(u8, ExtensionKind),
}

impl Delivery {
    pub(super) fn allowed(self, wire: &PeerWire, options: WireOptions) -> bool {
        match self {
            Self::Dht => wire.allows_dht(options.dht_enabled),
            Self::Fast => wire.remote_flags.fext,
            Self::Extension(id, kind) => kind.allowed(id, wire, options),
            _ => true,
        }
    }
}

pub(super) fn check_piece_length(len: usize) -> Result<(), CodecError> {
    match len {
        0 => Err(invalid("empty piece")),
        1..=BLOCK_SIZE => Ok(()),
        _ => Err(CodecError::TooLarge { max: BLOCK_SIZE }),
    }
}

pub(super) fn invalid(message: &str) -> CodecError {
    CodecError::Invalid(message.into())
}
