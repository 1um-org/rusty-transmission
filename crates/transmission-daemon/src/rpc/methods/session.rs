use serde_json::Value;
use tr_codec::rpc_types::lookup_session_key;

use super::{Args, MethodCtx, RpcError};

pub(super) async fn get(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    let fields = args.get("fields").and_then(Value::as_array).map(|fields| {
        fields
            .iter()
            .filter_map(Value::as_str)
            .filter(|field| lookup_session_key(field).is_some())
            .map(str::to_owned)
            .collect()
    });
    Ok(ctx.engine.session_get(fields).await?)
}

pub(super) async fn set(ctx: &MethodCtx, mut args: Args) -> Result<Value, RpcError> {
    args.retain(|key, _| lookup_session_key(key).is_some_and(|spec| spec.writable));
    for key in ["download_dir", "incomplete_dir"] {
        if let Some(path) = args.get(key).and_then(Value::as_str) {
            super::absolute_path(path)?;
        }
    }
    // The engine checks all VpnStrict locks and roots before applying the patch.
    Ok(ctx.engine.session_set(Value::Object(args)).await?)
}

pub(super) async fn stats(ctx: &MethodCtx) -> Result<Value, RpcError> {
    Ok(ctx.engine.session_stats().await?)
}

pub(super) fn close(ctx: &MethodCtx) -> Result<Value, RpcError> {
    ctx.request_shutdown()?;
    Ok(Value::Object(Args::new()))
}
