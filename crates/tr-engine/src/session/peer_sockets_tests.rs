use std::error::Error;
use std::io;
use std::net::UdpSocket;

use super::{EPHEMERAL_ATTEMPTS, PeerBindPlan, retry_ephemeral};
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::bind::{BindAddresses, SocketOptions};
use crate::seams::{PrivacyProfile, UdpMode};

type TestResult = Result<(), Box<dyn Error>>;

fn plan(requested: u16) -> Result<PeerBindPlan, EngineError> {
    let addresses = BindAddresses::parse("127.0.0.1", "", PrivacyProfile::VpnStrict)?;
    Ok(PeerBindPlan {
        addresses,
        requested: Some(requested),
        tcp: true,
        udp: Some((SocketOptions::peer_udp(false), UdpMode::Kernel)),
    })
}

fn in_use<T>(result: &Result<T, EngineError>) -> bool {
    matches!(result, Err(EngineError::Io(e)) if e.kind() == io::ErrorKind::AddrInUse)
}

/// Repro: the TCP port the set lands on is already taken for UDP.
#[tokio::test(flavor = "current_thread")]
async fn a_set_whose_udp_port_is_taken_fails_with_addr_in_use() -> TestResult {
    let held = UdpSocket::bind("127.0.0.1:0")?;
    let taken = held.local_addr()?.port();
    assert!(in_use(&plan(0)?.bind_on(Some(taken))));
    assert!(in_use(&plan(taken)?.bind()), "a fixed port still fails");
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn port_zero_moves_past_a_taken_udp_port_to_a_matching_set() -> TestResult {
    let held = UdpSocket::bind("127.0.0.1:0")?;
    let taken = held.local_addr()?.port();
    let plan = plan(0)?;
    let first = |attempt| plan.bind_on(Some(if attempt == 1 { taken } else { 0 }));
    let sockets = retry_ephemeral(true, first)?;
    let port = sockets.port.ok_or("no port")?.get();
    assert_ne!(port, taken);
    let tcp = sockets.tcp.ok_or("no TCP")?.local_addr(IpFamily::V4)?;
    assert_eq!(tcp.ok_or("no TCP v4")?.port(), port);
    let udp = sockets.udp.ok_or("no UDP")?.local_addr(IpFamily::V4)?;
    assert_eq!(udp.ok_or("no UDP v4")?.port(), port);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn port_zero_without_tcp_still_binds_udp() -> TestResult {
    let mut plan = plan(0)?;
    plan.tcp = false;
    let sockets = plan.bind()?;
    assert!(sockets.tcp.is_none());
    let udp = sockets.udp.ok_or("no UDP")?.local_addr(IpFamily::V4)?;
    assert_eq!(udp.map(|a| a.port()), sockets.port.map(|p| p.get()));
    assert!(sockets.port.is_some());
    Ok(())
}

#[test]
fn port_zero_without_any_transport_opens_no_socket() -> TestResult {
    let mut plan = plan(0)?;
    (plan.tcp, plan.udp) = (false, None);
    let sockets = plan.bind()?;
    assert!(sockets.tcp.is_none() && sockets.udp.is_none() && sockets.port.is_none());
    Ok(())
}

#[test]
fn retry_stops_after_the_cap_and_only_for_ephemeral_addr_in_use() {
    let fail =
        |kind: io::ErrorKind| -> Result<(), EngineError> { Err(io::Error::from(kind).into()) };
    for (ephemeral, kind, calls) in [
        (true, io::ErrorKind::AddrInUse, EPHEMERAL_ATTEMPTS),
        (false, io::ErrorKind::AddrInUse, 1),
        (true, io::ErrorKind::PermissionDenied, 1),
    ] {
        let mut seen = 0;
        let result = retry_ephemeral(ephemeral, |attempt| {
            seen = attempt;
            fail(kind)
        });
        assert!(matches!(result, Err(EngineError::Io(e)) if e.kind() == kind));
        assert_eq!(seen, calls, "ephemeral={ephemeral} kind={kind:?}");
    }
}
