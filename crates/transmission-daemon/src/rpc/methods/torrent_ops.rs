use serde_json::Value;
use tr_codec::rpc_types::RpcErrorCode;
use tr_engine::{EngineError, TorrentAction};

use super::{Args, MethodCtx, RpcError, absolute_path, required_string, torrent_get};

pub(super) async fn action(
    ctx: &MethodCtx,
    args: Args,
    action: TorrentAction,
) -> Result<Value, RpcError> {
    Ok(ctx
        .engine
        .torrent_action(torrent_get::ids(args.get("ids")), action)
        .await?)
}

pub(super) async fn remove(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    Ok(ctx.engine.torrent_remove(Value::Object(args)).await?)
}

pub(super) async fn set_location(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    absolute_path(required_string(&args, "location")?)?;
    Ok(ctx.engine.torrent_set_location(Value::Object(args)).await?)
}

pub(super) async fn rename_path(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    required_string(&args, "path")?;
    required_string(&args, "name")?;
    ctx.engine.torrent_rename_path(Value::Object(args)).await.map_err(|error| {
        if matches!(&error, EngineError::Io(inner) if inner.raw_os_error() == Some(nix::errno::Errno::EINVAL as i32)) {
            return RpcError::new(RpcErrorCode::InvalidParams).with_detail(error.to_string());
        }
        error.into()
    })
}
