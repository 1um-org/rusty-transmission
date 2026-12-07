use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use crate::netns_pcap::{Frame, Interface, PROBE, Traffic, decode, interface};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn assigns_interface_roles_by_subnet_and_accepts_either_address_family() -> TestResult {
    for (address, role) in [
        ("10.200.1.20", Some(Interface::Vpn)),
        ("fd00:200:1::20", Some(Interface::Vpn)),
        ("10.200.2.20", Some(Interface::Physical)),
        ("fd00:200:2::20", Some(Interface::Physical)),
        ("127.0.0.11", Some(Interface::Loopback)),
        ("::1", Some(Interface::Loopback)),
        ("10.200.3.20", None),
        ("fd00:200:1:3::20", None),
    ] {
        assert_eq!(interface(address.parse()?), role);
    }
    Ok(())
}

fn udp(from: u16, to: u16, payload: &[u8]) -> Result<Vec<u8>, std::num::TryFromIntError> {
    let length = u16::try_from(payload.len() + 8)?;
    let mut datagram = from.to_be_bytes().to_vec();
    datagram.extend(to.to_be_bytes());
    datagram.extend(length.to_be_bytes());
    datagram.extend([0, 0]);
    datagram.extend(payload);
    Ok(datagram)
}

fn frame(
    source: IpAddr,
    target: IpAddr,
    protocol: u8,
    transport: &[u8],
) -> Result<Vec<u8>, std::num::TryFromIntError> {
    let mut wire = vec![0; 12];
    match (source, target) {
        (IpAddr::V4(source), IpAddr::V4(target)) => {
            wire.extend([8, 0, 0x45, 0]);
            wire.extend(u16::try_from(20 + transport.len())?.to_be_bytes());
            wire.extend([0, 0, 0, 0, 64, protocol, 0, 0]);
            wire.extend(source.octets());
            wire.extend(target.octets());
        }
        (IpAddr::V6(source), IpAddr::V6(target)) => {
            wire.extend([0x86, 0xdd, 0x60, 0, 0, 0]);
            wire.extend(u16::try_from(transport.len())?.to_be_bytes());
            wire.extend([protocol, 64]);
            wire.extend(source.octets());
            wire.extend(target.octets());
        }
        _ => return Ok(wire),
    }
    wire.extend(transport);
    Ok(wire)
}

#[test]
fn exact_ethernet_ipv4_udp_and_ipv6_tcp_frames() -> TestResult {
    let source = Ipv4Addr::new(10, 200, 1, 20).into();
    let target = Ipv4Addr::new(10, 200, 1, 10).into();
    let bytes = frame(source, target, 17, &udp(51413, 53, b"DNS")?)?;
    assert_eq!(
        decode(&bytes),
        Some(Frame {
            src: SocketAddr::new(source, 51413),
            dst: SocketAddr::new(target, 53),
            udp: true,
            data: b"DNS"
        })
    );
    assert!(decode(bytes.get(..bytes.len() - 1).unwrap_or_default()).is_none());

    let mut tcp = vec![
        0x12, 0x34, 4, 0x38, 0, 0, 0, 0, 0, 0, 0, 0, 0x50, 0, 0, 0, 0, 0, 0, 0,
    ];
    tcp.extend(b"CONNECT");
    let source = Ipv6Addr::LOCALHOST.into();
    let target = "fd00:200:2::10".parse()?;
    let wire = frame(source, target, 6, &tcp)?;
    assert_eq!(
        decode(&wire),
        Some(Frame {
            src: SocketAddr::new(source, 0x1234),
            dst: SocketAddr::new(target, 1080),
            udp: false,
            data: b"CONNECT"
        })
    );
    assert!(decode(b"short").is_none());
    Ok(())
}

#[test]
fn positive_control_and_privacy_vector_counters_distinguish_direction_and_dns() -> TestResult {
    let mut traffic = Traffic::default();
    assert_eq!(traffic.missing_control(), Some("harness probe"));
    let outgoing = "10.200.1.20:51413".parse()?;
    let response = "10.200.1.10:51413".parse()?;
    traffic.observe(
        Interface::Vpn,
        &Frame {
            src: response,
            dst: outgoing,
            udp: true,
            data: PROBE,
        },
    );
    assert_eq!(traffic.missing_control(), Some("DNS"));
    for (port, udp, data) in [
        (53, true, b"DNS".as_slice()),
        (1080, false, b"proxy"),
        (6771, true, b"LPD"),
        (1900, true, b"M-SEARCH"),
        (5351, true, b"NAT-PMP"),
        (6881, true, b"d1:y1:qe"),
        (8080, false, b"HTTP"),
    ] {
        traffic.observe(
            Interface::Vpn,
            &Frame {
                src: outgoing,
                dst: SocketAddr::new(response.ip(), port),
                udp,
                data,
            },
        );
    }
    assert_eq!(traffic.missing_control(), Some("IPv6"));
    traffic.observe(
        Interface::Physical,
        &Frame {
            src: "[fd00:200:2::20]:10000".parse()?,
            dst: "[fd00:200:2::10]:8080".parse()?,
            udp: false,
            data: b"GET",
        },
    );
    assert_eq!(traffic.missing_control(), None);
    for vector in 1..=8 {
        assert!(traffic.leak(vector));
        assert!(!Traffic::default().leak(vector));
    }
    let mut localhost = Traffic::default();
    let src = "127.0.0.1:49152".parse()?;
    localhost.observe(
        Interface::Loopback,
        &Frame {
            src,
            dst: "127.0.0.1:9091".parse()?,
            udp: false,
            data: b"JSON",
        },
    );
    assert!(!localhost.leak(6));
    localhost.observe(
        Interface::Loopback,
        &Frame {
            src,
            dst: "127.0.0.11:53".parse()?,
            udp: true,
            data: b"DNS",
        },
    );
    assert!(localhost.leak(6));
    Ok(())
}

#[test]
fn missing_control_requires_natpmp_and_classifies_fe80_outgoing_and_dht_hashes() -> TestResult {
    use tr_codec::InfoHash;
    use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery, KrpcWant};

    let without_natpmp = Traffic {
        probe: 1,
        dns: 1,
        proxy: 1,
        lpd: 1,
        ssdp: 1,
        natpmp: 0,
        dht: 1,
        ipv6: 1,
        ..Traffic::default()
    };
    assert_eq!(without_natpmp.missing_control(), Some("NAT-PMP"));

    let mut link_local = Traffic::default();
    let fe80_frame = Frame {
        src: "[fe80::1]:51413".parse()?,
        dst: "[ff02::c]:1900".parse()?,
        udp: true,
        data: b"M-SEARCH",
    };
    link_local.observe_packet(Interface::Vpn, &fe80_frame, false);
    assert_eq!(link_local.ssdp, 0);
    assert_eq!(link_local.ipv6, 0);
    link_local.observe(Interface::Vpn, &fe80_frame);
    assert_eq!(link_local.ssdp, 1);
    assert_eq!(link_local.ipv6, 1);

    let priv_hash = InfoHash::from_bytes([0xaa; 20]);
    let pub_hash = InfoHash::from_bytes([0xbb; 20]);
    let encode_get_peers = |hash| {
        KrpcMessage {
            tid: b"aa".to_vec(),
            body: KrpcBody::Query(KrpcQuery::GetPeers {
                id: [0x11; 20],
                info_hash: hash,
                want: KrpcWant::default(),
            }),
        }
        .encode()
    };
    let pub_wire = encode_get_peers(pub_hash)?;
    let priv_wire = encode_get_peers(priv_hash)?;
    let mut dht = Traffic::default();
    let frame_of = |data| Frame {
        src: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 200, 1, 20)), 51413),
        dst: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 200, 1, 10)), 6881),
        udp: true,
        data,
    };
    dht.observe_dht(&frame_of(&pub_wire), true, Some(&priv_hash));
    assert_eq!((dht.public_dht, dht.private_dht), (1, 0));
    dht.observe_dht(&frame_of(&priv_wire), true, Some(&priv_hash));
    assert_eq!((dht.public_dht, dht.private_dht), (1, 1));
    Ok(())
}
