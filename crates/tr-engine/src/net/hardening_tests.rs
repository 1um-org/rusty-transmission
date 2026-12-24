use std::error::Error;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use http::HeaderMap;
use nix::errno::Errno;

use super::bind::{BindAddresses, tolerate_unsupported_family};
use super::http_client::HttpClient;
use super::ip_cache::IpCache;
use super::proxy::ProxyConfig;
use super::ssrf::{AllowedUrl, SsrfPolicy};
use super::{FamilyPolicy, IpFamily};
use crate::error::EngineError;
use crate::seams::{EnvMode, PrivacyProfile};
use crate::spawner::DnsProcPool;

type TestResult = Result<(), Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;

fn empty_env() -> EnvMode {
    EnvMode::Fixed(Default::default())
}

fn blocked<T>(result: Result<T, EngineError>) -> bool {
    matches!(result, Err(EngineError::PrivacyBlocked(_)))
}

#[test]
fn bind_families_ipv4_only_ipv6_only_and_strict_v6_only() -> TestResult {
    let v4_only = BindAddresses::parse("127.0.0.1", "", STRICT)?;
    assert_eq!(v4_only.family_policy(), FamilyPolicy::V4Only);
    assert!(v4_only.effective_ipv4().is_some() && v4_only.ipv6.is_none());
    assert!(v4_only.addr(IpFamily::V6, 1).is_none());

    let v6_only = BindAddresses::parse("", "::1", STRICT)?;
    assert_eq!(v6_only.family_policy(), FamilyPolicy::V6Only);
    assert!(!v6_only.ipv4_enabled && v6_only.effective_ipv4().is_none());
    assert!(v6_only.addr(IpFamily::V4, 1).is_none());
    assert_eq!(
        v6_only.addr(IpFamily::V6, 7),
        Some(SocketAddr::from(("::1".parse::<std::net::Ipv6Addr>()?, 7)))
    );
    assert!(v6_only.has_explicit_interface());
    assert!(!FamilyPolicy::V6Only.allows(IpFamily::V4));

    let compat = BindAddresses::parse("", "::1", COMPAT)?;
    assert_eq!(compat.family_policy(), FamilyPolicy::DualStack);
    Ok(())
}

#[test]
fn unsupported_family_is_tolerated_only_for_implicit_sockets_with_a_bound_peer() {
    let fail = |errno: Errno| -> Result<u8, EngineError> {
        Err(io::Error::from_raw_os_error(errno as i32).into())
    };
    for errno in [Errno::EAFNOSUPPORT, Errno::EPROTONOSUPPORT] {
        assert!(matches!(
            tolerate_unsupported_family(fail(errno), false, true),
            Ok(None)
        ));
        assert!(tolerate_unsupported_family(fail(errno), true, true).is_err());
        assert!(tolerate_unsupported_family(fail(errno), false, false).is_err());
    }
    assert!(tolerate_unsupported_family(fail(Errno::EADDRINUSE), false, true).is_err());
    assert!(matches!(
        tolerate_unsupported_family(Ok::<_, EngineError>(3u8), false, true),
        Ok(Some(3))
    ));
}

#[test]
fn ssrf_rejects_reserved_ranges_and_classifies_private_ones() -> TestResult {
    let env = empty_env();
    let defaults = SsrfPolicy::new(STRICT, None, false, 9091, &env)?;
    let private = SsrfPolicy::new(STRICT, Some(true), false, 9091, &env)?;
    for target in [
        "0.1.2.3:80",
        "240.0.0.1:80",
        "255.255.255.255:80",
        "[::ffff:0.1.2.3]:80",
        "[::ffff:240.0.0.1]:80",
        "[::ffff:255.255.255.255]:80",
    ] {
        let target: SocketAddr = target.parse()?;
        assert!(blocked(defaults.check_target(target)), "{target}");
        assert!(blocked(private.check_target(target)), "{target}");
    }
    let mapped_private: SocketAddr = "[::ffff:10.0.0.1]:80".parse()?;
    assert!(defaults.check_target(mapped_private).is_err());
    private.check_target(mapped_private)?;
    let unique_local: SocketAddr = "[fc00::1]:80".parse()?;
    assert!(defaults.check_target(unique_local).is_err());
    private.check_target(unique_local)?;
    Ok(())
}

#[test]
fn ip_cache_refuses_reserved_and_mapped_addresses() -> TestResult {
    let mut cache = IpCache::new(COMPAT, BindAddresses::parse("", "", COMPAT)?);
    for address in [
        "0.1.2.3",
        "240.0.0.1",
        "255.255.255.255",
        "::ffff:10.0.0.1",
        "::ffff:240.0.0.1",
        "fc00::1",
        "fd12::1",
        "2001:db8::1",
    ] {
        assert!(
            !cache.set_global_addr(address.parse::<IpAddr>()?)?,
            "{address}"
        );
    }
    assert!(cache.global_addr(IpFamily::V4)?.is_none());
    assert!(cache.global_addr(IpFamily::V6)?.is_none());
    assert!(cache.set_global_addr("::ffff:8.8.8.8".parse()?)?);
    assert_eq!(cache.global_addr(IpFamily::V4)?, Some("8.8.8.8".parse()?));
    Ok(())
}

#[test]
fn configured_proxy_literals_bypass_ssrf_but_targets_stay_checked() -> TestResult {
    let policy = SsrfPolicy::new(STRICT, None, false, 9091, &empty_env())?;
    assert!(blocked(policy.check_target("169.254.169.254:80".parse()?)));
    assert!(blocked(policy.check_target("127.0.0.1:80".parse()?)));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(2)
        .build()?;
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();
        let serve = async {
            let (mut stream, _) = listener.accept().await?;
            let mut buf = [0u8; 512];
            let _ = tokio::io::AsyncReadExt::read(&mut stream, &mut buf).await?;
            tokio::io::AsyncWriteExt::write_all(&mut stream, b"HTTP/1.1 502 Bad\r\n\r\n").await
        };
        let proxy = ProxyConfig::parse(&format!("http://127.0.0.1:{port}"))?;
        let client = HttpClient {
            tls: None,
            proxy: Some(&proxy),
            policy: &policy,
            bind: None,
            ipv6_enabled: false,
            timeout: Duration::from_secs(2),
        };
        let url = AllowedUrl::parse("http://example.test/")?;
        let mut pool = DnsProcPool::new(2);
        let joined = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(serve, client.get(&mut pool, &url, HeaderMap::new(), false))
        })
        .await?;
        let (served, result) = joined;
        served?;
        assert!(result.is_err() && !blocked(result));
        Ok(())
    })
}

#[test]
fn connect_any_falls_back_when_first_address_refuses() -> TestResult {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let budget = Duration::from_secs(3);
    runtime.block_on(async {
        let dead = {
            let tmp = std::net::TcpListener::bind("127.0.0.1:0")?;
            tmp.local_addr()?
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let live = listener.local_addr()?;
        let stream = super::http_client::connect_any(vec![dead, live], None, budget).await?;
        assert_eq!(stream.peer_addr()?, live);
        assert!(
            super::http_client::connect_any(vec![dead], None, budget)
                .await
                .is_err()
        );
        assert!(
            super::http_client::connect_any(vec![], None, budget)
                .await
                .is_err()
        );
        Ok(())
    })
}

#[test]
fn ssrf_blocks_nat64_6to4_and_ipv4_compat_embedded_targets() -> TestResult {
    let env = empty_env();
    let strict = SsrfPolicy::new(STRICT, None, false, 9091, &env)?;
    let compat = SsrfPolicy::new(COMPAT, None, false, 9091, &env)?;
    let any = SsrfPolicy::new(STRICT, None, true, 9091, &env)?;
    let always_blocked = "[64:ff9b::169.254.169.254]:80|[64:ff9b:1::1]:80|\
        [64:ff9b:1::169.254.169.254]:80|[64:ff9b:1:1::1]:80|[64:ff9b:1:a9fe:a9fe::1]:80|\
        [64:ff9b:1:7f00:1::1]:9091|[2002:a9fe:a9fe::1]:80|[::169.254.169.254]:80|\
        [64:ff9b::127.0.0.1]:9091|[2002:7f00:0001::1]:9091|[::127.0.0.1]:9091";
    for raw in always_blocked.split('|') {
        let addr = raw.parse()?;
        assert!(blocked(strict.check_target(addr)), "strict: {raw}");
        assert!(blocked(compat.check_target(addr)), "compat: {raw}");
        any.check_target(addr)?;
    }
    let origin = "http://[64:ff9b:1:a9fe:a9fe::1]:80";
    let ex_env = EnvMode::Fixed([("TR_ALLOWED_REDIRECT_ORIGINS".into(), origin.into())].into());
    let ex = SsrfPolicy::new(COMPAT, None, false, 9091, &ex_env)?;
    let nat64 = AllowedUrl::parse(&format!("{origin}/x"))?;
    let nat64_addr = "[64:ff9b:1:a9fe:a9fe::1]:80".parse()?;
    assert!(blocked(ex.check_redirect_target(&nat64, nat64_addr)));
    let strict_only = "[64:ff9b::127.0.0.1]:80|[64:ff9b::10.0.0.1]:80|\
        [64:ff9b:1::93.184.216.34]:80|[2002:7f00:0001::1]:80|[2002:0a00:0001::1]:80|\
        [::127.0.0.1]:80|[::10.0.0.1]:80";
    for raw in strict_only.split('|') {
        let addr = raw.parse()?;
        assert!(blocked(strict.check_target(addr)), "strict: {raw}");
        compat.check_target(addr)?;
    }
    for raw in ["[64:ff9b::93.184.216.34]:80", "[2002:5db8:d822::1]:80"] {
        let addr = raw.parse()?;
        strict.check_target(addr)?;
        compat.check_target(addr)?;
    }
    Ok(())
}
