#![forbid(unsafe_code)]

use std::error::Error;
use std::io;
use std::net::{IpAddr, Ipv4Addr};

use tr_engine::EngineError;
use tr_engine::discovery::natpmp::parse_proc_net_route;
use tr_engine::discovery::upnp::{parse_ssdp_location, validate_control_url};

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn ssdp_control_endpoint_is_pinned_to_the_literal_responder() -> TestResult {
    let responder = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let location = parse_ssdp_location(
        b"HTTP/1.1 200 OK\r\nLOCATION: http://127.0.0.1:49152/device.xml\r\n\r\n",
    )
    .ok_or_else(|| io::Error::other("expected a device location"))?;
    let description = validate_control_url(location, responder)?;
    assert_eq!(description.address, "127.0.0.1:49152".parse()?);
    assert_eq!(description.path, "/device.xml");

    let service = validate_control_url("http://127.0.0.1:49152/control?service=wan", responder)?;
    assert_eq!(service.address, description.address);
    assert_eq!(service.path, "/control?service=wan");
    for url in [
        "http://router.invalid/control",
        "http://127.0.0.2:49152/control",
    ] {
        assert!(matches!(
            validate_control_url(url, responder),
            Err(EngineError::PrivacyBlocked(_))
        ));
    }
    Ok(())
}

fn route(interface: &str, gateway: Ipv4Addr, metric: u32) -> String {
    let encoded_gateway = u32::from_le_bytes(gateway.octets());
    format!(
        "{interface}\t00000000\t{encoded_gateway:08X}\t0003\t0\t0\t{metric}\t00000000\t0\t0\t0\n"
    )
}

#[test]
fn natpmp_default_route_selects_the_lowest_metric_gateway() -> TestResult {
    let slower = route("eth1", Ipv4Addr::new(192, 168, 1, 1), 300);
    let faster = route("eth0", Ipv4Addr::new(192, 168, 2, 1), 100);
    let table = format!(
        "Iface Destination Gateway Flags RefCnt Use Metric Mask MTU Window IRTT\n{slower}{faster}"
    );
    let gateway = parse_proc_net_route(&table)
        .ok_or_else(|| io::Error::other("expected a usable default gateway"))?;
    assert_eq!(gateway.interface(), "eth0");
    assert_eq!(gateway.address(), Ipv4Addr::new(192, 168, 2, 1));
    Ok(())
}

#[test]
fn natpmp_declines_tunnel_and_carrier_nat_routes() {
    let physical = route("eth0", Ipv4Addr::new(192, 168, 1, 1), 200);
    for tunnel in ["tun0", "wg0", "ppp0"] {
        let preferred = route(tunnel, Ipv4Addr::new(10, 0, 0, 1), 10);
        assert!(
            parse_proc_net_route(&format!("{preferred}{physical}")).is_none(),
            "{tunnel}"
        );
    }
    for address in [
        Ipv4Addr::new(100, 64, 0, 0),
        Ipv4Addr::new(100, 127, 255, 255),
    ] {
        let preferred = route("eth1", address, 10);
        assert!(
            parse_proc_net_route(&format!("{preferred}{physical}")).is_none(),
            "{address}"
        );
    }
    assert!(parse_proc_net_route(&route("eth0", Ipv4Addr::new(100, 128, 0, 1), 10)).is_some());
}
