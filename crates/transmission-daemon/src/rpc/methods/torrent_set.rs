use serde_json::Value;
use tr_codec::{CodecError, rpc_types::RpcErrorCode};
use tr_engine::{EngineError, TorrentError};

use super::{Args, MethodCtx, RpcError, torrent_error};

pub(super) async fn set(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    // Empty file index arrays are part of the protocol. Preserve them for the engine.
    ctx.engine
        .torrent_set(Value::Object(args))
        .await
        .map_err(classify)
}

pub(super) fn classify(error: EngineError) -> RpcError {
    if let EngineError::Codec(CodecError::Invalid(detail)) = &error
        && matches!(
            detail.as_str(),
            "announce list unchanged" | "error setting announce list"
        )
    {
        return RpcError::new(RpcErrorCode::SetAnnounceList).with_detail(detail);
    }
    let Some(TorrentError::InvalidArgument(detail)) = torrent_error(&error) else {
        return error.into();
    };
    let code = if detail.starts_with("invalid file index in ") {
        RpcErrorCode::FileIdxOor
    } else if detail == "sequential download start is outside the torrent piece range" {
        RpcErrorCode::PieceIdxOor
    } else if detail.starts_with("invalid tracker_list") {
        RpcErrorCode::InvalidTrackerList
    } else if detail.starts_with("invalid tracker ")
        || matches!(
            detail.as_str(),
            "invalid tracker_replace" | "announce list unchanged" | "error setting announce list"
        )
    {
        RpcErrorCode::SetAnnounceList
    } else {
        return error.into();
    };
    RpcError::new(code).with_detail(detail)
}
