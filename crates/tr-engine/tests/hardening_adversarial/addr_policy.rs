use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use tr_engine::discovery::blocklist::Blocklist;
use tr_engine::net::bind::BindAddresses;
use tr_engine::net::ssrf::SsrfPolicy;
use tr_engine::net::{FamilyPolicy, IpFamily};
use tr_engine::peer::PeerAddr;
use tr_engine::peer::PeerSource;
use tr_engine::peer::mgr::{PeerManager, validate_peer_addr};
use tr_engine::seams::EnvMode;
use tr_engine::torrent::TorrentId;
use tr_engine::{EngineError, PrivacyProfile};

use super::TestResult;

const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;
const RANGES: &str = "0.0.0.0/8\n240.0.0.0/4\n255.255.255.255/32\nfc00::/7\n2001:db8::/32\n";

fn v4(a: u8, b: u8, c: u8, d: u8) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(a, b, c, d))
}

fn mapped(a: u8, b: u8, c: u8, d: u8) -> IpAddr {
    IpAddr::V6(Ipv4Addr::new(a, b, c, d).to_ipv6_mapped())
}

fn v6(text: &str) -> Result<IpAddr, std::net::AddrParseError> {
    text.parse::<Ipv6Addr>().map(IpAddr::V6)
}

#[test]
fn vpn_strict_ipv6_only_bind_yields_v6_only_family_policy() -> TestResult {
    let binds = BindAddresses::parse("", "fd00::1", STRICT)?;
    assert!(!binds.ipv4_enabled && binds.effective_ipv4().is_none());
    assert_eq!(binds.family_policy(), FamilyPolicy::V6Only);
    assert!(binds.addr(IpFamily::V4, 6881).is_none());
    assert_eq!(
        binds.addr(IpFamily::V6, 6881),
        Some(SocketAddr::new(v6("fd00::1")?, 6881))
    );
    // A v4-mapped bind is not a genuine IPv6 interface.
    assert!(BindAddresses::parse("", "::ffff:10.0.0.1", STRICT).is_err());

    let bl = Blocklist::new(false);
    let policy = binds.family_policy();
    assert!(validate_peer_addr(SocketAddr::new(v4(8, 8, 8, 8), 6881), policy, &bl).is_err());
    assert!(validate_peer_addr(SocketAddr::new(v6("2606:4700::1")?, 6881), policy, &bl).is_ok());
    let mut mgr = PeerManager::new(10, policy);
    mgr.register_torrent(TorrentId(1), None);
    let v4_candidate = SocketAddr::new(v4(8, 8, 4, 4), 6881);
    let v6_candidate = SocketAddr::new(v6("2606:4700::2")?, 6881);
    assert!(
        mgr.add_candidate(TorrentId(1), v4_candidate, PeerSource::Pex, &bl)
            .is_err()
    );
    assert!(mgr.add_candidate(TorrentId(1), v6_candidate, PeerSource::Pex, &bl)?);
    Ok(())
}

#[test]
fn blocklist_rejects_special_use_and_mapped_ranges() -> TestResult {
    let mut bl = Blocklist::new(true);
    // 255.255.255.255/32 merges into 240.0.0.0/4.
    assert_eq!(bl.reload(RANGES.as_bytes())?, 4);
    let blocked = [
        v4(0, 1, 2, 3),
        v4(240, 0, 0, 1),
        v4(255, 255, 255, 255),
        mapped(0, 1, 2, 3),
        mapped(240, 9, 9, 9),
        mapped(255, 255, 255, 255),
        v6("fc00::1")?,
        v6("fdff::1")?,
        v6("2001:db8::1")?,
        v6("2001:db8:ffff::1")?,
    ];
    for ip in blocked {
        assert!(bl.is_blocked(ip), "{ip} must be blocked");
        let addr = SocketAddr::new(ip, 6881);
        let policy = FamilyPolicy::DualStack;
        assert!(validate_peer_addr(addr, policy, &bl).is_err(), "{ip}");
    }
    for ip in [
        v4(8, 8, 8, 8),
        mapped(8, 8, 8, 8),
        v6("2606:4700::1")?,
        v6("fe00::1")?,
    ] {
        assert!(!bl.is_blocked(ip), "{ip} must stay reachable");
    }
    // Disabled blocklists never block.
    bl.set_enabled(false);
    assert!(!bl.is_blocked(v4(240, 0, 0, 1)));
    // Mapped peers are refused structurally even without a blocklist.
    for ip in [mapped(8, 8, 8, 8), mapped(1, 1, 1, 1)] {
        assert!(PeerAddr::new(SocketAddr::new(ip, 6881)).is_err());
    }
    assert!(PeerAddr::new(SocketAddr::new(v4(255, 255, 255, 255), 6881)).is_err());
    assert!(PeerAddr::new(SocketAddr::new(v4(0, 0, 0, 0), 6881)).is_err());
    Ok(())
}

#[test]
fn strict_ssrf_policy_rejects_non_routable_and_mapped_targets() -> TestResult {
    let env = EnvMode::Fixed(Default::default());
    let policy = SsrfPolicy::new(STRICT, None, false, 9091, &env)?;
    let rejected = [
        v4(0, 0, 0, 0),
        v4(0, 1, 2, 3),
        v4(240, 0, 0, 1),
        v4(255, 255, 255, 255),
        v4(127, 0, 0, 1),
        v4(10, 1, 2, 3),
        mapped(0, 0, 0, 0),
        mapped(0, 1, 2, 3),
        mapped(240, 0, 0, 1),
        mapped(255, 255, 255, 255),
        mapped(127, 0, 0, 1),
        mapped(10, 1, 2, 3),
        mapped(169, 254, 169, 254),
        v6("fc00::1")?,
        v6("fd12:3456::1")?,
        v6("::")?,
        v6("::1")?,
        v6("fe80::1")?,
        v6("2001:db8::1")?,
        v6("2001:db8::7")?,
    ];
    for ip in rejected {
        let result = policy.check_target(SocketAddr::new(ip, 80));
        assert!(
            matches!(result, Err(EngineError::PrivacyBlocked(_))),
            "{ip}"
        );
    }
    assert!(
        policy
            .check_target(SocketAddr::new(v4(93, 184, 216, 34), 80))
            .is_ok()
    );
    assert!(
        policy
            .check_target(SocketAddr::new(mapped(93, 184, 216, 34), 80))
            .is_ok()
    );
    Ok(())
}

#[test]
fn documentation_prefix_is_rejected_by_peer_blocklist() -> TestResult {
    let mut bl = Blocklist::new(true);
    bl.reload(b"2001:db8::/32\n")?;
    let doc = SocketAddr::new(v6("2001:db8::7")?, 443);
    assert!(validate_peer_addr(doc, FamilyPolicy::V6Only, &bl).is_err());
    let outside = SocketAddr::new(v6("2001:db9::7")?, 443);
    assert!(validate_peer_addr(outside, FamilyPolicy::V6Only, &bl).is_ok());
    Ok(())
}
