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
use crate::net::http_fetch::{ByteRange, CookieEntry, FetchOptions, fetch_kind};
use crate::net::ssrf::AllowedUrl;
use crate::seams::PrivacyProfile;
use crate::spawner::DnsProcPool;

use super::{BlockRequest, WebseedRequest, WebseedSource};

pub const MAX_CONNECTIONS: usize = 4;
pub const TIMEOUT: Duration = Duration::from_secs(120);
pub const IDLE_INTERVAL: Duration = Duration::from_secs(2);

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

    pub fn from_urls(kind: WebseedKind, urls: &[String]) -> Result<Vec<Self>, EngineError> {
        urls.iter().map(|url| Self::new(kind, url)).collect()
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
        within_timeout(self.get_range(
            request.file_path,
            request.file_offset,
            request.length,
            false,
        ))
        .await
    }
}

impl HttpWebseedFetch<'_, '_> {
    /// Fetch and assemble a piece-local block using the torrent's ordered file spans.
    pub async fn fetch_block(
        &mut self,
        geometry: BlockInfo,
        layout: &FilePieceMap,
        files: &[TorrentFile],
        block: BlockRequest,
    ) -> Result<Bytes, EngineError> {
        let end_in_piece = u64::from(block.offset) + u64::from(block.length);
        let valid = (1..=BlockInfo::BLOCK_SIZE).contains(&block.length)
            && end_in_piece <= u64::from(geometry.piece_size_at(block.piece))
            && files.len() == layout.file_count()
            && geometry.total_size() == layout.total_size();
        if !valid {
            return Err(invalid("invalid webseed block or file layout"));
        }
        let mut offset = geometry.piece_loc(block.piece, block.offset, 0).byte;
        let end = offset + u64::from(block.length);
        within_timeout(async {
            let start = offset;
            let mut assembled = BytesMut::new();
            while offset < end {
                let (index, file_offset) = layout
                    .file_offset(offset)
                    .ok_or_else(|| invalid("webseed block has no file"))?;
                let file = files
                    .get(index)
                    .ok_or_else(|| invalid("webseed file index is out of range"))?;
                let span = layout
                    .byte_span_for_file(index)
                    .filter(|span| span.end - span.begin == file.length)
                    .ok_or_else(|| invalid("inconsistent webseed file span"))?;
                let length = (end.min(span.end) - offset) as u32;
                let bytes = self
                    .get_range(&file.path, file_offset, length, files.len() > 1)
                    .await?;
                if offset == start && offset + u64::from(length) == end {
                    return Ok(bytes);
                }
                assembled.extend_from_slice(&bytes);
                offset += u64::from(length);
            }
            Ok(assembled.freeze())
        })
        .await
    }

    async fn get_range(
        &mut self,
        path: &str,
        start: u64,
        length: u32,
        multi_file: bool,
    ) -> Result<Bytes, EngineError> {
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
        let response = fetch_kind(
            self.client,
            self.dns,
            FetchOptions {
                url: &url,
                headers: HeaderMap::new(),
                range: Some(range),
                cookies: self.cookies,
                profile: self.profile,
                now_unix: self.now_unix,
            },
            ResponseKind::Webseed,
        )
        .await?;
        let content_range = response.headers().get(CONTENT_RANGE);
        let content_range = content_range.and_then(|value| value.to_str().ok());
        if response.status() != StatusCode::PARTIAL_CONTENT
            || response.body().len() != length as usize
            || !matches_range(content_range, range)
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

fn matches_range(value: Option<&str>, range: ByteRange) -> bool {
    let parsed = value
        .and_then(|value| value.strip_prefix("bytes ")?.split_once('/'))
        .and_then(|(span, total)| span.split_once('-').map(|(start, end)| (start, end, total)));
    let Some((start, end, total)) = parsed else {
        return false;
    };
    start.parse::<u64>() == Ok(range.start)
        && end.parse::<u64>() == Ok(range.end_inclusive)
        && (total == "*"
            || total
                .parse::<u64>()
                .is_ok_and(|len| len > range.end_inclusive))
}

fn invalid(message: &str) -> EngineError {
    io::Error::new(io::ErrorKind::InvalidData, message).into()
}
