//! RPC request gates and common response metadata.

#![allow(clippy::disallowed_types)]

use std::io;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use http::header::{
    ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN,
    CONTENT_SECURITY_POLICY, CONTENT_TYPE, DATE, HOST, LOCATION, SERVER, WWW_AUTHENTICATE,
    X_FRAME_OPTIONS,
};
use http::{HeaderValue, Method, Request, Response, StatusCode};
use http_body_util::Full;
use tr_codec::rpc_types::RPC_VERSION_SEMVER;
use tr_engine::{ClockMode, EngineError, RngMode};

use super::RpcSettings;
use super::acl::Whitelist;
use super::auth::{Attempts, Credentials};
use super::csrf::{self, RPC_VERSION, SESSION_ID, Tokens};

mod date;
#[cfg(test)]
mod tests;

use date::http_date;

type GateResponse = Response<Full<Bytes>>;

#[derive(Clone, Copy)]
pub(super) enum RequestPeer {
    Tcp(IpAddr),
    Unix,
}

#[derive(Clone)]
pub(super) struct Gate {
    state: Arc<Mutex<State>>,
    clock: ClockMode,
}

struct State {
    credentials: Option<Credentials>,
    attempts: Attempts,
    attempt_threshold: Option<u64>,
    addresses: Option<Whitelist>,
    hosts: Option<Whitelist>,
    prefix: String,
    redirect: HeaderValue,
    tokens: Tokens,
}

impl Gate {
    pub(super) fn new(
        settings: &RpcSettings,
        clock: ClockMode,
        rng: RngMode,
    ) -> Result<Self, EngineError> {
        let prefix = settings.url.clone();
        if !prefix.starts_with('/') || prefix.starts_with("//") || !prefix.ends_with('/') {
            let err = io::Error::new(io::ErrorKind::InvalidInput, "invalid RPC URL prefix");
            return Err(err.into());
        }
        let redirect = format!("{prefix}web/").parse().map_err(io::Error::other)?;
        let (credentials, addresses, hosts) = policy(settings);
        let state = State {
            credentials,
            attempts: Attempts::default(),
            attempt_threshold: settings
                .anti_brute_force_enabled
                .then_some(settings.anti_brute_force_threshold),
            addresses,
            hosts,
            prefix,
            redirect,
            tokens: Tokens::new(rng, clock.now_unix())?,
        };
        Ok(Self {
            state: Arc::new(Mutex::new(state)),
            clock,
        })
    }

    /// Returns the response for a completed gate decision. An absent response admits dispatch.
    pub(super) fn check<B>(&self, peer: RequestPeer, request: &Request<B>) -> Option<GateResponse> {
        let now = self.clock.now_unix();
        let mut response = match self.state.lock() {
            Ok(mut state) => state.check(peer, request, now)?,
            Err(_) => html(StatusCode::SERVICE_UNAVAILABLE, ""),
        };
        self.decorate(&mut response);
        Some(response)
    }

    pub(super) fn decorate<B>(&self, response: &mut Response<B>) {
        let headers = response.headers_mut();
        headers.insert(SERVER, HeaderValue::from_static("Transmission"));
        headers.insert(X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN"));
        headers.insert(
            CONTENT_SECURITY_POLICY,
            HeaderValue::from_static("frame-ancestors 'self'"),
        );
        headers.insert(DATE, http_date(self.clock.now_unix()));
    }

    /// Applies new anti-brute-force settings to the live gate.
    pub(super) fn set_anti_brute_force(&self, enabled: bool, threshold: u64) {
        if let Ok(mut state) = self.state.lock() {
            state.attempt_threshold = enabled.then_some(threshold.max(1));
            if !enabled {
                state.attempts = Attempts::default();
            }
        }
    }

    /// Swaps credentials, whitelist and host whitelist on the live gate.
    pub(super) fn apply(&self, settings: &RpcSettings) {
        if let Ok(mut state) = self.state.lock() {
            (state.credentials, state.addresses, state.hosts) = policy(settings);
        }
    }

    pub(super) fn session_id(&self) -> Result<HeaderValue, EngineError> {
        let now = self.clock.now_unix();
        let mut state = self
            .state
            .lock()
            .map_err(|_| io::Error::other("RPC gate unavailable"))?;
        state.tokens.current(now).cloned()
    }
}

type Policy = (Option<Credentials>, Option<Whitelist>, Option<Whitelist>);

fn policy(settings: &RpcSettings) -> Policy {
    (
        settings.authentication_required.then(|| Credentials {
            username: settings.username.clone(),
            salted_password: settings.password.clone(),
        }),
        settings
            .whitelist_enabled
            .then(|| Whitelist::parse(&settings.whitelist)),
        settings
            .host_whitelist_enabled
            .then(|| Whitelist::parse(&settings.host_whitelist)),
    )
}

impl State {
    fn check<B>(
        &mut self,
        peer: RequestPeer,
        request: &Request<B>,
        now: i64,
    ) -> Option<GateResponse> {
        let address = match peer {
            RequestPeer::Tcp(address) => Some(address.to_canonical()),
            RequestPeer::Unix => None,
        };
        if let Some(address) = address {
            if let Some(threshold) = self.attempt_threshold
                && self.attempts.blocked(address, threshold, now)
            {
                return Some(html(StatusCode::FORBIDDEN, ""));
            }
            let ip_ok = self.addresses.as_ref().is_none_or(|a| a.allows_ip(address));
            if !ip_ok {
                return Some(html(StatusCode::FORBIDDEN, ""));
            }
        }
        let method = request.method();
        if !matches!(*method, Method::GET | Method::POST | Method::OPTIONS) {
            return Some(html(StatusCode::NOT_IMPLEMENTED, ""));
        }

        if method == Method::OPTIONS {
            return Some(preflight());
        }
        let headers = request.headers();
        if let Some(credentials) = &self.credentials
            && !credentials.allows(headers)
        {
            if self.attempt_threshold.is_some()
                && headers.contains_key(http::header::AUTHORIZATION)
                && let Some(address) = address
            {
                self.attempts.failed(address, now);
            }
            let mut response = reply(StatusCode::UNAUTHORIZED, Bytes::new());
            let hdr = HeaderValue::from_static("Basic realm=\"Transmission\"");
            response.headers_mut().insert(WWW_AUTHENTICATE, hdr);
            return Some(response);
        }
        if let Some(address) = address {
            self.attempts.succeeded(address);
        }

        let path = request.uri().path();
        let location = path.strip_prefix(&self.prefix).unwrap_or_default();
        if location.is_empty() || location == "web" {
            let mut response = html(StatusCode::MOVED_PERMANENTLY, "");
            let loc = self.redirect.clone();
            response.headers_mut().insert(LOCATION, loc);
            return Some(response);
        }
        if location.starts_with("web/") {
            return Some(not_found(request));
        }
        let host_ok = self.hosts.as_ref().is_none_or(|a| a.allows_host(headers));
        if address.is_some() && self.credentials.is_none() && !host_ok {
            let host = sanitized_host(headers);
            log::warn!(
                "RPC rejected Host '{host}' (421); add it to rpc-host-whitelist or enable \
                 rpc-authentication-required"
            );
            let msg = "<p>The RPC hostname is not allowed.</p>";
            return Some(html(StatusCode::MISDIRECTED_REQUEST, msg));
        }

        let Ok(token) = self.tokens.current(now) else {
            return Some(html(StatusCode::SERVICE_UNAVAILABLE, ""));
        };
        if !csrf::matches(headers, token) {
            let msg = "<p>Resend the request with the session ID from this response.</p>";
            let mut response = html(StatusCode::CONFLICT, msg);
            response.headers_mut().insert(SESSION_ID, token.clone());
            let ver = HeaderValue::from_static(RPC_VERSION_SEMVER);
            response.headers_mut().insert(RPC_VERSION, ver);
            return Some(response);
        }
        if location.starts_with("rpc") {
            return (method != Method::POST).then(|| html(StatusCode::METHOD_NOT_ALLOWED, ""));
        }
        Some(not_found(request))
    }
}

fn preflight() -> GateResponse {
    let mut response = reply(StatusCode::OK, Bytes::new());
    let headers = response.headers_mut();
    headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    headers.insert(
        ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, OPTIONS"),
    );
    headers.insert(
        ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Authorization, Content-Type, X-Transmission-Session-Id"),
    );
    response
}

fn reply(status: StatusCode, body: Bytes) -> GateResponse {
    let mut response = Response::new(Full::new(body));
    *response.status_mut() = status;
    response
}

fn html(status: StatusCode, detail: &str) -> GateResponse {
    let reason = status.canonical_reason().unwrap_or_default();
    let body = format!("<h1>{}: {reason}</h1>{detail}", status.as_u16());
    let mut response = reply(status, Bytes::from(body));
    let ct = HeaderValue::from_static("text/html; charset=UTF-8");
    response.headers_mut().insert(CONTENT_TYPE, ct);
    response
}

fn not_found<B>(request: &Request<B>) -> GateResponse {
    let mut location = String::new();
    for ch in request.uri().to_string().chars() {
        match ch {
            '&' => location.push_str("&amp;"),
            '<' => location.push_str("&lt;"),
            '>' => location.push_str("&gt;"),
            '"' => location.push_str("&quot;"),
            '\'' => location.push_str("&#39;"),
            ch => location.push(ch),
        }
    }
    html(StatusCode::NOT_FOUND, &location)
}

fn sanitized_host(headers: &http::HeaderMap) -> String {
    let Some(value) = headers.get(HOST) else {
        return "<missing>".into();
    };
    String::from_utf8_lossy(value.as_bytes())
        .chars()
        .filter(|ch| !ch.is_control())
        .take(128)
        .collect()
}
