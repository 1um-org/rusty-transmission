//! Pure response builders for the RPC gate.

use super::Gate;
use bytes::Bytes;
use http::header::{
    ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN,
    CONTENT_TYPE, HOST,
};
use http::{HeaderValue, Request, Response, StatusCode};
use http_body_util::Full;
use tr_engine::RpcTelemetrySnapshot;

pub(super) type GateResponse = Response<Full<Bytes>>;

/// Maps a status to its telemetry bucket (200, 204, 301, 401, 403, 404, 405, 409, 421, other).
pub(super) const fn status_bucket(status: StatusCode) -> usize {
    match status.as_u16() {
        200 => 0,
        204 => 1,
        301 => 2,
        401 => 3,
        403 => 4,
        404 => 5,
        405 => 6,
        409 => 7,
        421 => 8,
        _ => 9,
    }
}

/// Builds the `GET telemetry` success (or 503) response.
pub(in crate::rpc) fn telemetry_response(json: Option<String>) -> GateResponse {
    let Some(json) = json else {
        let mut response = html(StatusCode::SERVICE_UNAVAILABLE, "");
        no_store(&mut response);
        return response;
    };
    let mut response = reply(StatusCode::OK, Bytes::from(json));
    let ct = HeaderValue::from_static("application/json");
    response.headers_mut().insert(CONTENT_TYPE, ct);
    no_store(&mut response);
    response
}

/// Marks a telemetry response as uncacheable.
pub(super) fn no_store(response: &mut GateResponse) {
    let value = HeaderValue::from_static("no-store");
    response
        .headers_mut()
        .insert(http::header::CACHE_CONTROL, value);
}

pub(super) fn preflight() -> GateResponse {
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

pub(super) fn reply(status: StatusCode, body: Bytes) -> GateResponse {
    let mut response = Response::new(Full::new(body));
    *response.status_mut() = status;
    response
}

pub(super) fn html(status: StatusCode, detail: &str) -> GateResponse {
    let reason = status.canonical_reason().unwrap_or_default();
    let body = format!("<h1>{}: {reason}</h1>{detail}", status.as_u16());
    let mut response = reply(status, Bytes::from(body));
    let ct = HeaderValue::from_static("text/html; charset=UTF-8");
    response.headers_mut().insert(CONTENT_TYPE, ct);
    response
}

pub(super) fn not_found<B>(request: &Request<B>) -> GateResponse {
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

pub(super) fn sanitized_host(headers: &http::HeaderMap) -> String {
    let Some(value) = headers.get(HOST) else {
        return "<missing>".into();
    };
    String::from_utf8_lossy(value.as_bytes())
        .chars()
        .filter(|ch| !ch.is_control())
        .take(128)
        .collect()
}

impl Gate {
    #[cfg(test)]
    pub(in crate::rpc) fn check<B>(
        &self,
        peer: super::RequestPeer,
        request: &Request<B>,
    ) -> Option<GateResponse> {
        match self.admit(peer, request) {
            super::GateDecision::Pass(_) => None,
            super::GateDecision::Respond(response) => Some(response),
        }
    }

    pub(in crate::rpc) fn telemetry_snapshot(&self) -> RpcTelemetrySnapshot {
        self.state.lock().map(|s| s.telemetry).unwrap_or_default()
    }

    pub(in crate::rpc) fn record_http_status(&self, status: StatusCode) {
        if let Ok(mut state) = self.state.lock() {
            bump(&mut state.telemetry.http_status, status_bucket(status));
        }
    }

    pub(in crate::rpc) fn record_rpc_request(&self, elapsed_ms: u64) {
        if let Ok(mut state) = self.state.lock() {
            let t = &mut state.telemetry;
            t.requests_total = t.requests_total.saturating_add(1);
            bump(&mut t.latency_ms_buckets, tr_engine::bucket_ms(elapsed_ms));
        }
    }

    pub(in crate::rpc) fn record_batch(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.telemetry.batches_total = state.telemetry.batches_total.saturating_add(1);
        }
    }

    pub(in crate::rpc) fn record_method(&self, index: usize) {
        if let Ok(mut state) = self.state.lock() {
            bump(&mut state.telemetry.by_method, index);
        }
    }

    pub(in crate::rpc) fn record_watchdir(&self, added: u64, errors: u64) {
        if let Ok(mut state) = self.state.lock() {
            let t = &mut state.telemetry;
            t.watchdir_added = t.watchdir_added.saturating_add(added);
            t.watchdir_errors = t.watchdir_errors.saturating_add(errors);
        }
    }

    /// Counts the final status, then applies common headers.
    pub(in crate::rpc) fn finish(&self, mut response: GateResponse) -> GateResponse {
        self.record_http_status(response.status());
        self.decorate(&mut response);
        response
    }
}

pub(super) fn bump(counters: &mut [u64], index: usize) {
    if let Some(slot) = counters.get_mut(index) {
        *slot = slot.saturating_add(1);
    }
}
