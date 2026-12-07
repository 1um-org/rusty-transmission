use std::error::Error;
use std::io;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use http::HeaderMap;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

use super::FamilyPolicy;
use super::bind::BindAddresses;
use super::http_client::HttpClient;
use super::proxy::ProxyConfig;
use super::ssrf::{AllowedUrl, SsrfPolicy};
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

fn base_client(policy: &SsrfPolicy) -> HttpClient<'_> {
    HttpClient {
        tls: None,
        proxy: None,
        policy,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_secs(3),
    }
}

#[test]
fn allowed_url_canonicalizes_ipv4_mapped_ipv6_literals() -> TestResult {
    for (raw, expected) in [
        ("http://[::ffff:127.0.0.1]:9091/", "127.0.0.1:9091"),
        ("http://[::ffff:169.254.169.254]:80/", "169.254.169.254:80"),
        ("http://[::ffff:192.0.2.1]:8080/", "192.0.2.1:8080"),
    ] {
        let url = AllowedUrl::parse(raw)?;
        assert_eq!(url.literal_socket_addr(), Some(expected.parse()?), "{raw}");
    }
    let env = EnvMode::Fixed(
        [(
            "TR_ALLOWED_REDIRECT_ORIGINS".into(),
            "http://127.0.0.1:50123".into(),
        )]
        .into(),
    );
    let policy = SsrfPolicy::new(STRICT, Some(false), false, 9091, &env)?;
    let origin = AllowedUrl::parse("https://source.test/file")?;
    let mapped = AllowedUrl::parse("http://[::ffff:127.0.0.1]:50123/file")?;
    policy.check_redirect(&origin, &mapped, 0)?;
    let addr = mapped.literal_socket_addr().ok_or("expected literal")?;
    policy.check_redirect_target(&mapped, addr)?;
    Ok(())
}

#[test]
fn check_proxy_host_blocks_localhost_imds_and_non_canonical_ipv4() -> TestResult {
    let env = empty_env();
    let strict = SsrfPolicy::new(STRICT, None, false, 9091, &env)?;
    let compat = SsrfPolicy::new(COMPAT, None, false, 9091, &env)?;
    let any = SsrfPolicy::new(STRICT, None, true, 9091, &env)?;
    let restricted = "|metadata|metadata.google.internal|METADATA.GOOGLE.INTERNAL.|\
        sub.metadata.google.internal|metadata.goog|instance-data|instance-data.ec2.internal|\
        metadata.tencentyun.com|127.1|127.0.1|2130706433|0x7f000001|0X7F000001|0x7f.0.0.1|\
        0177.0.0.1|017700000001|0177.1|169.254.43518|2852039166|0xa9fea9fe|0251.0376.0251.0376|\
        0|127.0.0.1.|08.0.0.1|::1.|169.254.169.254|::ffff:169.254.169.254|[::ffff:169.254.169.254]";
    for host in restricted.split('|') {
        assert!(blocked(strict.check_proxy_host(host)), "strict: {host}");
        assert!(blocked(compat.check_proxy_host(host)), "compat: {host}");
        any.check_proxy_host(host)?;
    }
    let private_or_local = "127.0.0.1|::ffff:127.0.0.1|10.0.0.1|::1|localhost|LOCALHOST|\
        localhost.|sub.localhost|a.b.localhost.|localhost.localdomain|sub.localhost.localdomain|\
        ip6-localhost|ip6-loopback";
    for host in private_or_local.split('|') {
        assert!(blocked(strict.check_proxy_host(host)), "strict: {host}");
        compat.check_proxy_host(host)?;
        any.check_proxy_host(host)?;
    }
    for public in [
        "example.com",
        "localhost.example.com",
        "metadata.example.com",
        "123.example.com",
        "deadbeef",
        "192.0.2.1",
        "::ffff:192.0.2.1",
        "2606:4700::1",
    ] {
        strict.check_proxy_host(public)?;
        compat.check_proxy_host(public)?;
    }
    Ok(())
}

#[test]
fn ssrf_blocks_nat64_6to4_and_ipv4_compat_embedded_targets() -> TestResult {
    let env = empty_env();
    let strict = SsrfPolicy::new(STRICT, None, false, 9091, &env)?;
    let compat = SsrfPolicy::new(COMPAT, None, false, 9091, &env)?;
    let any = SsrfPolicy::new(STRICT, None, true, 9091, &env)?;
    for raw in [
        "[64:ff9b::169.254.169.254]:80",
        "[64:ff9b:1::1]:80",
        "[64:ff9b:1::169.254.169.254]:80",
        "[2002:a9fe:a9fe::1]:80",
        "[::169.254.169.254]:80",
        "[64:ff9b::127.0.0.1]:9091",
        "[2002:7f00:0001::1]:9091",
        "[::127.0.0.1]:9091",
    ] {
        let addr = raw.parse()?;
        assert!(blocked(strict.check_target(addr)), "strict: {raw}");
        assert!(blocked(compat.check_target(addr)), "compat: {raw}");
        any.check_target(addr)?;
    }
    for raw in [
        "[64:ff9b::127.0.0.1]:80",
        "[64:ff9b::10.0.0.1]:80",
        "[64:ff9b:1:1::1]:80",
        "[64:ff9b:1::93.184.216.34]:80",
        "[2002:7f00:0001::1]:80",
        "[2002:0a00:0001::1]:80",
        "[::127.0.0.1]:80",
        "[::10.0.0.1]:80",
    ] {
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

#[tokio::test(flavor = "current_thread")]
async fn http_client_proxy_mode_blocks_restricted_hosts_before_dialing() -> TestResult {
    let proxy_listener = TcpListener::bind("127.0.0.1:0").await?;
    let proxy = ProxyConfig::parse(&format!("http://{}", proxy_listener.local_addr()?))?;
    let strict_policy = SsrfPolicy::new(STRICT, None, false, 9091, &empty_env())?;
    let compat_policy = SsrfPolicy::new(COMPAT, None, false, 9091, &empty_env())?;
    let strict_client = HttpClient {
        proxy: Some(&proxy),
        ipv6_enabled: true,
        ..base_client(&strict_policy)
    };
    let compat_client = HttpClient {
        proxy: Some(&proxy),
        ipv6_enabled: true,
        ..base_client(&compat_policy)
    };
    let mut pool = DnsProcPool::new(2);
    for raw in ["http://localhost/", "http://sub.localhost./"] {
        let url = AllowedUrl::parse(raw)?;
        let res = strict_client
            .get(&mut pool, &url, HeaderMap::new(), false)
            .await;
        assert!(blocked(res), "{raw}");
    }
    for raw in [
        "http://metadata.google.internal/computeMetadata/v1/",
        "http://instance-data/",
        "http://127.1/",
        "http://0x7f000001/",
        "http://2130706433/",
        "http://0177.0.0.1/",
        "http://[::ffff:169.254.169.254]/",
    ] {
        let url = AllowedUrl::parse(raw)?;
        let res = compat_client
            .get(&mut pool, &url, HeaderMap::new(), false)
            .await;
        assert!(blocked(res), "{raw}");
    }
    assert!(
        tokio::time::timeout(Duration::from_millis(30), proxy_listener.accept())
            .await
            .is_err()
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn http_client_with_family_enforces_v6_only_and_v4_only() -> TestResult {
    let policy = SsrfPolicy::new(COMPAT, None, false, 9091, &empty_env())?;
    let dual = BindAddresses::parse("127.0.0.1", "::1", STRICT)?;
    let v6_bound = HttpClient {
        bind: Some(dual),
        ..base_client(&policy)
    }
    .with_family(FamilyPolicy::V6Only);
    assert!(v6_bound.ipv6_enabled);
    let b6 = v6_bound.bind.ok_or("missing v6 bind")?;
    assert_eq!(b6.family_policy(), FamilyPolicy::V6Only);
    assert_eq!(b6.ipv6, Some(Ipv6Addr::LOCALHOST));
    assert!(b6.ipv6_explicit && !b6.ipv4_explicit);

    let v4_bound = HttpClient {
        bind: Some(dual),
        ipv6_enabled: true,
        ..base_client(&policy)
    }
    .with_family(FamilyPolicy::V4Only);
    assert!(!v4_bound.ipv6_enabled);
    let b4 = v4_bound.bind.ok_or("missing v4 bind")?;
    assert_eq!(b4.family_policy(), FamilyPolicy::V4Only);
    assert_eq!(b4.effective_ipv4(), Some(Ipv4Addr::LOCALHOST));
    assert!(b4.ipv4_explicit && !b4.ipv6_explicit);

    let v4_listener = TcpListener::bind("127.0.0.1:0").await?;
    let v4_addr = v4_listener.local_addr()?;
    let v6_listener = TcpListener::bind("[::1]:0").await?;
    let v6_addr = v6_listener.local_addr()?;
    let v6_client = base_client(&policy).with_family(FamilyPolicy::V6Only);
    let mut pool = DnsProcPool::new(2);

    for raw in [
        format!("http://{v4_addr}/"),
        format!("http://[::ffff:127.0.0.1]:{}/", v4_addr.port()),
    ] {
        let url = AllowedUrl::parse(&raw)?;
        let res = v6_client
            .get(&mut pool, &url, HeaderMap::new(), false)
            .await;
        assert!(blocked(res), "{raw}");
    }
    let v4_proxy = ProxyConfig::parse(&format!("http://{v4_addr}"))?;
    let proxied = HttpClient {
        proxy: Some(&v4_proxy),
        ..base_client(&policy)
    }
    .with_family(FamilyPolicy::V6Only);
    let ext = AllowedUrl::parse("http://example.test/")?;
    assert!(blocked(
        proxied.get(&mut pool, &ext, HeaderMap::new(), false).await
    ));

    let v4_client = base_client(&policy).with_family(FamilyPolicy::V4Only);
    let v6_url = AllowedUrl::parse(&format!("http://{v6_addr}/ok"))?;
    assert!(blocked(
        v4_client
            .get(&mut pool, &v6_url, HeaderMap::new(), false)
            .await
    ));

    let serve_v6 = async {
        let (stream, _) = v6_listener.accept().await?;
        let mut reader = BufReader::new(stream);
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).await? == 0 || line == "\r\n" {
                break;
            }
        }
        reader
            .get_mut()
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nv6")
            .await?;
        Ok::<(), io::Error>(())
    };
    let (served, resp) = tokio::time::timeout(Duration::from_secs(3), async {
        tokio::join!(
            serve_v6,
            v6_client.get(&mut pool, &v6_url, HeaderMap::new(), false)
        )
    })
    .await?;
    served?;
    assert_eq!(resp?.body().as_slice(), b"v6");
    assert!(
        tokio::time::timeout(Duration::from_millis(30), v4_listener.accept())
            .await
            .is_err()
    );
    Ok(())
}
