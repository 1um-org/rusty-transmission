use std::net::{Ipv4Addr, SocketAddrV4};
use std::time::Duration;

use tokio::net::UdpSocket;
use tokio::time::Instant;

use super::*;
use crate::discovery::DiscoveryToggles;
use crate::net::bind::BindAddresses;
use crate::seams::PrivacyProfile;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn counters(pm: &mut Portmap) -> Telemetry {
    let mut t = Telemetry::default();
    pm.drain_telemetry(&mut t);
    t
}

fn portmap() -> Result<Portmap, Box<dyn std::error::Error>> {
    let p = PrivacyProfile::UpstreamCompat;
    let binds = BindAddresses::parse("127.0.0.1", "", p)?;
    let policy = DiscoveryPolicy::new(p, binds, DiscoveryToggles::defaults_for(p));
    Ok(Portmap::new(
        policy,
        Port::new(51413)?,
        &mut RngMode::Seeded(1),
    )?)
}

#[test]
fn partial_upnp_failure_counts_each_transport() -> TestResult {
    let mut pm = portmap()?;
    pm.record(&[], &[true, false]);
    let d = counters(&mut pm).discovery;
    assert_eq!((d.portmap_upnp_ok, d.portmap_upnp_err), (1, 1));
    assert_eq!((d.portmap_natpmp_ok, d.portmap_natpmp_err), (0, 0));
    Ok(())
}

/// Refuses NAT-PMP requests and answers PCP requests with a mapping for the same nonce.
async fn pcp_only_gateway(socket: UdpSocket) -> std::io::Result<()> {
    let mut buf = [0u8; 128];
    for _ in 0..2 {
        let (len, from) = socket.recv_from(&mut buf).await?;
        let request = buf.get(..len).unwrap_or_default();
        let reply = if request.first() == Some(&0) {
            vec![0, 0x82, 0, 2, 0, 0, 0, 0]
        } else {
            let mut r = vec![2, 0x81, 0, 0, 0, 0, 14, 16, 0, 0, 0, 1];
            r.extend([0; 12]);
            r.extend(request.get(24..36).unwrap_or_default());
            r.extend(request.get(36..40).unwrap_or_default());
            r.extend(request.get(40..42).unwrap_or_default());
            r.extend([0x15, 0xb5]);
            r.extend([0; 16]);
            r
        };
        socket.send_to(&reply, from).await?;
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn failed_natpmp_then_pcp_success_counts_both_attempts() -> TestResult {
    let gateway = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).await?;
    let target = gateway.local_addr()?;
    let sock = UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0)).await?;
    sock.connect(target).await?;
    let mut lease = NatLease::new(Transport::Udp, &mut RngMode::Seeded(2))?;
    lease.client = Some(NatPmpClient {
        socket: sock,
        timeout: Duration::from_secs(2),
    });
    let (served, first) = tokio::join!(
        pcp_only_gateway(gateway),
        lease.map_once(51413, Instant::now())
    );
    served?;
    assert_eq!(first, [false, true]);
    assert!(lease.pcp && lease.mapping.is_some());
    let mut pm = portmap()?;
    pm.record(&first, &[]);
    let d = counters(&mut pm).discovery;
    assert_eq!((d.portmap_natpmp_ok, d.portmap_natpmp_err), (1, 1));
    Ok(())
}
