use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use nix::sys::socket::{getsockopt, sockopt};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;

use crate::error::EngineError;
use crate::seams::{PrivacyProfile, UdpMode};
use crate::spawner::ReactorTasks;

use super::bind::{BindAddresses, SocketOptions, bind_tcp, bind_udp, connect_tcp};
use super::ip_cache::{IP_CHECK_V4_URL, IP_CHECK_V6_URL, IpCache, parse_global_response};
use super::udp_mux::{
    DualUdpSockets, UDP_TX_CAPACITY, UdpMux, UdpProtocol, UdpTx, classify, decode_relay_frame,
    encode_relay_frame,
};
use super::{FamilyPolicy, IpFamily};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn loopback(port: u16) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, port))
}

#[test]
fn explicit_bind_validation_fails_closed() -> TestResult {
    let compat = PrivacyProfile::UpstreamCompat;
    for (v4, v6) in [
        ("not-a-host", ""),
        ("::1", ""),
        ("", "127.0.0.1"),
        ("", "::ffff:127.0.0.1"),
    ] {
        assert!(matches!(
            BindAddresses::parse(v4, v6, compat),
            Err(EngineError::Io(ref error)) if error.kind() == ErrorKind::InvalidInput
        ));
    }
    let default = BindAddresses::parse("", "", compat)?;
    assert_eq!(default.family_policy(), FamilyPolicy::DualStack);
    let strict = BindAddresses::parse("", "", PrivacyProfile::VpnStrict)?;
    assert_eq!(strict.family_policy(), FamilyPolicy::V4Only);
    assert_eq!(strict.addr(IpFamily::V6, 51413), None);
    assert!(!strict.has_explicit_interface());
    let explicit = BindAddresses::parse("127.0.0.1", "::1", PrivacyProfile::VpnStrict)?;
    assert!(explicit.has_explicit_interface());
    assert_eq!(explicit.family_policy(), FamilyPolicy::DualStack);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn listeners_keep_v6_only_and_never_fall_back_when_port_is_taken() -> TestResult {
    let udp = bind_udp(
        (Ipv6Addr::UNSPECIFIED, 0).into(),
        SocketOptions::peer_udp(true),
    )?;
    let tcp = bind_tcp(
        (Ipv6Addr::UNSPECIFIED, 0).into(),
        SocketOptions::default(),
        8,
    )?;
    assert!(getsockopt(&udp, sockopt::Ipv6V6Only)?);
    assert!(getsockopt(&tcp, sockopt::Ipv6V6Only)?);
    assert!(getsockopt(&udp, sockopt::RcvBuf)? > 0);
    assert!(getsockopt(&udp, sockopt::SndBuf)? > 0);
    let bound = bind_udp(loopback(0), SocketOptions::default())?;
    let actual = bound.local_addr()?;
    assert!(matches!(
        bind_udp(actual, SocketOptions::default()),
        Err(EngineError::Io(ref error)) if error.kind() == ErrorKind::AddrInUse
    ));
    let mut empty = [0; 16];
    assert!(
        matches!(bound.try_recv_from(&mut empty), Err(ref error) if error.kind() == ErrorKind::WouldBlock)
    );
    Ok(())
}

#[test]
fn relay_frames_preserve_both_wire_families_and_reject_invalid_headers() -> TestResult {
    let v4 = SocketAddr::from((Ipv4Addr::new(10, 1, 2, 3), 51413));
    let v6 = SocketAddr::from((Ipv6Addr::LOCALHOST, 6881));
    let ipv4 = b"TR\x01\x04\x0a\x01\x02\x03\xc8\xd5data";
    let ipv6 = b"TR\x01\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x1a\xe1data";
    assert_eq!(encode_relay_frame(v4, b"data")?, ipv4);
    assert_eq!(encode_relay_frame(v6, b"data")?, ipv6);
    assert_eq!(decode_relay_frame(ipv4)?, (v4, b"data".as_slice()));
    assert_eq!(decode_relay_frame(ipv6)?, (v6, b"data".as_slice()));
    for malformed in [b"TR\x02\x04".as_slice(), b"TR\x01\x05", b"TR\x01\x06\0\0"] {
        assert!(decode_relay_frame(malformed).is_err());
    }
    for (payload, protocol) in [
        (b"d1:ade".as_slice(), UdpProtocol::Dht),
        (b"\0\0\0\x03\x23\0\0\0", UdpProtocol::Tracker),
        (b"\0\0\0\x04\x23\0\0\0", UdpProtocol::Utp),
        (b"\0\0\0\x01\x23\0\0", UdpProtocol::Utp),
    ] {
        assert_eq!(classify(payload), protocol);
    }
    Ok(())
}

#[test]
fn bounded_udp_channel_drops_overflow_without_waiting() -> TestResult {
    let (tx, mut rx) = UdpTx::channel();
    for _ in 0..UDP_TX_CAPACITY {
        assert!(tx.try_send(loopback(9), b"queued"));
    }
    assert!(!tx.try_send(loopback(9), b"drop"));
    assert_eq!(rx.try_recv()?.payload, b"queued");
    assert!(tx.try_send(loopback(9), b"next"));
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum Event {
    Packet(UdpProtocol, SocketAddr, Vec<u8>),
    Ack,
}

struct Hooks(mpsc::Sender<Event>);

impl Hooks {
    fn packet(&self, protocol: UdpProtocol, source: SocketAddr, packet: &[u8]) -> bool {
        self.0
            .try_send(Event::Packet(protocol, source, packet.to_vec()))
            .is_ok()
    }
}

impl UdpMux for Hooks {
    fn dht_packet(&mut self, source: SocketAddr, packet: &[u8]) {
        self.packet(UdpProtocol::Dht, source, packet);
    }

    fn tracker_packet(&mut self, source: SocketAddr, packet: &[u8]) {
        self.packet(UdpProtocol::Tracker, source, packet);
    }

    fn utp_packet(&mut self, source: SocketAddr, packet: &[u8]) -> bool {
        self.packet(UdpProtocol::Utp, source, packet)
    }

    fn issue_deferred_acks(&mut self) {
        let _ = self.0.try_send(Event::Ack);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn mux_dispatches_local_datagrams_and_issues_utp_ack_after_receive() -> TestResult {
    let listener = bind_udp(loopback(0), SocketOptions::default())?;
    let mux = DualUdpSockets::new(Some(listener), None, FamilyPolicy::V4Only, UdpMode::Kernel);
    let destination = mux
        .local_addr(IpFamily::V4)?
        .ok_or("mux missing IPv4 socket")?;
    let (events_tx, mut events_rx) = mpsc::channel(8);
    let mut tasks = ReactorTasks::default();
    let tx = mux.start(Hooks(events_tx), &mut tasks)?;
    let sender = UdpSocket::bind(loopback(0)).await?;
    let source = sender.local_addr()?;
    for (protocol, packet) in [
        (UdpProtocol::Dht, b"de".as_slice()),
        (UdpProtocol::Tracker, b"\0\0\0\x01\x11\x22\x33\x44"),
        (UdpProtocol::Utp, b"\x21utp"),
    ] {
        sender.send_to(packet, destination).await?;
        let received = tokio::time::timeout(Duration::from_secs(2), events_rx.recv()).await?;
        assert_eq!(
            received,
            Some(Event::Packet(protocol, source, packet.to_vec()))
        );
    }
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), events_rx.recv()).await?,
        Some(Event::Ack)
    );
    drop(tx);
    let joined = tokio::time::timeout(Duration::from_secs(2), tasks.join_next())
        .await?
        .ok_or("mux task missing")?;
    joined??;
    Ok(())
}

#[test]
fn ip_cache_compat_uses_local_route_and_strict_refuses_probe() -> TestResult {
    let compat = PrivacyProfile::UpstreamCompat;
    let binds = BindAddresses::parse("", "", compat)?;
    let mut cache = IpCache::new(compat, binds);
    assert_eq!(
        cache.probe_source(loopback(9))?,
        IpAddr::V4(Ipv4Addr::LOCALHOST)
    );
    assert_eq!(cache.query_url(IpFamily::V4)?, IP_CHECK_V4_URL);
    assert_eq!(cache.query_url(IpFamily::V6)?, IP_CHECK_V6_URL);
    assert!(cache.begin_query(IpFamily::V4, 0)?.is_none());
    let public: IpAddr = "8.8.8.8".parse()?;
    assert!(cache.set_global_addr(public)?);
    assert!(!cache.set_global_addr(IpAddr::V4(Ipv4Addr::LOCALHOST))?);
    assert_eq!(cache.global_addr(IpFamily::V4)?, Some(public));
    assert_eq!(
        parse_global_response(IpFamily::V4, 200, b" 8.8.8.8\r\n")?,
        public
    );
    for (family, status, body) in [
        (IpFamily::V6, 200, b"8.8.8.8".as_slice()),
        (IpFamily::V4, 200, b"100.64.0.1"),
        (IpFamily::V4, 404, b"8.8.8.8"),
        (IpFamily::V4, 200, b"8.8.8.8 9.9.9.9"),
    ] {
        assert!(parse_global_response(family, status, body).is_err());
    }
    let strict = PrivacyProfile::VpnStrict;
    let mut blocked = IpCache::new(strict, BindAddresses::parse("127.0.0.1", "", strict)?);
    assert!(matches!(
        blocked.probe_source(loopback(9)),
        Err(EngineError::PrivacyBlocked(_))
    ));
    assert!(matches!(
        blocked.begin_query(IpFamily::V4, 0),
        Err(EngineError::PrivacyBlocked(_))
    ));
    assert!(matches!(
        blocked.set_global_addr(public),
        Err(EngineError::PrivacyBlocked(_))
    ));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn connect_tcp_binds_explicit_ip_and_rejects_unassignable_bind() -> TestResult {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let target = listener.local_addr()?;
    let ok_binds = BindAddresses::parse("127.0.0.1", "", PrivacyProfile::VpnStrict)?;
    let (stream, accepted) = tokio::time::timeout(Duration::from_secs(2), async {
        tokio::try_join!(connect_tcp(target, Some(ok_binds)), async {
            listener.accept().await.map_err(EngineError::from)
        })
    })
    .await??;
    assert_eq!(stream.local_addr()?.ip(), Ipv4Addr::LOCALHOST);
    assert_eq!(accepted.1.ip(), Ipv4Addr::LOCALHOST);

    let missing = BindAddresses::parse("203.0.113.254", "", PrivacyProfile::VpnStrict)?;
    let err = connect_tcp(target, Some(missing))
        .await
        .err()
        .ok_or("missing bind IP succeeded")?;
    assert!(err.to_string().contains("BindFailed: 203.0.113.254:0:"));
    assert!(matches!(
        connect_tcp("[::1]:80".parse()?, Some(ok_binds)).await,
        Err(EngineError::PrivacyBlocked(_))
    ));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn connect_tcp_canonicalizes_mapped_ipv4_and_udp_mux_keeps_v6_only() -> TestResult {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    let mapped: SocketAddr = format!("[::ffff:127.0.0.1]:{port}").parse()?;
    let v6_only = BindAddresses::parse("", "::1", PrivacyProfile::VpnStrict)?;
    assert!(matches!(
        connect_tcp(mapped, Some(v6_only)).await,
        Err(EngineError::PrivacyBlocked(_))
    ));
    let missing_v4 = BindAddresses::parse("203.0.113.254", "", PrivacyProfile::UpstreamCompat)?;
    let err = connect_tcp(mapped, Some(missing_v4))
        .await
        .err()
        .ok_or("bypassed bind")?;
    assert!(err.to_string().contains("BindFailed: 203.0.113.254:0:"));
    let v4_strict = BindAddresses::parse("127.0.0.1", "", PrivacyProfile::VpnStrict)?;
    let (stream, accepted) = tokio::time::timeout(Duration::from_secs(2), async {
        tokio::try_join!(connect_tcp(mapped, Some(v4_strict)), async {
            listener.accept().await.map_err(EngineError::from)
        })
    })
    .await??;
    assert_eq!(stream.local_addr()?.ip(), Ipv4Addr::LOCALHOST);
    assert_eq!(accepted.1.ip(), Ipv4Addr::LOCALHOST);
    let v4 = bind_udp(loopback(0), SocketOptions::default())?;
    let v6 = bind_udp((Ipv6Addr::LOCALHOST, 0).into(), SocketOptions::default())?;
    let mux = DualUdpSockets::new(Some(v4), Some(v6), FamilyPolicy::V6Only, UdpMode::Kernel);
    assert!(mux.local_addr(IpFamily::V4)?.is_none() && mux.local_addr(IpFamily::V6)?.is_some());
    let bound = DualUdpSockets::bind(v6_only, 0, SocketOptions::default(), UdpMode::Kernel)?;
    assert!(bound.local_addr(IpFamily::V4)?.is_none());
    assert_eq!(
        bound.local_addr(IpFamily::V6)?.map(|addr| addr.ip()),
        Some(IpAddr::V6(Ipv6Addr::LOCALHOST))
    );
    Ok(())
}
