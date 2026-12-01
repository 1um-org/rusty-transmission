//! Route reactor ingress to the discovery and transport owners.

use std::net::{IpAddr, SocketAddr};
use std::time::Instant;

use http::HeaderMap;
use tr_codec::{InfoHash, Port};

use crate::discovery::announcer::{Announcer, Upkeep, filter_tracker_peers};
use crate::discovery::blocklist::Blocklist;
use crate::discovery::dht::DhtHandle;
use crate::discovery::lpd::{Lpd, LpdTorrent};
use crate::discovery::natpmp::Gateway;
use crate::discovery::portmap::Portmap;
use crate::discovery::tracker_udp::{UdpOutcome, UdpTracker};
use crate::discovery::{DhtEvent, DiscoveryPolicy};
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::http_client::HttpClient;
use crate::net::http_fetch::{FetchOptions, fetch};
use crate::net::ip_cache::IpCache;
use crate::net::udp_mux::{UdpProtocol, UdpTx};
use crate::peer::utp::Mux;
use crate::seams::PrivacyProfile;
use crate::session::listeners::UdpIngress;
use crate::spawner::DnsProcPool;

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
        blocklist: &Blocklist,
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
            UdpProtocol::Utp if !blocklist.is_blocked(source.ip()) => {
                utp.handle_packet(source, &bytes, utp_millis);
            }
            UdpProtocol::Utp => {}
        }
        None
    }

    pub fn dht_peers(
        &self,
        mut event: DhtEvent,
        is_public: impl FnOnce(InfoHash) -> bool,
        blocklist: &Blocklist,
    ) -> Option<DhtEvent> {
        if !is_public(event.info_hash) {
            return None;
        }
        event.peers.retain(|address| {
            self.policy.allows_dht(false, IpFamily::of(address.ip()))
                && !blocklist.is_blocked(address.ip())
                && address.port() != 0
        });
        (!event.peers.is_empty()).then_some(event)
    }

    pub fn announce_lpd(&mut self, now: i64, running: &[LpdTorrent]) -> Vec<InfoHash> {
        self.lpd
            .as_mut()
            .map_or_else(Vec::new, |lpd| lpd.announce(now, running))
    }

    pub fn lpd_peers(
        &mut self,
        source: SocketAddr,
        payload: &[u8],
        now: i64,
        is_public: impl FnMut(InfoHash) -> bool,
        blocklist: &Blocklist,
    ) -> Vec<crate::discovery::lpd::LpdPeer> {
        self.lpd
            .as_mut()
            .filter(|_| {
                self.policy.allows_lpd(false, IpFamily::of(source.ip()))
                    && !blocklist.is_blocked(source.ip())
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
        blocklist: &Blocklist,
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

/// Run off the actor's turn and return the lease owner for the next pulse or teardown.
pub async fn pulse_portmap(
    mut portmap: Portmap,
    gateway: Option<Gateway>,
) -> (Portmap, Option<Port>) {
    portmap.pulse(gateway.as_ref()).await;
    let advertised = portmap.advertised_port();
    (portmap, advertised)
}
