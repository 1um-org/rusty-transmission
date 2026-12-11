#![forbid(unsafe_code)]

use std::error::Error;
use std::net::{IpAddr, Ipv4Addr};
use std::time::Instant;

use bytes::BytesMut;
use http::HeaderMap;
use http::header::{AUTHORIZATION, COOKIE, REFERER};
use tr_codec::InfoHash;
use tr_codec::wire::UT_METADATA_ID;
use tr_codec::wire::bt_msg::{BtMsg, encode};
use tr_codec::wire::handshake_frame::BtHandshakeFlags;
use tr_codec::wire::pex::UtPex;
use tr_codec::wire::tracker_dht::UdpEvent;
use tr_engine::discovery::tracker_http::{AnnounceRequest, announce_url};
use tr_engine::discovery::tracker_udp::UdpOptions;
use tr_engine::discovery::{DiscoveryPolicy, DiscoveryToggles};
use tr_engine::net::bind::BindAddresses;
use tr_engine::net::ip_cache::{IP_CHECK_V4_URL, IpCache};
use tr_engine::net::proxy::{ProxyConfig, ProxyScheme};
use tr_engine::net::ssrf::{AllowedUrl, MAX_REDIRECTS, SsrfPolicy, sanitize_fetch_headers};
use tr_engine::net::{FamilyPolicy, IpFamily};
use tr_engine::peer::PeerConnectionId;
use tr_engine::peer::wire::inbound::{Inbound, InboundFrame};
use tr_engine::peer::wire::outbound::{Outbound, QueueStatus};
use tr_engine::peer::wire::{PeerWire, UploadCredit, WireOptions};
use tr_engine::{EngineError, EnvMode, PrivacyProfile};

#[path = "privacy_profiles/session.rs"]
mod session;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;

#[test]
fn ip_cache_and_discovery_defaults_fail_closed_in_strict_mode() -> TestResult {
    let requested = DiscoveryToggles::defaults_for(COMPAT);
    assert!(requested.dht && requested.lpd && requested.portmap && requested.cookies);
    let plain = BindAddresses::parse("", "", COMPAT)?;
    let mut compat_cache = IpCache::new(COMPAT, plain);
    assert_eq!(compat_cache.query_url(IpFamily::V4)?, IP_CHECK_V4_URL);
    assert!(compat_cache.begin_query(IpFamily::V4, 0)?.is_none());
    let compat = DiscoveryPolicy::new(COMPAT, plain, requested);
    assert_eq!(compat.enabled(), requested);
    assert!(!compat.settings_locked());
    let strict_bind = BindAddresses::parse("", "", STRICT)?;
    let mut strict_cache = IpCache::new(STRICT, strict_bind);
    assert!(matches!(
        strict_cache.begin_query(IpFamily::V4, 0),
        Err(EngineError::PrivacyBlocked(_))
    ));
    assert!(matches!(
        strict_cache.set_global_addr(IpAddr::V4(Ipv4Addr::LOCALHOST)),
        Err(EngineError::PrivacyBlocked(_))
    ));
    let strict = DiscoveryPolicy::new(STRICT, strict_bind, requested);
    assert_eq!(strict.enabled(), DiscoveryToggles::defaults_for(STRICT));
    assert!(strict.settings_locked());
    assert_eq!(strict.blocklist_url("https://blocklists.example/list"), "");
    let explicit = DiscoveryPolicy::new(
        STRICT,
        BindAddresses::parse("127.0.0.1", "", STRICT)?,
        requested,
    );
    assert!(explicit.allows_dht(false, IpFamily::V4));
    assert!(explicit.allows_lpd(false, IpFamily::V4));
    assert!(explicit.allows_portmap(IpFamily::V4));
    assert!(!explicit.enabled().cookies);
    Ok(())
}

#[test]
fn announce_parameters_and_udp_proxy_policy_follow_the_profile() -> TestResult {
    let request = AnnounceRequest {
        info_hash: InfoHash::from_bytes([1; 20]),
        peer_id: [2; 20],
        port: 51413,
        uploaded: 0,
        downloaded: 0,
        left: 4,
        corrupt: 0,
        key: 7,
        num_want: 20,
        event: UdpEvent::Started,
        partial_seed: false,
        require_crypto: true,
        tracker_id: None,
        ipv4: Some("198.51.100.1".parse()?),
        ipv6: Some("2001:db8::1".parse()?),
    };
    for (profile, passes) in [(COMPAT, true), (STRICT, false)] {
        let url = announce_url("https://tracker.example/announce", &request, profile)?;
        assert_eq!(url.contains("&ipv4="), passes);
        assert_eq!(url.contains("&ipv6="), passes);
        let options = UdpOptions {
            family: FamilyPolicy::V4Only,
            profile,
            proxied: true,
            now: Instant::now(),
        };
        assert_eq!(options.check_privacy().is_ok(), passes);
        assert!(
            (UdpOptions {
                proxied: false,
                ..options
            })
            .check_privacy()
            .is_ok()
        );
    }
    Ok(())
}

#[test]
fn private_torrents_suppress_dht_metadata_and_peer_exchange_in_both_profiles() -> TestResult {
    let options = WireOptions {
        dht_enabled: true,
        pex_enabled: true,
    };
    for profile in [COMPAT, STRICT] {
        let policy = DiscoveryPolicy::new(
            profile,
            BindAddresses::parse("127.0.0.1", "", profile)?,
            DiscoveryToggles::defaults_for(COMPAT),
        );
        assert!(policy.allows_dht(false, IpFamily::V4));
        assert!(policy.allows_lpd(false, IpFamily::V4));
        assert!(!policy.allows_dht(true, IpFamily::V4));
        assert!(!policy.allows_dht_port(true, IpFamily::V4));
        assert!(!policy.allows_lpd(true, IpFamily::V4));
        assert!(!policy.allows_pex(true, IpFamily::V4));
        assert!(!policy.allows_metadata(true));

        let flags = BtHandshakeFlags::for_dht(true);
        let mut wire = PeerWire::new(true, flags, 0);
        wire.remote_extensions.ut_metadata = Some(UT_METADATA_ID);
        wire.remote_extensions.ut_pex = Some(3);
        let mut queue = Outbound::new(PeerConnectionId(1));
        assert_eq!(
            queue.enqueue(
                &wire,
                &mut UploadCredit::default(),
                options,
                BtMsg::DhtPort(51413)
            )?,
            QueueStatus::Suppressed
        );
        assert!(wire.encode_pex(&UtPex::default(), options).is_none());
        let mut inbound = Inbound::new(Some(1));
        for message in [
            BtMsg::DhtPort(51413),
            BtMsg::Ltep {
                ext_id: UT_METADATA_ID,
                payload: b"fixture",
            },
        ] {
            let mut frame = Vec::new();
            encode(&message, &mut frame)?;
            let mut input = BytesMut::from(frame.as_slice());
            assert_eq!(
                inbound.receive(&mut wire, &mut input, options, 0)?,
                InboundFrame::Ignored
            );
            assert!(input.is_empty());
        }
        let mut frame = Vec::new();
        encode(
            &BtMsg::Ltep {
                ext_id: UT_METADATA_ID,
                payload: b"fixture",
            },
            &mut frame,
        )?;
        let mut public = PeerWire::new(false, flags, 0);
        let mut input = BytesMut::from(frame.as_slice());
        assert!(
            inbound
                .receive(&mut public, &mut input, options, 0)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn explicit_binds_and_proxies_validate_without_address_probes() -> TestResult {
    let compat = BindAddresses::parse("", "", COMPAT)?;
    let strict = BindAddresses::parse("", "", STRICT)?;
    assert_eq!(compat.family_policy(), FamilyPolicy::DualStack);
    assert_eq!(strict.family_policy(), FamilyPolicy::V4Only);
    assert!(strict.addr(IpFamily::V6, 1).is_none());
    assert!(strict.family_policy().require(IpFamily::V6).is_err());
    assert!(BindAddresses::parse("invalid", "", STRICT).is_err());
    assert!(BindAddresses::parse("127.0.0.1", "::ffff:127.0.0.1", STRICT).is_err());
    let proxy = ProxyConfig::parse("socks5h://127.0.0.1:1080")?;
    assert_eq!(proxy.scheme(), ProxyScheme::Socks5h);
    assert!(ProxyConfig::parse("socks5://127.0.0.1:1080").is_err());
    let env = EnvMode::Fixed([("HTTP_PROXY".into(), "http://127.0.0.1:1080".into())].into());
    assert!(matches!(
        ProxyConfig::from_settings(None, &env),
        Err(EngineError::ProxyRejected(_))
    ));
    assert!(matches!(
        ProxyConfig::from_settings(Some("socks5h://127.0.0.1:1080"), &env),
        Err(EngineError::ProxyRejected(_))
    ));
    Ok(())
}

#[test]
fn redirect_limits_downgrade_and_header_policy_remain_effective() -> TestResult {
    let from = AllowedUrl::parse("https://fixture.example/start")?;
    let to = AllowedUrl::parse("https://fixture.example/next")?;
    let downgrade = AllowedUrl::parse("http://fixture.example/next")?;
    let env = EnvMode::Fixed(Default::default());
    assert_eq!(MAX_REDIRECTS, 10);
    for profile in [COMPAT, STRICT] {
        let policy = SsrfPolicy::new(profile, None, false, 9091, &env)?;
        assert_eq!(
            policy.check_target("127.0.0.1:8080".parse()?).is_ok(),
            profile == COMPAT
        );
        assert!(policy.check_target("127.0.0.1:9091".parse()?).is_err());
        assert!(policy.check_redirect(&from, &to, MAX_REDIRECTS - 1).is_ok());
        assert!(policy.check_redirect(&from, &to, MAX_REDIRECTS).is_err());
        assert!(policy.check_redirect(&from, &downgrade, 0).is_err());
        let any = SsrfPolicy::new(profile, None, true, 9091, &env)?;
        assert!(any.check_redirect(&from, &downgrade, 0).is_err());
        let env = EnvMode::Fixed(
            [(
                "TR_ALLOWED_REDIRECT_ORIGINS".into(),
                "http://fixture.example".into(),
            )]
            .into(),
        );
        let allowed = SsrfPolicy::new(profile, None, false, 9091, &env)?;
        assert!(allowed.check_redirect(&from, &downgrade, 0).is_ok());
    }
    let mut headers = HeaderMap::new();
    headers.insert(COOKIE, "fixture=yes".parse()?);
    headers.insert(AUTHORIZATION, "Basic fixture".parse()?);
    headers.insert(REFERER, "https://fixture.example/".parse()?);
    sanitize_fetch_headers(&mut headers, false);
    assert!(headers.contains_key(COOKIE));
    assert!(headers.contains_key(AUTHORIZATION));
    assert!(!headers.contains_key(REFERER));
    sanitize_fetch_headers(&mut headers, true);
    assert!(headers.is_empty());
    Ok(())
}

#[test]
fn vpn_netns_allows_unbound_dht_only_when_requested() -> TestResult {
    const NETNS: PrivacyProfile = PrivacyProfile::VpnNetns;
    let requested = DiscoveryToggles::defaults_for(COMPAT);
    let unbound = BindAddresses::parse("", "", NETNS)?;
    let netns = DiscoveryPolicy::new(NETNS, unbound, requested);
    assert!(netns.allows_dht(false, IpFamily::V4) && !netns.allows_dht(true, IpFamily::V4));
    assert!(!netns.allows_lpd(false, IpFamily::V4) && !netns.allows_portmap(IpFamily::V4));
    assert!(!netns.enabled().cookies && netns.settings_locked());
    assert!(!netns.allows_tracker_ip(IpFamily::V4));
    let declined = DiscoveryToggles {
        dht: false,
        ..requested
    };
    let off = DiscoveryPolicy::new(NETNS, unbound, declined);
    assert!(!off.enabled().dht && !off.allows_dht(false, IpFamily::V4));
    let strict = DiscoveryPolicy::new(STRICT, BindAddresses::parse("", "", STRICT)?, requested);
    assert!(!strict.allows_dht(false, IpFamily::V4));
    Ok(())
}
