use std::future::{pending, ready};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use tokio::time::Instant;
use tr_codec::{InfoHash, Port};

use super::lpd::{LPD_MAX_DATAGRAM, LpdProtocol, LpdTorrent};
use super::natpmp::{
    GATEWAY_PORT, Transport, decode_natpmp_map, decode_pcp_map, encode_natpmp_map, encode_pcp_map,
    parse_proc_net_route,
};
use super::portmap::{Portmap, UNMAP_TIMEOUT, shutdown_within};
use super::upnp::{parse_ssdp_location, validate_control_url};
use super::{DiscoveryPolicy, DiscoveryToggles};
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::bind::BindAddresses;
use crate::seams::{PrivacyProfile, RngMode};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn policy(profile: PrivacyProfile, v4: &str, v6: &str) -> Result<DiscoveryPolicy, EngineError> {
    Ok(DiscoveryPolicy::new(
        profile,
        BindAddresses::parse(v4, v6, profile)?,
        DiscoveryToggles::default(),
    ))
}

fn torrent(value: u8, private: bool, downloading: bool) -> LpdTorrent {
    LpdTorrent {
        info_hash: InfoHash::from_bytes([value; 20]),
        private,
        downloading,
        announce_after: 0,
    }
}

#[test]
fn lpd_emits_bep14_families_and_filters_both_directions() -> TestResult {
    let policy = policy(PrivacyProfile::UpstreamCompat, "", "")?;
    let mut sender = LpdProtocol::new(policy, Port::new(51413)?, "ABCDEFGHIJKL".into());
    let download = torrent(0xab, false, true);
    let seed = torrent(0xbc, false, false);
    let private = torrent(0xcd, true, true);
    let future = LpdTorrent {
        announce_after: 30,
        ..torrent(0xde, false, true)
    };
    let torrents = [private, seed, download, future];
    let (bytes, announced) = sender
        .packet_for(IpFamily::V4, 30, &torrents)
        .ok_or("IPv4 announce")?;
    assert_eq!(announced, [download.info_hash, seed.info_hash]);
    let golden = format!(
        "BT-SEARCH * HTTP/1.1\r\nHost: 239.192.152.143:6771\r\nPort: 51413\r\nInfohash: {}\r\nInfohash: {}\r\ncookie: ABCDEFGHIJKL\r\n\r\n\r\n",
        "AB".repeat(20),
        "BC".repeat(20),
    );
    assert_eq!(bytes, golden.as_bytes());
    let src: SocketAddr = "192.0.2.31:6771".parse()?;
    assert!(sender.handle_packet(src, &bytes, 30, |_| true).is_empty());
    let mut receiver = LpdProtocol::new(policy, Port::new(5000)?, "other".into());
    let peers = receiver.handle_packet(src, &bytes, 30, |hash| hash == seed.info_hash);
    assert_eq!(peers.len(), 1);
    let peer = peers.first().ok_or("matched public peer")?;
    assert_eq!(peer.info_hash, seed.info_hash);
    assert_eq!(peer.address, SocketAddr::new(src.ip(), 51413));

    let many: Vec<_> = (1..100).map(|n| torrent(n, false, true)).collect();
    let (v6, hashes) = sender
        .packet_for(IpFamily::V6, 30, &many)
        .ok_or("IPv6 announce")?;
    assert!(v6.len() <= LPD_MAX_DATAGRAM);
    assert!(v6.len() + 52 > LPD_MAX_DATAGRAM);
    assert_eq!(hashes.len(), 25);
    assert!(std::str::from_utf8(&v6)?.contains("Host: [ff15::efc0:988f]:6771\r\n"));
    Ok(())
}

#[test]
fn lpd_caps_incoming_work_and_rejects_wrong_versions() -> TestResult {
    let policy = policy(PrivacyProfile::UpstreamCompat, "", "")?;
    let mut lpd = LpdProtocol::new(policy, Port::new(51413)?, "cookie".into());
    let remote: SocketAddr = "192.0.2.1:6771".parse()?;
    let (payload, _) = lpd
        .packet_for(IpFamily::V4, 3, &[torrent(5, false, true)])
        .ok_or("announce")?;
    let valid = std::str::from_utf8(&payload)?.replace("cookie: cookie", "cookie: remote");
    let bad = valid.replace("HTTP/1.1", "HTTP/1.0");
    assert!(
        lpd.handle_packet(remote, bad.as_bytes(), 4, |_| true)
            .is_empty()
    );
    for _ in 0..49 {
        assert_eq!(
            lpd.handle_packet(remote, valid.as_bytes(), 4, |_| true)
                .len(),
            1
        );
    }
    assert!(
        lpd.handle_packet(remote, valid.as_bytes(), 4, |_| true)
            .is_empty()
    );
    assert_eq!(
        lpd.handle_packet(remote, valid.as_bytes(), 5, |_| true)
            .len(),
        1
    );
    let huge = vec![b'a'; LPD_MAX_DATAGRAM + 1];
    assert!(lpd.handle_packet(remote, &huge, 5, |_| true).is_empty());
    Ok(())
}

#[test]
fn strict_lpd_and_portmap_require_an_explicit_bind_in_the_active_family() -> TestResult {
    let profile = PrivacyProfile::VpnStrict;
    let port = Port::new(51413)?;
    let mut rng = RngMode::Seeded(1);
    let unbound = policy(profile, "", "")?;
    assert!(matches!(
        Portmap::new(unbound, port, &mut rng),
        Err(EngineError::PrivacyBlocked(_))
    ));
    let one = [torrent(1, false, true)];
    assert!(
        LpdProtocol::new(unbound, port, "one".into())
            .packet_for(IpFamily::V4, 3, &one)
            .is_none()
    );
    let v4 = policy(profile, "192.0.2.5", "")?;
    assert!(Portmap::new(v4, port, &mut rng).is_ok());
    let lpd = LpdProtocol::new(v4, port, "one".into());
    assert!(lpd.packet_for(IpFamily::V4, 3, &one).is_some());
    assert!(lpd.packet_for(IpFamily::V6, 3, &one).is_none());
    assert!(Portmap::new(policy(profile, "", "::1")?, port, &mut rng).is_err());
    Ok(())
}

#[test]
fn control_url_requires_http_literal_ssdp_responder() -> TestResult {
    let responder: IpAddr = "192.0.2.42".parse()?;
    let location = parse_ssdp_location(
        b"HTTP/1.1 200 OK\r\nLOCATION: http://192.0.2.42:8080/soap?igd=1\r\n\r\n",
    )
    .ok_or("SSDP location")?;
    let endpoint = validate_control_url(location, responder)?;
    assert_eq!(endpoint.address, SocketAddr::new(responder, 8080));
    assert_eq!(endpoint.path, "/soap?igd=1");
    for invalid in [
        "http://gateway.invalid/control",
        "https://192.0.2.42/control",
        "http://192.0.2.43/control",
        "http://192.0.2.42@192.0.2.43/control",
        "http://192.0.2.42:99999/control",
    ] {
        assert!(
            validate_control_url(invalid, responder).is_err(),
            "{invalid}"
        );
    }
    Ok(())
}

#[test]
fn route_parser_refuses_tunnels_and_carrier_nat() -> TestResult {
    let route = |interface: &str, gateway: &str| {
        format!(
            "Iface Destination Gateway Flags RefCnt Use Metric Mask MTU Window IRTT\n{interface} 00000000 {gateway} 0003 0 0 100 00000000 0 0 0\n"
        )
    };
    for interface in ["tun0", "wg0", "ppp0"] {
        assert!(parse_proc_net_route(&route(interface, "0102A8C0")).is_none());
    }
    assert!(parse_proc_net_route(&route("eth0", "01004064")).is_none());
    assert!(parse_proc_net_route(&route("eth0", "FEFF7F64")).is_none());
    let gateway = parse_proc_net_route(&route("eth0", "0102A8C0")).ok_or("allowed LAN gateway")?;
    assert_eq!(gateway.interface(), "eth0");
    assert_eq!(gateway.address(), Ipv4Addr::new(192, 168, 2, 1));
    let mut rejected_preferred = route("eth0", "0102A8C0");
    rejected_preferred.push_str("tun0 00000000 0102A8C0 0003 0 0 0 00000000 0 0 0\n");
    assert!(parse_proc_net_route(&rejected_preferred).is_none());
    Ok(())
}

#[test]
fn natpmp_and_pcp_ipv4_mapping_wire_fixtures() -> TestResult {
    assert_eq!(GATEWAY_PORT, 5351);
    assert_eq!(
        encode_natpmp_map(Transport::Tcp, 1234, 5678, 3600),
        [0, 2, 0, 0, 4, 210, 22, 46, 0, 0, 14, 16]
    );
    let reply = [0, 130, 0, 0, 0, 0, 0, 1, 4, 210, 22, 46, 0, 0, 14, 16];
    let mapped = decode_natpmp_map(&reply, Transport::Tcp, 1234)?;
    assert_eq!((mapped.external_port, mapped.lifetime), (5678, 3600));
    assert!(decode_natpmp_map(&reply, Transport::Udp, 1234).is_err());
    let nonce = [5; 12];
    let req = encode_pcp_map(
        Transport::Udp,
        1234,
        5678,
        3600,
        Ipv4Addr::new(192, 0, 2, 9),
        nonce,
    );
    assert_eq!(req.get(..8), Some([2, 1, 0, 0, 0, 0, 14, 16].as_slice()));
    assert_eq!(
        req.get(24..37),
        Some([5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 17].as_slice())
    );
    let mut response = vec![2, 0x81, 0, 0, 0, 0, 14, 16, 0, 0, 0, 1];
    response.extend([0; 12]);
    response.extend(nonce);
    response.extend([17, 0, 0, 0, 4, 210, 22, 46]);
    response.extend(Ipv4Addr::new(192, 0, 2, 9).to_ipv6_mapped().octets());
    let mapped = decode_pcp_map(&response, Transport::Udp, 1234, nonce)?;
    assert_eq!((mapped.external_port, mapped.lifetime), (5678, 3600));
    assert!(decode_pcp_map(&response, Transport::Udp, 1234, [6; 12]).is_err());
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn all_unmap_attempts_share_the_earliest_deadline() {
    let start = Instant::now();
    assert!(!shutdown_within(start + Duration::from_secs(4), pending()).await);
    assert_eq!(start.elapsed(), UNMAP_TIMEOUT);
    let start = Instant::now();
    assert!(!shutdown_within(start + Duration::from_millis(5), pending()).await);
    assert_eq!(start.elapsed(), Duration::from_millis(5));
    assert!(shutdown_within(Instant::now() + UNMAP_TIMEOUT, ready(true)).await);
}
