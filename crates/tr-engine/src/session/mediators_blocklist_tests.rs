use std::net::SocketAddr;
use std::time::Instant;

use bytes::Bytes;
use tr_codec::InfoHash;

use super::DiscoveryMediator;
use crate::discovery::blocklist::Blocklist;
use crate::discovery::lpd::Lpd;
use crate::discovery::{DhtEvent, DiscoveryPolicy, DiscoveryToggles};
use crate::net::FamilyPolicy;
use crate::net::bind::BindAddresses;
use crate::net::udp_mux::{UdpProtocol, UdpTx};
use crate::peer::utp::Mux;
use crate::seams::{PrivacyProfile, RngMode};
use crate::session::listeners::UdpIngress;
use crate::stats::telemetry::Telemetry;

type R = Result<(), Box<dyn std::error::Error>>;
const BAD: &str = "1.2.3.4:6881";
const GOOD: &str = "9.9.9.9:6881";

fn mediator() -> Result<DiscoveryMediator, Box<dyn std::error::Error>> {
    let p = PrivacyProfile::UpstreamCompat;
    let binds = BindAddresses::parse("127.0.0.1", "", p)?;
    let policy = DiscoveryPolicy::new(p, binds, DiscoveryToggles::defaults_for(p));
    Ok(DiscoveryMediator {
        policy,
        dht: None,
        lpd: None,
        portmap: None,
        announcer: Default::default(),
        udp_tracker: Default::default(),
        ip_cache: crate::net::ip_cache::IpCache::new(p, binds),
    })
}

fn blocklist() -> Result<Blocklist, Box<dyn std::error::Error>> {
    let mut list = Blocklist::new(true);
    list.reload(b"bad:1.2.3.0-1.2.3.255\n")?;
    Ok(list)
}

fn hits(list: &mut Blocklist) -> u64 {
    let mut t = Telemetry::default();
    list.drain_telemetry(&mut t);
    t.discovery.blocklist_hits
}

#[test]
fn utp_datagrams_from_blocked_sources_count_once_each() -> R {
    let mut m = mediator()?;
    let mut list = blocklist()?;
    let (tx, _out) = UdpTx::channel();
    let (mut mux, _cmd) = Mux::new(tx.clone(), FamilyPolicy::V4Only, RngMode::Seeded(1));
    for (addr, expect) in [(BAD, 1), (GOOD, 0)] {
        let source: SocketAddr = addr.parse()?;
        let packet = UdpIngress::Datagram {
            protocol: UdpProtocol::Utp,
            source,
            bytes: Bytes::from_static(&[0; 20]),
        };
        m.udp_packet(packet, &tx, &mut mux, &mut list, Instant::now(), 0);
        assert_eq!(hits(&mut list), expect, "{addr}");
    }
    Ok(())
}

#[test]
fn dht_peers_count_only_blocklisted_addresses() -> R {
    let m = mediator()?;
    let mut list = blocklist()?;
    let peers = vec![BAD.parse()?, GOOD.parse()?, BAD.parse()?];
    let event = DhtEvent {
        info_hash: InfoHash::from_bytes([1; 20]),
        peers,
    };
    let kept = m.dht_peers(event, |_| true, &mut list).ok_or("kept")?;
    assert_eq!(kept.peers.len(), 1);
    assert_eq!(hits(&mut list), 2);
    Ok(())
}

#[test]
fn tracker_peers_count_blocklisted_and_ignore_other_rejects() -> R {
    let m = mediator()?;
    let mut list = blocklist()?;
    let zero_port: SocketAddr = "9.9.9.8:0".parse()?;
    let peers = [BAD.parse()?, GOOD.parse()?, zero_port];
    assert_eq!(m.tracker_peers(peers, &mut list), [GOOD.parse()?]);
    assert_eq!(hits(&mut list), 1);
    Ok(())
}

#[tokio::test]
async fn lpd_announcements_from_blocked_sources_count() -> R {
    let mut m = mediator()?;
    let mut list = blocklist()?;
    let mut rng = RngMode::Seeded(3);
    let port = tr_codec::Port::new(51413)?;
    // Multicast sockets are unavailable in some sandboxes; without LPD there is nothing to count.
    let Ok(lpd) = Lpd::bind(m.policy, port, &mut rng) else {
        return Ok(());
    };
    m.lpd = Some(lpd);
    let blocked = m.lpd_peers(BAD.parse()?, b"BT-SEARCH", 0, |_| true, &mut list);
    assert!(blocked.is_empty());
    assert_eq!(
        hits(&mut list),
        u64::from(m.policy.allows_lpd(false, crate::net::IpFamily::V4))
    );
    Ok(())
}
