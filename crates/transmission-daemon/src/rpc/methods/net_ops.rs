use serde_json::{Value, json};
use tr_codec::rpc_types::RpcErrorCode;
use tr_engine::EngineError;

use super::{Args, MethodCtx, RpcError, absolute_path, required_string};

pub(super) async fn free_space(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    let name = required_string(&args, "path")?;
    let path = absolute_path(name)?.to_path_buf();
    ctx.engine.free_space(path).await.map_err(|error| {
        let is_io = matches!(error, EngineError::Io(_));
        let mapped = RpcError::from(error);
        if is_io && mapped.http.is_none() {
            return RpcError::new(RpcErrorCode::SystemError)
                .with_detail(mapped.to_string())
                .with_result(json!({"path":name,"size_bytes":-1,"total_size":-1}));
        }
        mapped
    })
}

pub(super) async fn blocklist_update(ctx: &MethodCtx) -> Result<Value, RpcError> {
    // The engine owns the HTTP job and caps decompressed blocklists before installation.
    ctx.engine.blocklist_update().await.map_err(blocklist_error)
}

pub(super) fn blocklist_error(error: EngineError) -> RpcError {
    let status = match &error {
        EngineError::Io(inner) if inner.raw_os_error().is_none() => inner
            .to_string()
            .split_whitespace()
            .next()
            .and_then(|value| value.parse::<u16>().ok())
            .and_then(|value| http::StatusCode::from_u16(value).ok()),
        _ => None,
    };
    let mut mapped = fetch_error(error);
    if mapped.code == RpcErrorCode::HttpError {
        let (reason, code) = match status {
            Some(s) => (s.canonical_reason().unwrap_or("Unknown"), s.as_u16()),
            None => ("No Response", 0),
        };
        mapped.detail = Some(format!("Couldn't fetch blocklist: {reason} ({code})"));
    }
    mapped
}

pub(super) async fn port_test(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    if ctx.profile.is_strict() {
        return Err(EngineError::PrivacyBlocked("port testing is disabled".into()).into());
    }
    ctx.engine
        .port_test(Value::Object(args))
        .await
        .map_err(fetch_error)
}

fn fetch_error(error: EngineError) -> RpcError {
    let fetch_failure = matches!(
        error,
        EngineError::Io(_) | EngineError::ProxyRejected(_) | EngineError::TlsCpuFloor
    );
    let mapped = RpcError::from(error);
    if fetch_failure && mapped.http.is_none() && mapped.code == RpcErrorCode::InternalError {
        return RpcError::new(RpcErrorCode::HttpError).with_detail(mapped.to_string());
    }
    mapped
}
