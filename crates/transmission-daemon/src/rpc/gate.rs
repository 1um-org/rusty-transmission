//! RPC request gates and common response metadata.

#![allow(clippy::disallowed_types)]

use std::io;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use http::header::{
    AUTHORIZATION, CONTENT_SECURITY_POLICY, DATE, LOCATION, SERVER, WWW_AUTHENTICATE,
    X_FRAME_OPTIONS,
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

pub(super) enum GateDecision {
    Pass(GatePass),
    Respond(GateResponse),
}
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
        s: &RpcSettings,
        clock: ClockMode,
        rng: RngMode,
    ) -> Result<Self, EngineError> {
        let prefix = s.url.clone();
        if !prefix.starts_with('/') || prefix.starts_with("//") || !prefix.ends_with('/') {
            let err = io::Error::new(io::ErrorKind::InvalidInput, "invalid RPC URL prefix");
            return Err(err.into());
        }
        let redirect = format!("{prefix}web/").parse().map_err(io::Error::other)?;
        let (credentials, addresses, hosts) = policy(s);
        let abf = s.anti_brute_force_enabled;
        let state = State {
            credentials,
            attempts: Attempts::default(),
            attempt_threshold: abf.then_some(s.anti_brute_force_threshold),
            addresses,
            hosts,
            prefix,
            redirect,
            tokens: Tokens::new(rng, clock.now_unix())?,
            telemetry: RpcTelemetrySnapshot::default(),
        };
        let state = Arc::new(Mutex::new(state));
        Ok(Self { state, clock })
    }
    /// Runs every gate; `Respond` carries the already counted and decorated response.
    pub(super) fn admit<B>(&self, peer: RequestPeer, request: &Request<B>) -> GateDecision {
        let now = self.clock.now_unix();
        let probe = is_healthcheck_probe(request.headers());
        let mut res = match self.state.lock() {
            Ok(mut state) => match state.check(peer, request, now) {
                GateDecision::Pass(pass) => {
                    if probe && pass == GatePass::Rpc {
                        state.telemetry.rpc_healthcheck_probes =
                            state.telemetry.rpc_healthcheck_probes.saturating_add(1);
                    }
                    return GateDecision::Pass(pass);
                }
                GateDecision::Respond(res) => {
                    if !probe {
                        bump(
                            &mut state.telemetry.http_status,
                            status_bucket(res.status()),
                        );
                    }
                    res
                }
            },
            Err(_) => html(StatusCode::SERVICE_UNAVAILABLE, ""),
        };
        self.decorate(&mut res);
        GateDecision::Respond(res)
    }
    pub(super) fn decorate<B>(&self, response: &mut Response<B>) {
        let h = response.headers_mut();
        let st = HeaderValue::from_static;
        h.insert(SERVER, st("Transmission"));
        h.insert(X_FRAME_OPTIONS, st("SAMEORIGIN"));
        h.insert(CONTENT_SECURITY_POLICY, st("frame-ancestors 'self'"));
        h.insert(DATE, http_date(self.clock.now_unix()));
    }
    pub(super) fn set_anti_brute_force(&self, enabled: bool, threshold: u64) {
        if let Ok(mut s) = self.state.lock() {
            s.attempt_threshold = enabled.then_some(threshold.max(1));
            if !enabled {
                s.attempts = Attempts::default();
            }
        }
    }
    pub(super) fn apply(&self, settings: &RpcSettings) {
        if let Ok(mut s) = self.state.lock() {
            (s.credentials, s.addresses, s.hosts) = policy(settings);
        }
    }
    pub(super) fn session_id(&self) -> Result<HeaderValue, EngineError> {
        let now = self.clock.now_unix();
        let err = |_| io::Error::other("RPC gate unavailable");
        self.state.lock().map_err(err)?.tokens.current(now).cloned()
    }
}

fn policy(s: &RpcSettings) -> (Option<Credentials>, Option<Whitelist>, Option<Whitelist>) {
    let wl = |on: bool, list: &str| on.then(|| Whitelist::parse(list));
    let creds = s.authentication_required.then(|| Credentials {
        username: s.username.clone(),
        salted_password: s.password.clone(),
    });
    let ip = wl(s.whitelist_enabled, &s.whitelist);
    (creds, ip, wl(s.host_whitelist_enabled, &s.host_whitelist))
}

fn is_telemetry(loc: &str) -> bool {
    matches!(loc, "telemetry" | "telemetry/")
}

fn is_healthcheck_probe(headers: &http::HeaderMap) -> bool {
    let mut values = headers.get_all(crate::healthcheck::PROBE_HEADER).iter();
    values.next().and_then(|v| v.to_str().ok()) == Some(crate::healthcheck::PROBE_HEADER_VALUE)
        && values.next().is_none()
}

impl State {
    /// Runs the gates; every response for the telemetry route is marked `no-store`.
    fn check<B>(&mut self, peer: RequestPeer, req: &Request<B>, now: i64) -> GateDecision {
        let path = req.uri().path();
        let telemetry = path.strip_prefix(&self.prefix).is_some_and(is_telemetry);
        let mut decision = self.check_inner(peer, req, now);
        if telemetry && let GateDecision::Respond(res) = &mut decision {
            no_store(res);
        }
        decision
    }
    fn check_inner<B>(&mut self, peer: RequestPeer, req: &Request<B>, now: i64) -> GateDecision {
        use GateDecision::{Pass, Respond};
        let addr = match peer {
            RequestPeer::Tcp(ip) => Some(ip.to_canonical()),
            RequestPeer::Unix => None,
        };
        if let Some(ip) = addr {
            let thr = self.attempt_threshold;
            if thr.is_some_and(|t| self.attempts.blocked(ip, t, now)) {
                self.telemetry.abf_blocks = self.telemetry.abf_blocks.saturating_add(1);
                return Respond(html(StatusCode::FORBIDDEN, ""));
            }
            if !self.addresses.as_ref().is_none_or(|a| a.allows_ip(ip)) {
                return Respond(html(StatusCode::FORBIDDEN, ""));
            }
        }
        let (method, hdrs) = (req.method(), req.headers());
        match *method {
            Method::OPTIONS => return Respond(preflight()),
            Method::GET | Method::POST => {}
            _ => return Respond(html(StatusCode::NOT_IMPLEMENTED, "")),
        }
        if let Some(creds) = &self.credentials
            && !creds.allows(hdrs)
        {
            if self.attempt_threshold.is_some()
                && hdrs.contains_key(AUTHORIZATION)
                && let Some(ip) = addr
            {
                self.attempts.failed(ip, now);
            }
            let mut res = reply(StatusCode::UNAUTHORIZED, Bytes::new());
            let realm = HeaderValue::from_static("Basic realm=\"Transmission\"");
            res.headers_mut().insert(WWW_AUTHENTICATE, realm);
            return Respond(res);
        }
        addr.into_iter().for_each(|ip| self.attempts.succeeded(ip));
        let path = req.uri().path();
        let loc = path.strip_prefix(&self.prefix).unwrap_or_default();
        if loc.is_empty() || loc == "web" {
            let mut res = html(StatusCode::MOVED_PERMANENTLY, "");
            res.headers_mut().insert(LOCATION, self.redirect.clone());
            return Respond(res);
        }
        if loc.starts_with("web/") {
            return Respond(not_found(req));
        }
        // Basic Auth bypasses the Host check for RPC (upstream parity), but never for telemetry.
        let strict = self.credentials.is_none() || is_telemetry(loc);
        let host_ok = self.hosts.as_ref().is_none_or(|a| a.allows_host(hdrs));
        if addr.is_some() && strict && !host_ok {
            let host = sanitized_host(hdrs);
            log::warn!(
                "RPC rejected Host '{host}' (421); add it to rpc-host-whitelist or enable \
                 rpc-authentication-required"
            );
            let msg = "<p>The RPC hostname is not allowed.</p>";
            return Respond(html(StatusCode::MISDIRECTED_REQUEST, msg));
        }
        let Ok(token) = self.tokens.current(now) else {
            return Respond(html(StatusCode::SERVICE_UNAVAILABLE, ""));
        };
        if !csrf::matches(hdrs, token) {
            let msg = "<p>Resend the request with the session ID from this response.</p>";
            let mut res = html(StatusCode::CONFLICT, msg);
            let h = res.headers_mut();
            h.insert(SESSION_ID, token.clone());
            h.insert(RPC_VERSION, HeaderValue::from_static(RPC_VERSION_SEMVER));
            return Respond(res);
        }
        let (want, pass) = match loc {
            l if l.starts_with("rpc") => (Method::POST, GatePass::Rpc),
            l if is_telemetry(l) => (Method::GET, GatePass::Telemetry),
            _ => return Respond(not_found(req)),
        };
        if *method == want {
            Pass(pass)
        } else {
            Respond(html(StatusCode::METHOD_NOT_ALLOWED, ""))
        }
    }
}
