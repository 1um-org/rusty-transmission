use crate::net::FamilyPolicy;
use crate::net::udp_mux::UdpTx;
use crate::peer::utp::{Mux, UtpMux, UtpTelemetry};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const B: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 6002);
use crate::seams::RngMode;

#[test]
fn rto_resends_counted_live_and_after_close() -> TestResult {
    let (tx, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(9));
    mux.connect(B, 0)?;
    output.try_recv()?;
    mux.tick(3000);
    assert_eq!(mux.take_telemetry().rto, 1);
    assert!(mux.take_telemetry() == UtpTelemetry::default());
    mux.tick(9000);
    mux.tick(21_000);
    assert_eq!(mux.connection_count(), 0);
    assert_eq!(mux.take_telemetry().rto, 1);
    Ok(())
}

#[test]
fn merge_sums_every_counter() {
    let one = UtpTelemetry {
        rto: 1,
        fast_resend: 2,
        mtu_probes: 3,
        sack: 4,
        burst_cap_hits: 5,
        rx_drops: 6,
        malformed_closes: 7,
    };
    let mut total = one;
    total.merge(&one);
    assert_eq!(total.malformed_closes, 14);
    assert_eq!(total.rto + total.fast_resend + total.mtu_probes, 12);
    assert_eq!(total.sack + total.burst_cap_hits + total.rx_drops, 30);
}
