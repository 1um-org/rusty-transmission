use std::io::ErrorKind;

use serde_json::Value;
use tr_codec::rpc_types::RpcErrorCode;
use tr_engine::{EngineError, TorrentError};

use super::{Args, MethodCtx, RpcError, absolute_path, invalid, torrent_error};

pub(super) async fn add(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    let filename = nonempty(&args, "filename");
    if filename.is_none() && nonempty(&args, "metainfo").is_none() {
        return Err(invalid("no filename or metainfo specified"));
    }
    if let Some(directory) = args.get("download_dir").and_then(Value::as_str) {
        absolute_path(directory)?;
    }
    let from_http = filename.is_some_and(|name| {
        let scheme = name.split_once("://").map(|(scheme, _)| scheme);
        scheme.is_some_and(|scheme| {
            scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
        })
    });
    ctx.engine
        .torrent_add(Value::Object(args))
        .await
        .map_err(|error| classify(error, from_http))
}

fn nonempty<'a>(args: &'a Args, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
}

fn classify(error: EngineError, from_http: bool) -> RpcError {
    let code = match &error {
        EngineError::Codec(_) if from_http => RpcErrorCode::CorruptTorrent,
        EngineError::Codec(_) => RpcErrorCode::UnrecognizedInfo,
        EngineError::Io(_) if from_http && torrent_error(&error).is_none() => {
            let mapped = RpcError::from(error);
            if mapped.http.is_some() {
                return mapped;
            }
            return RpcError::new(RpcErrorCode::HttpError).with_detail(mapped.to_string());
        }
        EngineError::Io(inner) if inner.kind() == ErrorKind::NotFound => {
            RpcErrorCode::UnrecognizedInfo
        }
        _ => match torrent_error(&error) {
            Some(TorrentError::InvalidArgument(detail))
                if detail.starts_with("invalid base64") || detail == "incomplete base64 data" =>
            {
                RpcErrorCode::UnrecognizedInfo
            }
            _ => return error.into(),
        },
    };
    RpcError::new(code).with_detail(error.to_string())
}
