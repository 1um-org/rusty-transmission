//! RPC request gates and common response metadata.

#![allow(clippy::disallowed_types)]

use std::io;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use http::header::{
    CONTENT_SECURITY_POLICY, DATE, LOCATION, SERVER, WWW_AUTHENTICATE, X_FRAME_OPTIONS,
};
use http::{HeaderValue, Method, Request, Response, StatusCode};
use tr_codec::rpc_types::RPC_VERSION_SEMVER;
use tr_engine::{ClockMode, EngineError, RngMode, RpcTelemetrySnapshot};

use super::RpcSettings;
use super::acl::Whitelist;
use super::auth::{Attempts, Credentials};
use super::csrf::{self, RPC_VERSION, SESSION_ID, Tokens};

mod date;
mod reply;
#[cfg(test)]
mod tests;

use date::http_date;
pub(super) use reply::telemetry_response;
use reply::{
    GateResponse, bump, html, no_store, not_found, preflight, reply, sanitized_host, status_bucket,
};

/// Decision produced by `Gate::admit`.
pub(super) enum GateDecision {
    Pass(GatePass),
    Respond(GateResponse),
}

/// Which handler an admitted request belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GatePass {
    Rpc,
    Telemetry,
}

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
    telemetry: RpcTelemetrySnapshot,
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
            telemetry: RpcTelemetrySnapshot::default(),
        };
        Ok(Self {
            state: Arc::new(Mutex::new(state)),
            clock,
        })
    }

    /// Runs every gate; `Respond` carries the already counted and decorated response.
    pub(super) fn admit<B>(&self, peer: RequestPeer, request: &Request<B>) -> GateDecision {
        let now = self.clock.now_unix();
        let mut response = match self.state.lock() {
            Ok(mut state) => match state.check(peer, request, now) {
                GateDecision::Pass(pass) => return GateDecision::Pass(pass),
                GateDecision::Respond(response) => {
                    bump(
                        &mut state.telemetry.http_status,
                        status_bucket(response.status()),
                    );
                    response
                }
            },
            Err(_) => html(StatusCode::SERVICE_UNAVAILABLE, ""),
        };
        self.decorate(&mut response);
        GateDecision::Respond(response)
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

fn is_telemetry(location: &str) -> bool {
    matches!(location, "telemetry" | "telemetry/")
}

impl State {
    /// Runs the gates; every response for the telemetry route is marked `no-store`.
    fn check<B>(&mut self, peer: RequestPeer, request: &Request<B>, now: i64) -> GateDecision {
        let path = request.uri().path();
        let telemetry = path.strip_prefix(&self.prefix).is_some_and(is_telemetry);
        let mut decision = self.check_inner(peer, request, now);
        if telemetry && let GateDecision::Respond(response) = &mut decision {
            no_store(response);
        }
        decision
    }

    fn check_inner<B>(
        &mut self,
        peer: RequestPeer,
        request: &Request<B>,
        now: i64,
    ) -> GateDecision {
        let address = match peer {
            RequestPeer::Tcp(address) => Some(address.to_canonical()),
            RequestPeer::Unix => None,
        };
        if let Some(address) = address {
            if let Some(threshold) = self.attempt_threshold
                && self.attempts.blocked(address, threshold, now)
            {
                self.telemetry.abf_blocks = self.telemetry.abf_blocks.saturating_add(1);
                return GateDecision::Respond(html(StatusCode::FORBIDDEN, ""));
            }
            let ip_ok = self.addresses.as_ref().is_none_or(|a| a.allows_ip(address));
            if !ip_ok {
                return GateDecision::Respond(html(StatusCode::FORBIDDEN, ""));
            }
        }
        let method = request.method();
        if !matches!(*method, Method::GET | Method::POST | Method::OPTIONS) {
            return GateDecision::Respond(html(StatusCode::NOT_IMPLEMENTED, ""));
        }

        if method == Method::OPTIONS {
            return GateDecision::Respond(preflight());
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
            return GateDecision::Respond(response);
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
            return GateDecision::Respond(response);
        }
        if location.starts_with("web/") {
            return GateDecision::Respond(not_found(request));
        }
        let host_ok = self.hosts.as_ref().is_none_or(|a| a.allows_host(headers));
        // Basic Auth bypasses the Host check for RPC (upstream parity), but never for telemetry.
        let host_strict = self.credentials.is_none() || is_telemetry(location);
        if address.is_some() && host_strict && !host_ok {
            let host = sanitized_host(headers);
            log::warn!(
                "RPC rejected Host '{host}' (421); add it to rpc-host-whitelist or enable \
                 rpc-authentication-required"
            );
            let msg = "<p>The RPC hostname is not allowed.</p>";
            return GateDecision::Respond(html(StatusCode::MISDIRECTED_REQUEST, msg));
        }

        let Ok(token) = self.tokens.current(now) else {
            return GateDecision::Respond(html(StatusCode::SERVICE_UNAVAILABLE, ""));
        };
        if !csrf::matches(headers, token) {
            let msg = "<p>Resend the request with the session ID from this response.</p>";
            let mut response = html(StatusCode::CONFLICT, msg);
            response.headers_mut().insert(SESSION_ID, token.clone());
            let ver = HeaderValue::from_static(RPC_VERSION_SEMVER);
            response.headers_mut().insert(RPC_VERSION, ver);
            return GateDecision::Respond(response);
        }
        let (want, pass) = if location.starts_with("rpc") {
            (Method::POST, GatePass::Rpc)
        } else if is_telemetry(location) {
            (Method::GET, GatePass::Telemetry)
        } else {
            return GateDecision::Respond(not_found(request));
        };
        if *method == want {
            GateDecision::Pass(pass)
        } else {
            GateDecision::Respond(html(StatusCode::METHOD_NOT_ALLOWED, ""))
        }
    }
}
