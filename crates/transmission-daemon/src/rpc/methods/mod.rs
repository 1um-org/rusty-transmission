//! Method context, route resolution, and RPC errors.

use std::path::Path;

use http::StatusCode;
use serde_json::{Map, Value};
use tr_codec::rpc_types::{
    JsonRpcErrorData, JsonRpcErrorObj, RpcErrorCode, RpcMethodSpec, lookup_method,
};
use tr_engine::{
    EngineError, EngineHandle, EngineHandleError, PrivacyProfile, StorageRoots, TorrentAction,
    TorrentError,
};

pub use tr_codec::rpc_types::{METHODS, RpcMethod};

use super::RpcShutdown;

mod net_ops;
mod queue_group;
mod session;
mod torrent_add;
mod torrent_get;
mod torrent_ops;
mod torrent_set;

#[cfg(test)]
mod methods_tests;

type Args = Map<String, Value>;

#[derive(Clone)]
pub struct MethodCtx {
    pub engine: EngineHandle,
    pub roots: StorageRoots,
    pub profile: PrivacyProfile,
    shutdown: Option<RpcShutdown>,
}

impl MethodCtx {
    pub fn new(engine: EngineHandle, roots: StorageRoots, profile: PrivacyProfile) -> Self {
        Self {
            engine,
            roots,
            profile,
            shutdown: None,
        }
    }
    pub(super) fn with_shutdown(mut self, shutdown: RpcShutdown) -> Self {
        self.shutdown = Some(shutdown);
        self
    }

    pub fn request_shutdown(&self) -> Result<(), RpcError> {
        let shutdown = self
            .shutdown
            .as_ref()
            .ok_or_else(|| RpcError::new(RpcErrorCode::InternalError))?;
        shutdown.request();
        Ok(())
    }
}

/// Resolves canonical Tr5 method names. Compatibility translation precedes route lookup.
pub fn resolve(method: &str) -> Result<&'static RpcMethodSpec, RpcError> {
    lookup_method(method).ok_or_else(|| RpcError::new(RpcErrorCode::MethodNotFound))
}

/// Dispatch a method with canonical Tr5 parameters. The transport converts older wire envelopes.
pub async fn dispatch(
    ctx: &MethodCtx,
    method: RpcMethod,
    params: Value,
) -> Result<Value, RpcError> {
    let args = match params {
        Value::Null => Args::new(),
        Value::Object(args) => args,
        _ => return Err(invalid("params must be an object")),
    };
    use RpcMethod::*;
    match method {
        SessionGet => session::get(ctx, args).await,
        SessionSet => session::set(ctx, args).await,
        SessionStats => session::stats(ctx).await,
        SessionClose => session::close(ctx),
        TorrentGet => torrent_get::get(ctx, args).await,
        TorrentAdd => torrent_add::add(ctx, args).await,
        TorrentSet => torrent_set::set(ctx, args).await,
        TorrentStart => torrent_ops::action(ctx, args, TorrentAction::Start).await,
        TorrentStartNow => torrent_ops::action(ctx, args, TorrentAction::StartNow).await,
        TorrentStop => torrent_ops::action(ctx, args, TorrentAction::Stop).await,
        TorrentVerify => torrent_ops::action(ctx, args, TorrentAction::Verify).await,
        TorrentReannounce => torrent_ops::action(ctx, args, TorrentAction::Reannounce).await,
        TorrentRemove => torrent_ops::remove(ctx, args).await,
        TorrentSetLocation => torrent_ops::set_location(ctx, args).await,
        TorrentRenamePath => torrent_ops::rename_path(ctx, args).await,
        QueueMoveBottom => torrent_ops::action(ctx, args, TorrentAction::MoveBottom).await,
        QueueMoveDown => torrent_ops::action(ctx, args, TorrentAction::MoveDown).await,
        QueueMoveTop => torrent_ops::action(ctx, args, TorrentAction::MoveTop).await,
        QueueMoveUp => torrent_ops::action(ctx, args, TorrentAction::MoveUp).await,
        GroupGet => queue_group::get(ctx, args).await,
        GroupSet => queue_group::set(ctx, args).await,
        FreeSpace => net_ops::free_space(ctx, args).await,
        BlocklistUpdate => net_ops::blocklist_update(ctx).await,
        PortTest => net_ops::port_test(ctx, args).await,
    }
}

fn invalid(detail: impl Into<String>) -> RpcError {
    RpcError::new(RpcErrorCode::InvalidParams).with_detail(detail)
}

fn required_string<'a>(args: &'a Args, key: &str) -> Result<&'a str, RpcError> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(format!("missing {key}")))
}

fn absolute_path(path: &str) -> Result<&Path, RpcError> {
    let path = Path::new(path);
    if !path.is_absolute() {
        return Err(RpcError::new(RpcErrorCode::PathNotAbsolute));
    }
    Ok(path)
}

fn torrent_error(error: &EngineError) -> Option<&TorrentError> {
    let EngineError::Io(error) = error else {
        return None;
    };
    error.get_ref()?.downcast_ref()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpFailure {
    BadRequest,
    Unauthorized,
    Forbidden,
    Conflict,
    PayloadTooLarge,
    MisdirectedRequest,
    RequestHeaderFieldsTooLarge,
    ServiceUnavailable,
}

impl HttpFailure {
    pub const fn status(self) -> StatusCode {
        match self {
            Self::BadRequest => StatusCode::BAD_REQUEST,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::Conflict => StatusCode::CONFLICT,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::MisdirectedRequest => StatusCode::MISDIRECTED_REQUEST,
            Self::RequestHeaderFieldsTooLarge => StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE,
            Self::ServiceUnavailable => StatusCode::SERVICE_UNAVAILABLE,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RpcError {
    pub code: RpcErrorCode,
    pub http: Option<HttpFailure>,
    pub detail: Option<String>,
    pub result: Option<Value>,
}

impl RpcError {
    pub const fn new(code: RpcErrorCode) -> Self {
        Self {
            code,
            http: None,
            detail: None,
            result: None,
        }
    }

    pub const fn transport(code: RpcErrorCode, http: HttpFailure) -> Self {
        Self {
            code,
            http: Some(http),
            detail: None,
            result: None,
        }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    fn with_result(mut self, result: Value) -> Self {
        self.result = Some(result);
        self
    }

    pub const fn status(&self) -> StatusCode {
        match self.http {
            Some(http) => http.status(),
            None => StatusCode::OK,
        }
    }

    pub fn into_object(self) -> JsonRpcErrorObj {
        let data = (self.detail.is_some() || self.result.is_some()).then_some(JsonRpcErrorData {
            error_string: self.detail,
            result: self.result,
        });
        JsonRpcErrorObj {
            code: self.code.code(),
            message: self.code.message().into(),
            data,
        }
    }
}

impl std::fmt::Display for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(
            self.detail
                .as_deref()
                .unwrap_or_else(|| self.code.message()),
        )
    }
}

impl std::error::Error for RpcError {}

impl From<EngineError> for RpcError {
    fn from(error: EngineError) -> Self {
        if let Some(error) = EngineHandleError::from_engine_error(&error) {
            return Self::transport(RpcErrorCode::InternalError, HttpFailure::ServiceUnavailable)
                .with_detail(error.to_string());
        }
        if let Some(torrent) = torrent_error(&error) {
            return classify_torrent(torrent);
        }
        let code = match &error {
            EngineError::PrivacyBlocked(_)
            | EngineError::PathEscape(_)
            | EngineError::InvalidUrl(_)
            | EngineError::Codec(_) => RpcErrorCode::InvalidParams,
            _ => RpcErrorCode::InternalError,
        };
        Self::new(code).with_detail(error.to_string())
    }
}

impl From<TorrentError> for RpcError {
    fn from(error: TorrentError) -> Self {
        match error {
            TorrentError::Storage(error) => error.into(),
            error => classify_torrent(&error),
        }
    }
}

fn classify_torrent(error: &TorrentError) -> RpcError {
    let code = match error {
        TorrentError::UnsupportedUrlScheme(_) => RpcErrorCode::HttpError,
        TorrentError::InvalidMetadata(_) | TorrentError::MetadataHashMismatch => {
            RpcErrorCode::CorruptTorrent
        }
        TorrentError::InvalidArgument(_)
        | TorrentError::InvalidState(_)
        | TorrentError::Duplicate
        | TorrentError::NotFound => RpcErrorCode::InvalidParams,
        _ => RpcErrorCode::SystemError,
    };
    RpcError::new(code).with_detail(error.to_string())
}
