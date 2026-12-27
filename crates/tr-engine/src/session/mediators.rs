//! Route reactor ingress to the discovery and transport owners.

use std::net::{IpAddr, SocketAddr};
use std::time::Instant;

use bytes::Bytes;
use http::HeaderMap;
use tr_codec::InfoHash;

use crate::discovery::announcer::{Announcer, Upkeep, filter_tracker_peers};
use crate::discovery::blocklist::Blocklist;
use crate::discovery::dht::DhtHandle;
use crate::discovery::lpd::Lpd;
use crate::discovery::portmap::Portmap;
use crate::discovery::tracker_udp::{UdpOutcome, UdpTracker};
use crate::discovery::{DhtEvent, DiscoveryPolicy};
use crate::error::EngineError;
use crate::net::http_client::HttpClient;
use crate::net::http_fetch::{CookieEntry, FetchOptions, fetch};
use crate::net::http_pool::KeepAlive;
use crate::net::ip_cache::IpCache;
use crate::net::tls::LazyTls;
use crate::net::udp_mux::{UdpProtocol, UdpTx};
use crate::net::{IpFamily, dns::DnsSource};
use crate::peer::utp::Mux;
use crate::peer::webseed::{HttpWebseedFetch, Webseed, WebseedKind};
use crate::seams::{EnvMode, PrivacyProfile};
use crate::session::listeners::UdpIngress;
use crate::spawner::DnsProcPool;

#[path = "mediators_webseed_types.rs"]
mod webseed_types;
pub use webseed_types::{WebseedBatchError, WebseedTask};

pub struct DiscoveryMediator {
    pub policy: DiscoveryPolicy,
    pub dht: Option<DhtHandle>,
    pub lpd: Option<Lpd>,
    pub portmap: Option<Portmap>,
    pub announcer: Announcer,
    pub udp_tracker: UdpTracker,
    pub ip_cache: IpCache,
}

impl DiscoveryMediator {
    pub fn udp_packet(
        &mut self,
        packet: UdpIngress,
        tx: &UdpTx,
        utp: &mut Mux,
        blocklist: &mut Blocklist,
        now: Instant,
        utp_millis: u64,
    ) -> Option<UdpOutcome> {
        let UdpIngress::Datagram {
            protocol,
            source,
            bytes,
        } = packet
        else {
            utp.issue_deferred_acks();
            return None;
        };
        let family = IpFamily::of(source.ip());
        if !self.policy.family_policy().allows(family) {
            return None;
        }
        match protocol {
            UdpProtocol::Dht => {
                if self.policy.allows_dht(false, family)
                    && let Some(dht) = &self.dht
                {
                    dht.handle_packet(source, &bytes);
                }
            }
            UdpProtocol::Tracker => return self.udp_tracker.receive(tx, source, &bytes, now),
            UdpProtocol::Utp if !blocklist.check_hit(source.ip()) => {
                utp.handle_packet_bytes(source, bytes, utp_millis);
            }
            UdpProtocol::Utp => {}
        }
        None
    }

    pub fn dht_peers(
        &self,
        mut event: DhtEvent,
        is_public: impl FnOnce(InfoHash) -> bool,
        blocklist: &mut Blocklist,
    ) -> Option<DhtEvent> {
        if !is_public(event.info_hash) {
            return None;
        }
        event.peers.retain(|address| {
            self.policy.allows_dht(false, IpFamily::of(address.ip()))
                && !blocklist.check_hit(address.ip())
                && address.port() != 0
        });
        (!event.peers.is_empty()).then_some(event)
    }

    pub fn lpd_peers(
        &mut self,
        source: SocketAddr,
        payload: &[u8],
        now: i64,
        is_public: impl FnMut(InfoHash) -> bool,
        blocklist: &mut Blocklist,
    ) -> Vec<crate::discovery::lpd::LpdPeer> {
        self.lpd
            .as_mut()
            .filter(|_| {
                self.policy.allows_lpd(false, IpFamily::of(source.ip()))
                    && !blocklist.check_hit(source.ip())
            })
            .map_or_else(Vec::new, |lpd| {
                lpd.handle_packet(source, payload, now, is_public)
            })
    }

    pub fn upkeep(&mut self, now_unix: i64, now: Instant) -> (Upkeep, Vec<UdpOutcome>) {
        (self.announcer.tick(now_unix), self.udp_tracker.expire(now))
    }

    pub fn tracker_peers(
        &self,
        peers: impl IntoIterator<Item = SocketAddr>,
        blocklist: &mut Blocklist,
    ) -> Vec<SocketAddr> {
        filter_tracker_peers(self.policy, blocklist, peers)
    }

    pub fn blocklist_download_url<'a>(&self, configured: &'a str) -> Result<&'a str, EngineError> {
        let url = self.policy.blocklist_url(configured);
        if self.policy.settings_locked() {
            return Err(EngineError::PrivacyBlocked(
                "blocklist downloads are disabled".into(),
            ));
        }
        Ok(url)
    }

    pub async fn fetch_global_ip(
        &mut self,
        family: IpFamily,
        now: i64,
        client: &HttpClient<'_>,
        pool: &mut DnsProcPool,
    ) -> Result<Option<IpAddr>, EngineError> {
        if !self.policy.allows_tracker_ip(family) {
            return Err(EngineError::PrivacyBlocked(
                "IP address discovery is disabled".into(),
            ));
        }
        if self.ip_cache.source_addr(family)?.is_none() {
            self.ip_cache.refresh_source(family, now)?;
        }
        let Some(query) = self.ip_cache.begin_query(family, now)? else {
            return Ok(None);
        };
        let response = fetch(
            client,
            pool,
            FetchOptions {
                url: query.url,
                headers: HeaderMap::new(),
                range: None,
                cookies: &[],
                profile: PrivacyProfile::UpstreamCompat,
                now_unix: now,
            },
        )
        .await;
        match response {
            Ok(response) => {
                let status = response.status().as_u16();
                self.ip_cache
                    .finish_query(query, status, response.body().as_slice(), now)
            }
            Err(error) => {
                let _ = self.ip_cache.finish_query(query, 0, &[], now);
                Err(error)
            }
        }
    }
}

pub fn reload_blocklist(blocklist: &mut Blocklist, bytes: &[u8]) -> Result<usize, EngineError> {
    blocklist.reload(bytes)
}

pub async fn run_webseed_batch(
    client: &HttpClient<'_>,
    dns: &mut DnsProcPool,
    task: &WebseedTask,
    cookies: &[CookieEntry],
    profile: PrivacyProfile,
    now_unix: i64,
    charged_bytes: &mut u64,
) -> Result<(Vec<u8>, u64), WebseedBatchError> {
    let ctx = (cookies, profile, now_unix);
    let (dns, mut net) = (DnsSource::Pool(dns), Default::default());
    run_webseed_batch_inner(client, dns, task, ctx, None, (charged_bytes, &mut net)).await
}

pub async fn run_webseed_batch_lazy(
    client: &HttpClient<'_>,
    dns: DnsSource<'_>,
    task: &WebseedTask,
    ctx: (&[CookieEntry], PrivacyProfile, i64),
    lazy_tls: (&EnvMode, &mut LazyTls),
    out_state: (&mut u64, &mut crate::net::telemetry::NetCounters),
) -> Result<(Vec<u8>, u64), WebseedBatchError> {
    run_webseed_batch_inner(client, dns, task, ctx, Some(lazy_tls), out_state).await
}

async fn run_webseed_batch_inner(
    client: &HttpClient<'_>,
    dns: DnsSource<'_>,
    task: &WebseedTask,
    ctx: (&[CookieEntry], PrivacyProfile, i64),
    mut lazy_tls: Option<(&EnvMode, &mut LazyTls)>,
    (charged_bytes, net): (&mut u64, &mut crate::net::telemetry::NetCounters),
) -> Result<(Vec<u8>, u64), WebseedBatchError> {
    let (cookies, profile, now_unix) = ctx;
    *charged_bytes = 0;
    let seed =
        Webseed::new(WebseedKind::Bep19GetRight, &task.url).map_err(|error| WebseedBatchError {
            error,
            transferred: 0,
        })?;
    let mut fetcher = HttpWebseedFetch {
        seed: &seed,
        client,
        dns,
        profile,
        cookies,
        now_unix,
    };
    let mut idle = KeepAlive::default();
    let lazy = lazy_tls.as_mut().map(|(env, slot)| (&**env, &mut **slot));
    let spans = (task.file_spans.as_slice(), task.multi_file);
    let blocks = match fetcher
        .fetch_blocks_coalesced_keepalive(
            &mut idle,
            task.geometry,
            spans,
            &task.blocks,
            lazy,
            charged_bytes,
        )
        .await
    {
        Ok(blocks) => blocks,
        Err(error) => {
            net.merge(&idle.take_telemetry());
            return Err(WebseedBatchError {
                error,
                transferred: *charged_bytes,
            });
        }
    };
    // Only ranges that passed every check keep their charge, so here the charge is payload.
    net.webseed_payload_bytes = *charged_bytes;
    let mut out =
        Vec::with_capacity(blocks.len() * 8 + usize::try_from(*charged_bytes).unwrap_or(0));
    for (idx, data) in blocks {
        let len = u32::try_from(data.len()).map_err(|_| WebseedBatchError {
            error: invalid_ws("webseed block too large"),
            transferred: *charged_bytes,
        })?;
        out.extend_from_slice(&idx.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&data);
    }
    net.merge(&idle.take_telemetry());
    Ok((out, *charged_bytes))
}

fn invalid_ws(msg: &str) -> EngineError {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, msg).into()
}

pub fn decode_webseed_batch(mut buf: &[u8]) -> Result<Vec<(u32, Bytes)>, EngineError> {
    let mut blocks = Vec::new();
    while !buf.is_empty() {
        let (head, rest) = buf
            .split_at_checked(8)
            .ok_or_else(|| invalid_ws("short webseed header"))?;
        let (idx_b, len_b) = head
            .split_at_checked(4)
            .ok_or_else(|| invalid_ws("short index"))?;
        let idx = u32::from_le_bytes(idx_b.try_into().map_err(|_| invalid_ws("bad index"))?);
        let len = u32::from_le_bytes(len_b.try_into().map_err(|_| invalid_ws("bad len"))?) as usize;
        let (data, tail) = rest
            .split_at_checked(len)
            .ok_or_else(|| invalid_ws("short webseed body"))?;
        blocks.push((idx, Bytes::copy_from_slice(data)));
        buf = tail;
    }
    Ok(blocks)
}

#[cfg(test)]
#[path = "mediators_blocklist_tests.rs"]
mod blocklist_tests;
