#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use http::{HeaderMap, StatusCode};
use tr_codec::bencode::{self, BencValue, MAX_DEPTH_TRACKER, MAX_NODES_NETWORK};
use tr_codec::url::{Url, percent_encode};
use tr_codec::wire::tracker_dht::UdpEvent;
use tr_codec::{BoundedBody, CodecError, CompactAddr, InfoHash};

use crate::error::EngineError;
use crate::net::http_caps::ResponseKind;
use crate::net::http_client::HttpClient;
use crate::net::http_fetch::{CookieEntry, FetchOptions, fetch_kind};
use crate::seams::PrivacyProfile;
use crate::spawner::DnsProcPool;

#[derive(Debug, Clone)]
pub struct AnnounceRequest<'a> {
    pub info_hash: InfoHash,
    pub peer_id: [u8; 20],
    pub port: u16,
    pub uploaded: u64,
    pub downloaded: u64,
    pub left: u64,
    pub corrupt: u64,
    pub key: u32,
    pub num_want: i32,
    pub event: UdpEvent,
    pub partial_seed: bool,
    pub require_crypto: bool,
    pub ipv4: Option<Ipv4Addr>,
    pub ipv6: Option<Ipv6Addr>,
    pub tracker_id: Option<&'a str>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnnounceResponse {
    pub interval: Option<u64>,
    pub min_interval: Option<u64>,
    pub complete: Option<u64>,
    pub incomplete: Option<u64>,
    pub downloaded: Option<u64>,
    pub external_ip: Option<Ipv4Addr>,
    pub peers: Vec<SocketAddr>,
    pub peers6: Vec<SocketAddr>,
    pub warning: Option<String>,
    pub failure: Option<String>,
    pub tracker_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScrapeEntry {
    pub complete: Option<u64>,
    pub downloaded: Option<u64>,
    pub incomplete: Option<u64>,
    pub downloaders: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScrapeResponse {
    pub files: BTreeMap<InfoHash, ScrapeEntry>,
    pub warning: Option<String>,
    pub failure: Option<String>,
    pub min_interval: Option<u64>,
}

pub struct TrackerHttp<'a, 'b> {
    pub client: &'a HttpClient<'b>,
    pub profile: PrivacyProfile,
    pub cookies: &'a [CookieEntry],
    pub now_unix: i64,
}

impl TrackerHttp<'_, '_> {
    pub async fn announce(
        &self,
        pool: &mut DnsProcPool,
        url: &str,
        request: &AnnounceRequest<'_>,
    ) -> Result<AnnounceResponse, EngineError> {
        let mut request = request.clone();
        if !self.client.ipv6_enabled {
            request.ipv6 = None;
        }
        let url = announce_url(url, &request, self.profile)?;
        let body = self.fetch(pool, &url).await?;
        Ok(parse_announce(body.as_slice(), self.client.ipv6_enabled)?)
    }

    pub async fn scrape(
        &self,
        pool: &mut DnsProcPool,
        url: &str,
        hashes: &[InfoHash],
    ) -> Result<ScrapeResponse, EngineError> {
        let url = scrape_url(url, hashes)?;
        Ok(parse_scrape(self.fetch(pool, &url).await?.as_slice())?)
    }

    async fn fetch(&self, pool: &mut DnsProcPool, url: &str) -> Result<BoundedBody, EngineError> {
        let response = fetch_kind(
            self.client,
            pool,
            FetchOptions {
                url,
                headers: HeaderMap::new(),
                range: None,
                cookies: self.cookies,
                profile: self.profile,
                now_unix: self.now_unix,
            },
            ResponseKind::Announce,
        )
        .await?;
        if response.status() != StatusCode::OK {
            return Err(invalid(format!("tracker HTTP response {}", response.status())).into());
        }
        Ok(response.into_body())
    }
}

pub fn announce_url(
    url: &str,
    request: &AnnounceRequest<'_>,
    profile: PrivacyProfile,
) -> Result<String, EngineError> {
    let (base, delimiter) = query_base(url)?;
    let hash = percent_encode(request.info_hash.as_bytes(), true);
    let peer_id = percent_encode(&request.peer_id, true);
    let AnnounceRequest {
        port,
        uploaded,
        downloaded,
        left,
        num_want,
        key,
        ..
    } = request;
    let mut result = format!(
        "{base}{delimiter}info_hash={hash}&peer_id={peer_id}&port={port}&uploaded={uploaded}&downloaded={downloaded}&left={left}&numwant={num_want}&key={key:08X}&compact=1&supportcrypto=1"
    );
    if request.require_crypto {
        result.push_str("&requirecrypto=1");
    }
    if request.corrupt != 0 {
        let _ = write!(result, "&corrupt={}", request.corrupt);
    }
    let event = match request.event {
        UdpEvent::Stopped => "stopped",
        _ if request.partial_seed => "paused",
        UdpEvent::Started => "started",
        UdpEvent::Completed => "completed",
        UdpEvent::None => "",
    };
    if !event.is_empty() {
        let _ = write!(result, "&event={event}");
    }
    if let Some(id) = request.tracker_id.filter(|id| !id.is_empty()) {
        let _ = write!(result, "&trackerid={}", percent_encode(id.as_bytes(), true));
    }
    if !profile.is_strict() {
        if let Some(ip) = request.ipv4 {
            let _ = write!(result, "&ipv4={ip}");
        }
        if let Some(ip) = request.ipv6 {
            let _ = write!(
                result,
                "&ipv6={}",
                percent_encode(ip.to_string().as_bytes(), true)
            );
        }
    }
    Ok(result)
}

pub fn scrape_url(url: &str, hashes: &[InfoHash]) -> Result<String, EngineError> {
    let (mut result, mut delimiter) = query_base(url)?;
    for hash in hashes {
        let _ = write!(
            result,
            "{delimiter}info_hash={}",
            percent_encode(hash.as_bytes(), true)
        );
        delimiter = '&';
    }
    Ok(result)
}

fn query_base(url: &str) -> Result<(String, char), EngineError> {
    let parsed = Url::parse_endpoint(url)?;
    if parsed.host.is_empty() || !matches!(parsed.scheme.as_str(), "http" | "https" | "udp") {
        return Err(invalid("invalid tracker URL").into());
    }
    if parsed.scheme == "udp" {
        return Err(EngineError::InvalidUrl("expected an HTTP tracker".into()));
    }
    let base = parsed.full.split('#').next().unwrap_or_default();
    Ok((base.to_owned(), if base.contains('?') { '&' } else { '?' }))
}

pub fn parse_announce(bytes: &[u8], ipv6_enabled: bool) -> Result<AnnounceResponse, CodecError> {
    let root = decode_dictionary(bytes)?;
    let mut response = AnnounceResponse {
        interval: number(&root, b"interval"),
        min_interval: number(&root, b"min interval"),
        complete: number(&root, b"complete"),
        incomplete: number(&root, b"incomplete"),
        downloaded: number(&root, b"downloaded"),
        external_ip: root
            .get(b"external ip")
            .and_then(BencValue::as_bytes)
            .and_then(|ip| <[u8; 4]>::try_from(ip).ok())
            .map(Ipv4Addr::from),
        warning: string(&root, b"warning message"),
        failure: string(&root, b"failure reason"),
        tracker_id: string(&root, b"tracker id"),
        ..AnnounceResponse::default()
    };
    if let Some(peers) = root.get(b"peers") {
        if let Some(bytes) = peers.as_bytes() {
            response.peers = CompactAddr::decode_v4(bytes)?
                .into_iter()
                .map(|v| SocketAddr::from((v.ip, v.port)))
                .collect();
        } else if let Some(entries) = peers.as_list() {
            for peer in entries.iter().filter_map(dict_peer) {
                if peer.is_ipv4() {
                    response.peers.push(peer);
                } else if ipv6_enabled {
                    response.peers6.push(peer);
                }
            }
        }
    }
    if ipv6_enabled && let Some(bytes) = root.get(b"peers6").and_then(BencValue::as_bytes) {
        response.peers6.extend(
            CompactAddr::decode_v6(bytes)?
                .into_iter()
                .map(|v| SocketAddr::from((v.ip, v.port))),
        );
    }
    Ok(response)
}

pub fn parse_scrape(bytes: &[u8]) -> Result<ScrapeResponse, CodecError> {
    let root = decode_dictionary(bytes)?;
    let mut response = ScrapeResponse {
        warning: string(&root, b"warning message"),
        failure: string(&root, b"failure reason"),
        min_interval: root
            .get(b"flags")
            .and_then(|flags| number(flags, b"min_request_interval")),
        ..ScrapeResponse::default()
    };
    if let Some(files) = root.get(b"files").and_then(BencValue::as_dict) {
        for (key, item) in files {
            if let Ok(hash) = <[u8; 20]>::try_from(key.as_slice()) {
                response.files.insert(
                    InfoHash::from_bytes(hash),
                    ScrapeEntry {
                        complete: number(item, b"complete"),
                        downloaded: number(item, b"downloaded"),
                        incomplete: number(item, b"incomplete"),
                        downloaders: number(item, b"downloaders"),
                    },
                );
            }
        }
    }
    Ok(response)
}

fn decode_dictionary(bytes: &[u8]) -> Result<BencValue, CodecError> {
    let value = bencode::decode_budget(bytes, MAX_DEPTH_TRACKER, MAX_NODES_NETWORK)?;
    if value.as_dict().is_none() {
        return Err(invalid("tracker response must be a dictionary"));
    }
    Ok(value)
}

fn number(value: &BencValue, key: &[u8]) -> Option<u64> {
    u64::try_from(value.get(key)?.as_int()?).ok()
}

fn string(value: &BencValue, key: &[u8]) -> Option<String> {
    value.get(key)?.as_str().map(str::to_owned)
}

fn dict_peer(value: &BencValue) -> Option<SocketAddr> {
    let address = value.get(b"ip")?.as_str()?.parse::<IpAddr>().ok()?;
    let port = u16::try_from(number(value, b"port")?).ok()?;
    (port != 0).then_some(SocketAddr::new(address, port))
}

fn invalid(message: impl Into<String>) -> CodecError {
    CodecError::Invalid(message.into())
}
