use serde_json::Value;
use tr_engine::TorrentAction;

use super::{Args, MethodCtx, RpcError, invalid, torrent_ops};

pub(super) async fn move_queue(
    ctx: &MethodCtx,
    args: Args,
    action: TorrentAction,
) -> Result<Value, RpcError> {
    torrent_ops::action(ctx, args, action).await
}

pub(super) async fn get(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    let mut names = Vec::new();
    if let Some(value) = args.get("name") {
        let values = value
            .as_array()
            .map_or_else(|| std::slice::from_ref(value), Vec::as_slice);
        names.extend(values.iter().filter_map(Value::as_str).map(str::to_owned));
    }
    Ok(ctx
        .engine
        .group_get((!names.is_empty()).then_some(names))
        .await?)
}

pub(super) async fn set(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    if args
        .get("name")
        .and_then(Value::as_str)
        .is_none_or(|name| name.trim().is_empty())
    {
        return Err(invalid("No group name given"));
    }
    for key in ["speed_limit_down", "speed_limit_up"] {
        if let Some(value) = args.get(key)
            && value.as_i64().is_none_or(|speed| speed < 0)
        {
            return Err(invalid(format!("{key} must be a nonnegative integer")));
        }
    }
    Ok(ctx.engine.group_set(Value::Object(args)).await?)
}
