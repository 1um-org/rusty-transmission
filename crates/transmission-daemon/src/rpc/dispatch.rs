//! JSON-RPC envelopes and delegation to the daemon method catalog.

use std::future::Future;

use http::StatusCode;
use serde_json::{Map, Value, json};
use tr_codec::compat::{Style, convert_incoming, convert_outgoing};
use tr_codec::rpc_types::{RpcErrorCode, RpcMethod, RpcMethodSpec};
use tr_engine::TorrentGetReq;

use crate::rpc::gate::Gate;
use crate::rpc::prescan::{MAX_BATCH, prescan};
use crate::rpc::torrent_get_reply::{self, ChunkSource};
use crate::rpc::{MethodCtx, RpcError, codec, methods};

struct Call {
    style: Style,
    id: Option<Value>,
    method: &'static RpcMethodSpec,
    params: Value,
}

struct Reply {
    status: StatusCode,
    envelope: Option<Value>,
}

impl Reply {
    fn encode(self, out: &mut Vec<u8>) -> serde_json::Result<StatusCode> {
        if let Some(envelope) = self.envelope {
            serde_json::to_writer(out, &envelope)?;
        }
        Ok(self.status)
    }

    fn error(style: Style, id: Value, error: RpcError) -> Self {
        let status = error.status();
        let mut envelope = json!({"jsonrpc": "2.0", "error": error.into_object(), "id": id});
        if style == Style::Tr4 {
            convert_outgoing(&mut envelope, style);
        }
        Self {
            status,
            envelope: Some(envelope),
        }
    }

    fn invalid(detail: &'static str) -> Self {
        Self::error(
            Style::Tr5,
            Value::Null,
            RpcError::new(RpcErrorCode::InvalidRequest).with_detail(detail),
        )
    }

    fn notification() -> Self {
        Self {
            status: StatusCode::NO_CONTENT,
            envelope: None,
        }
    }
}

/// Bodies above this size are scanned and parsed off the reactor, once.
const OFF_REACTOR_PARSE: usize = 1024 * 1024;

type Parsed = Result<Value, Option<&'static str>>;

/// One prescan + JSON parse (off-reactor above 1 MiB) plus the body-class check.
pub(crate) async fn parse_and_enforce(bytes: &[u8]) -> Result<Parsed, StatusCode> {
    let parsed = parse_body(bytes).await;
    if bytes.len() > OFF_REACTOR_PARSE {
        codec::enforce_parsed(bytes.len(), &parsed)?;
    }
    Ok(parsed)
}

async fn parse_body(bytes: &[u8]) -> Parsed {
    fn parse(bytes: &[u8]) -> Result<Value, Option<&'static str>> {
        prescan(bytes).map_err(Some)?;
        serde_json::from_slice::<Value>(bytes).map_err(|_| None)
    }
    if bytes.len() <= OFF_REACTOR_PARSE {
        return parse(bytes);
    }
    let owned = bytes.to_vec();
    match crate::rpc::BoundRpcServer::run_blocking(move || parse(&owned)).await {
        Ok(result) => result,
        Err(_) => Err(None),
    }
}

pub(crate) async fn serve_rpc(
    request: http::Request<hyper::body::Incoming>,
    gate: &Gate,
    methods: &MethodCtx,
) -> codec::HttpResponse {
    let limit = codec::TORRENT_ADD_LIMIT;
    if let Err(status) = codec::check_declared_length_capped(request.headers(), limit) {
        return codec::empty(status);
    }
    let gzip = codec::accepts_gzip(request.headers());
    match codec::read_body_capped(request.into_body(), limit).await {
        Ok(body) => {
            let id = gate.session_id().ok();
            let session = id.as_ref().and_then(|v| v.to_str().ok());
            dispatch(methods, gate, &body, gzip, session).await
        }
        Err(status) => codec::empty(status),
    }
}

async fn dispatch(
    ctx: &MethodCtx,
    gate: &Gate,
    bytes: &[u8],
    gzip: bool,
    session: Option<&str>,
) -> codec::HttpResponse {
    let parsed = match parse_and_enforce(bytes).await {
        Ok(parsed) => parsed,
        Err(status) => return codec::empty(status),
    };
    if matches!(&parsed, Ok(Value::Array(batch)) if (1..=MAX_BATCH).contains(&batch.len())) {
        gate.record_batch();
    }
    dispatch_parsed(parsed, gzip, |method, params| async move {
        gate.record_method(method_index(method));
        if method == RpcMethod::TorrentGet {
            let req = methods::torrent_get_request(params)?;
            return Ok(MethodResult::TorrentGet(
                ChunkSource::Engine(ctx.engine.clone()),
                req,
            ));
        }
        let mut value = methods::dispatch(ctx, method, params).await?;
        if method == RpcMethod::SessionGet
            && let Some(token) = session
            && let Some(field) = value.get_mut("session_id")
        {
            *field = token.into();
        }
        Ok(MethodResult::Value(value))
    })
    .await
}

/// Position of `method` in `tr_codec::rpc_types::METHODS`.
pub(super) const fn method_index(method: RpcMethod) -> usize {
    match method {
        RpcMethod::FreeSpace => 0,
        RpcMethod::GroupGet => 1,
        RpcMethod::GroupSet => 2,
        RpcMethod::QueueMoveBottom => 3,
        RpcMethod::QueueMoveDown => 4,
        RpcMethod::QueueMoveTop => 5,
        RpcMethod::QueueMoveUp => 6,
        RpcMethod::SessionClose => 7,
        RpcMethod::SessionGet => 8,
        RpcMethod::SessionSet => 9,
        RpcMethod::SessionStats => 10,
        RpcMethod::TorrentGet => 11,
        RpcMethod::TorrentReannounce => 12,
        RpcMethod::TorrentRemove => 13,
        RpcMethod::TorrentSet => 14,
        RpcMethod::TorrentSetLocation => 15,
        RpcMethod::TorrentStart => 16,
        RpcMethod::TorrentStartNow => 17,
        RpcMethod::TorrentStop => 18,
        RpcMethod::TorrentVerify => 19,
        RpcMethod::BlocklistUpdate => 20,
        RpcMethod::PortTest => 21,
        RpcMethod::TorrentAdd => 22,
        RpcMethod::TorrentRenamePath => 23,
    }
}

pub(super) enum MethodResult {
    Value(Value),
    TorrentGet(ChunkSource, TorrentGetReq),
}

#[cfg(test)]
pub(crate) async fn dispatch_with<F, Fut>(
    bytes: &[u8],
    gzip: bool,
    mut execute: F,
) -> codec::HttpResponse
where
    F: FnMut(RpcMethod, Value) -> Fut,
    Fut: Future<Output = Result<Value, RpcError>>,
{
    dispatch_with_result(bytes, gzip, |method, params| {
        let result = execute(method, params);
        async move { result.await.map(MethodResult::Value) }
    })
    .await
}

#[cfg(test)]
pub(super) async fn dispatch_with_result<F, Fut>(
    bytes: &[u8],
    gzip: bool,
    execute: F,
) -> codec::HttpResponse
where
    F: FnMut(RpcMethod, Value) -> Fut,
    Fut: Future<Output = Result<MethodResult, RpcError>>,
{
    dispatch_parsed(parse_body(bytes).await, gzip, execute).await
}

async fn dispatch_parsed<F, Fut>(parsed: Parsed, gzip: bool, mut execute: F) -> codec::HttpResponse
where
    F: FnMut(RpcMethod, Value) -> Fut,
    Fut: Future<Output = Result<MethodResult, RpcError>>,
{
    let mut out = Vec::new();
    let status = match parsed {
        Err(Some(detail)) => Reply::invalid(detail).encode(&mut out),
        Ok(Value::Array(batch)) if batch.is_empty() => {
            Reply::invalid("batch must not be empty").encode(&mut out)
        }
        Ok(Value::Array(batch)) if batch.len() > MAX_BATCH => {
            Reply::invalid("batch exceeds 256 requests").encode(&mut out)
        }
        Ok(Value::Array(batch)) => encode_batch(batch, &mut execute, &mut out).await,
        Ok(value) => invoke(value, false, &mut execute, &mut out).await,
        Err(None) => Reply::error(
            Style::Tr5,
            Value::Null,
            RpcError::new(RpcErrorCode::ParseError),
        )
        .encode(&mut out),
    };
    match status {
        Ok(status) if !out.is_empty() => codec::json_bytes_response(status, out, gzip).await,
        Ok(status) => codec::empty(status),
        Err(_) => codec::empty(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn encode_batch<F, Fut>(
    batch: Vec<Value>,
    execute: &mut F,
    out: &mut Vec<u8>,
) -> serde_json::Result<StatusCode>
where
    F: FnMut(RpcMethod, Value) -> Fut,
    Fut: Future<Output = Result<MethodResult, RpcError>>,
{
    out.push(b'[');
    let mut status = StatusCode::OK;
    for value in batch {
        let checkpoint = out.len();
        if checkpoint > 1 {
            out.push(b',');
        }
        let reply_status = invoke(value, true, execute, out).await?;
        if reply_status == StatusCode::NO_CONTENT {
            out.truncate(checkpoint);
        } else if status.is_success() && !reply_status.is_success() {
            status = reply_status;
        }
    }
    if out.len() == 1 {
        out.clear();
        Ok(StatusCode::NO_CONTENT)
    } else {
        out.push(b']');
        Ok(status)
    }
}

async fn invoke<F, Fut>(
    value: Value,
    batch: bool,
    execute: &mut F,
    out: &mut Vec<u8>,
) -> serde_json::Result<StatusCode>
where
    F: FnMut(RpcMethod, Value) -> Fut,
    Fut: Future<Output = Result<MethodResult, RpcError>>,
{
    let call = match parse_call(value, batch) {
        Ok(call) => call,
        Err(error) => return error.encode(out),
    };
    let notification = call.style == Style::Tr5 && call.id.is_none();
    if notification && !call.method.has_side_effects {
        return Ok(StatusCode::NO_CONTENT);
    }
    let result = execute(call.method.method, call.params).await;
    if notification {
        return Ok(StatusCode::NO_CONTENT);
    }
    let id = call.id.unwrap_or(Value::Null);
    match result {
        Ok(MethodResult::Value(result)) => {
            serde_json::to_writer(out, &success_envelope(call.style, id, result))?;
            Ok(StatusCode::OK)
        }
        Ok(MethodResult::TorrentGet(source, req)) => {
            let checkpoint = out.len();
            match torrent_get_reply::encode(out, source, req, call.style, &id).await {
                Ok(()) => Ok(StatusCode::OK),
                Err(torrent_get_reply::EncodeError::Engine(error)) => {
                    out.truncate(checkpoint);
                    Reply::error(call.style, id, error.into()).encode(out)
                }
                Err(torrent_get_reply::EncodeError::Json(error)) => Err(error),
            }
        }
        Err(error) => Reply::error(call.style, id, error).encode(out),
    }
}

pub(super) fn success_envelope(style: Style, id: Value, result: Value) -> Value {
    // Move the result into the envelope, since json! would rebuild the entire tree.
    let mut envelope = Value::Object(Map::from_iter([
        ("jsonrpc".into(), "2.0".into()),
        ("result".into(), result),
        ("id".into(), id),
    ]));
    if style == Style::Tr4 {
        convert_outgoing(&mut envelope, style);
    }
    envelope
}

fn parse_call(mut value: Value, batch: bool) -> Result<Call, Reply> {
    let Some(raw) = value.as_object() else {
        return Err(Reply::invalid("request must be an object"));
    };
    let style = match raw.get("jsonrpc") {
        Some(version) if version.as_str() == Some("2.0") => Style::Tr5,
        None if !batch => {
            convert_incoming(&mut value, Style::Tr5);
            Style::Tr4
        }
        _ => return Err(Reply::invalid("JSON-RPC version must be 2.0")),
    };
    let Value::Object(raw) = value else {
        return Err(Reply::invalid("request must be an object"));
    };
    parse_object(raw, style)
}

fn parse_object(mut raw: Map<String, Value>, style: Style) -> Result<Call, Reply> {
    let id = raw.remove("id");
    if id
        .as_ref()
        .is_some_and(|id| !(id.is_null() || id.is_number() || id.is_string()))
    {
        return Err(Reply::invalid("id must be a string, number, or null"));
    }
    let name = raw.get("method").and_then(Value::as_str);
    if name.is_none() && style == Style::Tr5 {
        return Err(Reply::invalid("method must be a string"));
    }
    let method = methods::resolve(name.unwrap_or_default()).map_err(|error| {
        if style == Style::Tr5 && id.is_none() {
            Reply::notification()
        } else {
            Reply::error(style, id.clone().unwrap_or(Value::Null), error)
        }
    })?;
    Ok(Call {
        style,
        id,
        method,
        params: raw.remove("params").unwrap_or(Value::Null),
    })
}
