//! JSON-RPC envelopes and delegation to the daemon method catalog.

use std::future::Future;

use http::StatusCode;
use serde_json::{Map, Value, json};
use tr_codec::compat::{Style, convert_incoming, convert_outgoing};
use tr_codec::rpc_types::{RpcErrorCode, RpcMethod, RpcMethodSpec};

use crate::rpc::{MethodCtx, RpcError, codec, methods};

const MAX_BATCH: usize = 256;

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

pub(crate) async fn dispatch(
    ctx: &MethodCtx,
    bytes: &[u8],
    gzip: bool,
    session: Option<&str>,
) -> codec::HttpResponse {
    dispatch_with(bytes, gzip, |method, params| async move {
        let mut value = methods::dispatch(ctx, method, params).await?;
        if method == RpcMethod::SessionGet
            && let Some(token) = session
            && let Some(field) = value.get_mut("session_id")
        {
            *field = token.into();
        }
        Ok(value)
    })
    .await
}

pub(crate) async fn dispatch_with<F, Fut>(
    bytes: &[u8],
    gzip: bool,
    mut execute: F,
) -> codec::HttpResponse
where
    F: FnMut(RpcMethod, Value) -> Fut,
    Fut: Future<Output = Result<Value, RpcError>>,
{
    let reply = match serde_json::from_slice::<Value>(bytes) {
        Ok(Value::Array(batch)) if batch.is_empty() => Reply::invalid("batch must not be empty"),
        Ok(Value::Array(batch)) if batch.len() > MAX_BATCH => {
            Reply::invalid("batch exceeds 256 requests")
        }
        Ok(Value::Array(batch)) => {
            let mut responses = Vec::with_capacity(batch.len());
            let mut status = StatusCode::OK;
            for value in batch {
                let response = invoke(value, true, &mut execute).await;
                if let Some(envelope) = response.envelope {
                    if status.is_success() && !response.status.is_success() {
                        status = response.status;
                    }
                    responses.push(envelope);
                }
            }
            if responses.is_empty() {
                Reply::notification()
            } else {
                Reply {
                    status,
                    envelope: Some(Value::Array(responses)),
                }
            }
        }
        Ok(value) => invoke(value, false, &mut execute).await,
        Err(_) => Reply::error(
            Style::Tr5,
            Value::Null,
            RpcError::new(RpcErrorCode::ParseError),
        ),
    };
    match reply.envelope {
        Some(value) => codec::json_response(reply.status, value, gzip),
        None => codec::empty(reply.status),
    }
}

async fn invoke<F, Fut>(value: Value, batch: bool, execute: &mut F) -> Reply
where
    F: FnMut(RpcMethod, Value) -> Fut,
    Fut: Future<Output = Result<Value, RpcError>>,
{
    let call = match parse_call(value, batch) {
        Ok(call) => call,
        Err(error) => return error,
    };
    let notification = call.style == Style::Tr5 && call.id.is_none();
    if notification && !call.method.has_side_effects {
        return Reply::notification();
    }
    let result = execute(call.method.method, call.params).await;
    if notification {
        return Reply::notification();
    }
    let id = call.id.unwrap_or(Value::Null);
    let result = match result {
        Ok(result) => result,
        Err(error) => return Reply::error(call.style, id, error),
    };
    let mut envelope = json!({"jsonrpc": "2.0", "result": result, "id": id});
    if call.style == Style::Tr4 {
        convert_outgoing(&mut envelope, call.style);
    }
    Reply {
        status: StatusCode::OK,
        envelope: Some(envelope),
    }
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
