//! Method context, route resolution, and RPC errors.

use http::StatusCode;
use tr_codec::rpc_types::{
    JsonRpcErrorData, JsonRpcErrorObj, RpcErrorCode, RpcMethodSpec, lookup_method,
};
use tr_engine::{
    EngineError, EngineHandle, EngineHandleError, PrivacyProfile, StorageRoots, TorrentError,
};

pub use tr_codec::rpc_types::{METHODS, RpcMethod};

use super::RpcShutdown;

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
}

impl RpcError {
    pub const fn new(code: RpcErrorCode) -> Self {
        Self {
            code,
            http: None,
            detail: None,
        }
    }

    pub const fn transport(code: RpcErrorCode, http: HttpFailure) -> Self {
        Self {
            code,
            http: Some(http),
            detail: None,
        }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub const fn status(&self) -> StatusCode {
        match self.http {
            Some(http) => http.status(),
            None => StatusCode::OK,
        }
    }

    pub fn into_object(self) -> JsonRpcErrorObj {
        JsonRpcErrorObj {
            code: self.code.code(),
            message: self.code.message().into(),
            data: self.detail.map(|error| JsonRpcErrorData {
                error_string: Some(error),
                result: None,
            }),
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
        if let EngineError::Io(inner) = &error
            && let Some(torrent) = inner
                .get_ref()
                .and_then(|cause| cause.downcast_ref::<TorrentError>())
        {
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
        TorrentError::InvalidMetadata(_) => RpcErrorCode::CorruptTorrent,
        TorrentError::InvalidArgument(_)
        | TorrentError::InvalidState(_)
        | TorrentError::Duplicate
        | TorrentError::NotFound => RpcErrorCode::InvalidParams,
        _ => RpcErrorCode::SystemError,
    };
    RpcError::new(code).with_detail(error.to_string())
}
