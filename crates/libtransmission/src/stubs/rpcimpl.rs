// FORWARD-STUB (D-022): libtransmission/rpcimpl.h, rpcimpl.cc; replaced by the translation in wave 5
use crate::*;

pub const Version: &[u8] = b"2.0";

pub mod Error {
    #[repr(transparent)]
    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
    pub struct Code(pub i16);

    pub const PARSE_ERROR: Code = Code(-32700);
    pub const INVALID_REQUEST: Code = Code(-32600);
    pub const METHOD_NOT_FOUND: Code = Code(-32601);
    pub const INVALID_PARAMS: Code = Code(-32602);
    pub const INTERNAL_ERROR: Code = Code(-32603);
    pub const SUCCESS: Code = Code(0);
    pub const SET_ANNOUNCE_LIST: Code = Code(SUCCESS.0 + 1);
    pub const INVALID_TRACKER_LIST: Code = Code(SET_ANNOUNCE_LIST.0 + 1);
    pub const PATH_NOT_ABSOLUTE: Code = Code(INVALID_TRACKER_LIST.0 + 1);
    pub const UNRECOGNIZED_INFO: Code = Code(PATH_NOT_ABSOLUTE.0 + 1);
    pub const SYSTEM_ERROR: Code = Code(UNRECOGNIZED_INFO.0 + 1);
    pub const FILE_IDX_OOR: Code = Code(SYSTEM_ERROR.0 + 1);
    pub const PIECE_IDX_OOR: Code = Code(FILE_IDX_OOR.0 + 1);
    pub const HTTP_ERROR: Code = Code(PIECE_IDX_OOR.0 + 1);
    pub const CORRUPT_TORRENT: Code = Code(HTTP_ERROR.0 + 1);

    pub fn to_string(code: Code) -> &'static [u8] {
        unimplemented!("forward stub: Error::to_string")
    }
}
