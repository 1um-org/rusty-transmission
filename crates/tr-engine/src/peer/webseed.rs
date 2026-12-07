#![forbid(unsafe_code)]

use std::collections::BTreeSet;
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
use crate::net::http_caps::ResponseKind;
use crate::net::http_client::HttpClient;
use crate::net::http_fetch::{
    ByteRange, CookieEntry, FetchOptions, fetch_kind, fetch_kind_keepalive,
    fetch_kind_keepalive_lazy, fetch_kind_lazy,
};
use crate::net::http_pool::KeepAlive;
use crate::net::ssrf::AllowedUrl;
use crate::net::tls::SharedTlsConfig;
use crate::seams::{EnvMode, PrivacyProfile};
use crate::spawner::DnsProcPool;

#[path = "webseed_accounted.rs"]
mod accounted;
#[path = "webseed_range.rs"]
mod range;

use super::{BlockRequest, WebseedRequest, WebseedSource};

pub const MAX_CONNECTIONS: usize = 4;
pub const TIMEOUT: Duration = Duration::from_secs(120);
pub const IDLE_INTERVAL: Duration = Duration::from_secs(2);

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
        if !self.cancel(ticket) {
            return false;
        }
        if success {
            self.failures = 0;
            self.paused_until = None;
        } else {
            self.failures = self.failures.saturating_add(1);
            let secs = [5, 15, 45, 120].get(self.failures.saturating_sub(1));
            let secs = secs.copied().unwrap_or(120);
            self.paused_until = now.checked_add(Duration::from_secs(secs));
        }
        true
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
    pub dns: &'a mut DnsProcPool,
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
        lazy_tls: Option<(&EnvMode, &mut Option<SharedTlsConfig>)>,
        transferred: &mut u64,
    ) -> Result<Bytes, EngineError> {
        let ((path, multi_file), (start, length)) = (file, range);
        let end = u64::from(length)
            .checked_sub(1)
            .and_then(|n| start.checked_add(n))
            .filter(|_| length <= BlockInfo::BLOCK_SIZE)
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
        let response = match (idle, lazy_tls) {
            (Some(idle), Some((env, tls))) => {
                fetch_kind_keepalive_lazy(self.client, self.dns, idle, options, kind, env, tls)
                    .await?
            }
            (Some(idle), None) => {
                fetch_kind_keepalive(self.client, self.dns, idle, options, kind).await?
            }
            (None, Some((env, tls))) => {
                fetch_kind_lazy(self.client, self.dns, options, kind, env, tls).await?
            }
            (None, None) => fetch_kind(self.client, self.dns, options, kind).await?,
        };
        *transferred = before.saturating_add(response.body().len() as u64);
        let content_range = response.headers().get(CONTENT_RANGE);
        let content_range = content_range.and_then(|value| value.to_str().ok());
        if response.status() != StatusCode::PARTIAL_CONTENT
            || response.body().len() != length as usize
            || !range::matches_range(content_range, range)
        {
            return Err(invalid("webseed returned an unexpected range"));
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
