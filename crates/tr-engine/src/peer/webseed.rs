#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::fmt;
use std::future::Future;
use std::io;
use std::time::{Duration, Instant};

use bytes::{Bytes, BytesMut};
use http::header::CONTENT_RANGE;
use http::{HeaderMap, StatusCode};
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::TorrentFile;
use tr_codec::url::percent_encode;

use crate::error::EngineError;
use crate::net::dns::DnsSource;
use crate::net::http_caps::ResponseKind;
use crate::net::http_client::HttpClient;
use crate::net::http_fetch::{ByteRange, CookieEntry, FetchOptions, fetch_inner};
use crate::net::http_pool::KeepAlive;
use crate::net::ssrf::AllowedUrl;
use crate::net::telemetry::NetCounters;
use crate::net::tls::LazyTls;
use crate::seams::{EnvMode, PrivacyProfile};

#[path = "webseed_accounted.rs"]
mod accounted;
#[path = "webseed_range.rs"]
mod range;

use super::{BlockRequest, WebseedRequest, WebseedSource};

pub const MAX_CONNECTIONS: usize = 2;
pub const TIMEOUT: Duration = Duration::from_secs(120);
pub const IDLE_INTERVAL: Duration = Duration::from_secs(2);
const BACKOFF_SECS: [u64; 4] = [5, 30, 120, 300];

/// Closed set of webseed error reasons; the discriminant is the telemetry array index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum WebseedErrorReason {
    HttpStatus = 0,
    Timeout = 1,
    RangeMismatch = 2,
    Hash = 3,
    Other = 4,
}

impl WebseedErrorReason {
    pub const COUNT: usize = 5;

    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WebseedFetchError {
    HttpStatus(StatusCode),
    RangeMismatch,
}

impl fmt::Display for WebseedFetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HttpStatus(status) => write!(f, "webseed returned HTTP {status}"),
            Self::RangeMismatch => f.write_str("webseed returned an unexpected range"),
        }
    }
}

impl std::error::Error for WebseedFetchError {}

/// Classifies a webseed fetch error and reports whether it merits immediate long quarantine.
pub(crate) fn classify_error(error: &EngineError) -> (WebseedErrorReason, bool) {
    if let EngineError::Io(io_err) = error {
        if let Some(ws_err) = io_err
            .get_ref()
            .and_then(|e| e.downcast_ref::<WebseedFetchError>())
        {
            return match ws_err {
                WebseedFetchError::HttpStatus(status) => {
                    let fatal = status.is_client_error()
                        && !matches!(
                            *status,
                            StatusCode::REQUEST_TIMEOUT | StatusCode::TOO_MANY_REQUESTS
                        );
                    (WebseedErrorReason::HttpStatus, fatal)
                }
                WebseedFetchError::RangeMismatch => (WebseedErrorReason::RangeMismatch, true),
            };
        }
        if io_err.kind() == io::ErrorKind::TimedOut {
            return (WebseedErrorReason::Timeout, false);
        }
        if io_err.kind() == io::ErrorKind::InvalidData
            && io_err.to_string().contains("ignored the range request")
        {
            return (WebseedErrorReason::RangeMismatch, true);
        }
    }
    (WebseedErrorReason::Other, false)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebseedFileSpan {
    pub begin: u64,
    pub end: u64,
    pub path: String,
    pub is_pad: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebseedKind {
    Bep17GetRight,
    Bep19GetRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebseedTicket(u64);

impl WebseedTicket {
    pub async fn fetch(
        self,
        source: &mut impl WebseedSource,
        request: WebseedRequest<'_>,
    ) -> (Self, Result<Bytes, EngineError>) {
        (self, within_timeout(source.fetch_range(request)).await)
    }
}

/// Reactor-owned admission and retry state for one webseed.
pub struct Webseed {
    pub kind: WebseedKind,
    base: AllowedUrl,
    active: BTreeSet<u64>,
    next_ticket: u64,
    failures: usize,
    /// The failure count includes a bad piece, so only a good piece may reset it.
    bad_piece: bool,
    paused_until: Option<Instant>,
    next_idle: Option<Instant>,
}

impl Webseed {
    pub fn new(kind: WebseedKind, url: &str) -> Result<Self, EngineError> {
        Ok(Self {
            kind,
            base: AllowedUrl::parse(url.trim_ascii())?,
            active: BTreeSet::new(),
            next_ticket: 0,
            failures: 0,
            bad_piece: false,
            paused_until: None,
            next_idle: None,
        })
    }

    pub fn from_url(url: String) -> Result<Self, EngineError> {
        Self::new(WebseedKind::Bep19GetRight, &url)
    }

    pub fn available(&self, now: Instant) -> usize {
        if self.paused_until.is_some_and(|end| now < end) {
            return 0;
        }
        let max = if self.failures == 0 {
            MAX_CONNECTIONS
        } else {
            1
        };
        max.saturating_sub(self.active.len())
    }

    /// Admission precedes dispatch. Reap every ticket through finish or cancel.
    pub fn try_start(&mut self, now: Instant) -> Option<WebseedTicket> {
        if self.available(now) == 0 {
            return None;
        }
        while !self.active.insert(self.next_ticket) {
            self.next_ticket = self.next_ticket.wrapping_add(1);
        }
        let ticket = WebseedTicket(self.next_ticket);
        self.next_ticket = self.next_ticket.wrapping_add(1);
        Some(ticket)
    }

    pub fn finish(&mut self, ticket: WebseedTicket, success: bool, now: Instant) -> bool {
        self.finish_outcome(ticket, success, false, now)
    }

    pub(crate) fn finish_with_error(
        &mut self,
        ticket: WebseedTicket,
        error: Option<&EngineError>,
        now: Instant,
    ) -> (bool, Option<WebseedErrorReason>) {
        match error {
            None => (self.finish_outcome(ticket, true, false, now), None),
            Some(err) => {
                let (reason, fatal) = classify_error(err);
                let ok = self.finish_outcome(ticket, false, fatal, now);
                (ok, ok.then_some(reason))
            }
        }
    }

    fn finish_outcome(
        &mut self,
        ticket: WebseedTicket,
        success: bool,
        fatal: bool,
        now: Instant,
    ) -> bool {
        if !self.cancel(ticket) {
            return false;
        }
        if !success {
            if fatal {
                self.failed_severe(now);
            } else {
                self.failed(now);
            }
        } else if !self.bad_piece && self.paused_until.is_none_or(|end| now >= end) {
            self.failures = 0;
        }
        true
    }

    fn failed(&mut self, now: Instant) {
        self.failures = self.failures.saturating_add(1);
        self.apply_backoff(now);
    }

    fn failed_severe(&mut self, now: Instant) {
        self.failures = self.failures.saturating_add(1).max(3);
        self.apply_backoff(now);
    }

    fn apply_backoff(&mut self, now: Instant) {
        let secs = BACKOFF_SECS
            .get(self.failures.saturating_sub(1))
            .copied()
            .unwrap_or(300);
        let until = now.checked_add(Duration::from_secs(secs));
        self.paused_until = self.paused_until.max(until);
    }

    /// Applies the hash result of a piece this seed supplied alone.
    pub(crate) fn piece_checked(&mut self, passed: bool, now: Instant) {
        if !passed {
            self.bad_piece = true;
            self.failed_severe(now);
        } else if self.bad_piece {
            self.bad_piece = false;
            self.failures = 0;
        }
    }

    pub fn cancel(&mut self, ticket: WebseedTicket) -> bool {
        self.active.remove(&ticket.0)
    }

    pub fn idle_due(&mut self, now: Instant) -> bool {
        if self.next_idle.is_some_and(|next| now < next) {
            return false;
        }
        self.next_idle = now.checked_add(IDLE_INTERVAL);
        true
    }

    pub fn url_for_file(&self, file: &str, multi_file: bool) -> Result<String, EngineError> {
        let base = self.base.as_url();
        let mut url = format!("{}://{}{}", base.scheme, base.authority, base.path);
        if multi_file || base.path.ends_with('/') {
            if !url.ends_with('/') {
                url.push('/');
            }
            for (index, part) in file.split('/').enumerate() {
                if matches!(part, "" | "." | "..") || part.contains(['\\', '\0']) {
                    return Err(invalid("invalid webseed file subpath"));
                }
                if index != 0 {
                    url.push('/');
                }
                url.push_str(&percent_encode(part.as_bytes(), true));
            }
        }
        if !base.query.is_empty() {
            url.push('?');
            url.push_str(&base.query);
        }
        Ok(url)
    }
}

/// A fetch borrows the reactor's DNS/process pool rather than creating another executor.
pub struct HttpWebseedFetch<'a, 'b> {
    pub seed: &'a Webseed,
    pub client: &'a HttpClient<'b>,
    pub dns: DnsSource<'a>,
    pub profile: PrivacyProfile,
    pub cookies: &'a [CookieEntry],
    pub now_unix: i64,
}

impl WebseedSource for HttpWebseedFetch<'_, '_> {
    async fn fetch_range(&mut self, request: WebseedRequest<'_>) -> Result<Bytes, EngineError> {
        if request.length == 0 || request.length > request.block.length {
            return Err(invalid("webseed range must fit its block"));
        }
        let mut transferred = 0;
        let (file, range) = (
            (request.file_path, false),
            (request.file_offset, request.length),
        );
        within_timeout(self.get_range_with(None, file, range, None, &mut transferred)).await
    }
}

impl HttpWebseedFetch<'_, '_> {
    /// Like `WebseedSource::fetch_range`, reusing idle HTTP/1.1 connections from `idle`.
    pub async fn fetch_range_keepalive(
        &mut self,
        idle: &mut KeepAlive,
        request: WebseedRequest<'_>,
    ) -> Result<Bytes, EngineError> {
        if request.length == 0 || request.length > request.block.length {
            return Err(invalid("webseed range must fit its block"));
        }
        let mut transferred = 0;
        let (file, range) = (
            (request.file_path, false),
            (request.file_offset, request.length),
        );
        within_timeout(self.get_range_with(Some(idle), file, range, None, &mut transferred)).await
    }

    async fn get_range_with(
        &mut self,
        idle: Option<&mut KeepAlive>,
        file: (&str, bool),
        range: (u64, u32),
        lazy_tls: Option<(&EnvMode, &mut LazyTls)>,
        transferred: &mut u64,
    ) -> Result<Bytes, EngineError> {
        let ((path, multi_file), (start, length)) = (file, range);
        let end = u64::from(length)
            .checked_sub(1)
            .and_then(|n| start.checked_add(n))
            .filter(|_| usize::try_from(length).is_ok_and(|n| n <= ResponseKind::Webseed.cap()))
            .ok_or_else(|| invalid("invalid webseed byte range"))?;
        let url = self.seed.url_for_file(path, multi_file)?;
        let range = ByteRange {
            start,
            end_inclusive: end,
        };
        let before = *transferred;
        *transferred = before.saturating_add(u64::from(length));
        let options = FetchOptions {
            url: &url,
            headers: HeaderMap::new(),
            range: Some(range),
            cookies: self.cookies,
            profile: self.profile,
            now_unix: self.now_unix,
        };
        let kind = ResponseKind::Webseed;
        let (dns, mut net) = (&mut self.dns, NetCounters::default());
        let response =
            fetch_inner(self.client, dns, idle, options, kind, lazy_tls, &mut net).await?;
        *transferred = before.saturating_add(response.body().len() as u64);
        let content_range = response.headers().get(CONTENT_RANGE);
        let content_range = content_range.and_then(|value| value.to_str().ok());
        if response.status() != StatusCode::PARTIAL_CONTENT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                WebseedFetchError::HttpStatus(response.status()),
            )
            .into());
        }
        if response.body().len() != length as usize || !range::matches_range(content_range, range) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                WebseedFetchError::RangeMismatch,
            )
            .into());
        }
        Ok(Bytes::from(response.into_body().into_vec()))
    }
}

async fn within_timeout<T>(
    future: impl Future<Output = Result<T, EngineError>>,
) -> Result<T, EngineError> {
    tokio::time::timeout(TIMEOUT, future)
        .await
        .map_err(|error| io::Error::new(io::ErrorKind::TimedOut, error))?
}

fn invalid(message: &str) -> EngineError {
    io::Error::new(io::ErrorKind::InvalidData, message).into()
}
