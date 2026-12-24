use std::collections::BTreeMap;
use std::error::Error;
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::time::Duration;

use http::HeaderMap;
use http::header::{AUTHORIZATION, COOKIE, REFERER};

use super::dns::{answered, check_socket_addr, filter_addresses, resolve, tag_dns_error};
use super::proxy::ProxyConfig;
use super::ssrf::{AllowedUrl, MAX_REDIRECTS, SsrfPolicy, sanitize_fetch_headers};
use crate::error::EngineError;
use crate::seams::{EnvMode, PrivacyProfile};
use crate::spawner::DnsProcPool;

type TestResult = Result<(), Box<dyn Error>>;

fn fixed(entries: &[(&str, &str)]) -> EnvMode {
    EnvMode::Fixed(
        entries
            .iter()
            .map(|&(key, value)| (OsString::from(key), OsString::from(value)))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn runtime() -> io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .max_blocking_threads(5)
        .build()
}

#[test]
fn direct_dial_filter_and_pool_resolution_keep_enabled_families() -> TestResult {
    let v4: SocketAddr = "192.0.2.5:6881".parse()?;
    let v6: SocketAddr = "[2001:db8::5]:6881".parse()?;
    assert_eq!(filter_addresses([v6, v4], false)?, [v4]);
    assert_eq!(filter_addresses([v6, v4], true)?, [v6, v4]);
    assert!(matches!(
        check_socket_addr(v6, false),
        Err(EngineError::PrivacyBlocked(_))
    ));
    assert!(
        matches!(filter_addresses([], true), Err(EngineError::Io(e)) if e.kind() == ErrorKind::NotFound)
    );

    runtime()?.block_on(async {
        let mut pool = DnsProcPool::new(4);
        // Literals exercise the blocking lookup path without DNS traffic.
        assert_eq!(resolve(&mut pool, "192.0.2.5", 6881, false).await?, [v4]);
        assert_eq!(resolve(&mut pool, "2001:db8::5", 6881, true).await?, [v6]);
        assert!(matches!(
            resolve(&mut pool, "2001:db8::5", 6881, false).await,
            Err(EngineError::Io(e)) if e.kind() == ErrorKind::AddrNotAvailable
        ));
        Ok(())
    })
}

#[test]
fn address_policy_distinguishes_private_reserved_and_rpc_targets() -> TestResult {
    let strict = PrivacyProfile::VpnStrict;
    let env = fixed(&[]);
    let defaults = SsrfPolicy::new(strict, None, false, 9091, &env)?;
    let private = SsrfPolicy::new(strict, Some(true), false, 9091, &env)?;
    let compat = SsrfPolicy::new(PrivacyProfile::UpstreamCompat, None, false, 9091, &env)?;
    let any = SsrfPolicy::new(strict, None, true, 9091, &env)?;
    for address in [
        "169.254.1.1:80",
        "[::ffff:169.254.1.1]:80",
        "[fe80::1]:80",
        "224.0.0.1:80",
        "[ff02::1]:80",
        "127.0.0.1:9091",
        "[::1]:9091",
        "[::ffff:127.0.0.1]:9091",
    ] {
        let address = address.parse()?;
        for policy in [&defaults, &private, &compat] {
            assert!(matches!(
                policy.check_target(address),
                Err(EngineError::PrivacyBlocked(_))
            ));
        }
        any.check_target(address)?;
    }
    for address in [
        "10.1.2.3:80",
        "172.16.0.1:80",
        "192.168.1.1:80",
        "127.0.0.1:80",
        "100.64.0.1:80",
        "[fc00::1]:80",
        "[::1]:80",
    ] {
        let address = address.parse()?;
        assert!(defaults.check_target(address).is_err());
        private.check_target(address)?;
        compat.check_target(address)?;
    }
    for address in ["192.0.2.1:80", "[2606:4700::1]:80"] {
        defaults.check_target(address.parse()?)?;
    }
    assert!(defaults.check_target("[2001:db8::1]:80".parse()?).is_err());
    Ok(())
}

#[test]
fn redirects_keep_cap_and_credentials_policy_even_when_ip_checks_are_disabled() -> TestResult {
    let env = fixed(&[(
        "TR_ALLOWED_REDIRECT_ORIGINS",
        "http://approved.test, http://another.test:8080",
    )]);
    let strict = PrivacyProfile::VpnStrict;
    let normal = SsrfPolicy::new(strict, None, false, 9091, &env)?;
    let any = SsrfPolicy::new(strict, None, true, 9091, &env)?;
    let start = AllowedUrl::parse("https://start.test/file")?;
    let approved = AllowedUrl::parse("http://APPROVED.test:80/file")?;
    let unapproved = AllowedUrl::parse("http://other.test/file")?;
    let different_port = AllowedUrl::parse("http://approved.test:8080/file")?;
    for policy in [&normal, &any] {
        policy.check_redirect(&start, &approved, MAX_REDIRECTS - 1)?;
        assert!(
            policy
                .check_redirect(&start, &approved, MAX_REDIRECTS)
                .is_err()
        );
        assert!(policy.check_redirect(&start, &unapproved, 0).is_err());
        assert!(policy.check_redirect(&start, &different_port, 0).is_err());
    }
    let ip = "192.168.1.2:80".parse()?;
    normal.check_redirect_target(&approved, ip)?;
    assert!(normal.check_redirect_target(&unapproved, ip).is_err());
    assert!(
        normal
            .check_redirect_target(&approved, "127.0.0.1:9091".parse()?)
            .is_err()
    );

    let mut headers = HeaderMap::new();
    headers.insert(COOKIE, "stage=initial".parse()?);
    headers.insert(AUTHORIZATION, "Basic fixture".parse()?);
    headers.insert(REFERER, "https://initial.test".parse()?);
    sanitize_fetch_headers(&mut headers, false);
    assert!(!headers.contains_key(REFERER));
    assert!(headers.contains_key(COOKIE));
    assert!(headers.contains_key(AUTHORIZATION));
    sanitize_fetch_headers(&mut headers, true);
    assert!(headers.is_empty());
    Ok(())
}

#[test]
fn fetch_urls_require_supported_scheme_and_valid_authority() -> TestResult {
    for invalid in [
        "ftp://example.test/",
        "https:///path",
        "http://example.test:80x/",
        "http://example.test:0/",
        "https://bad host.test/",
    ] {
        assert!(matches!(
            AllowedUrl::parse(invalid),
            Err(EngineError::InvalidUrl(_))
        ));
    }
    let url = AllowedUrl::parse("https://[2001:db8::1]:444/metadata?q=1")?;
    assert_eq!(
        url.literal_socket_addr(),
        Some("[2001:db8::1]:444".parse()?)
    );
    assert_eq!(url.as_url().query, "q=1");
    Ok(())
}

#[test]
fn proxy_schemes_and_environment_are_fail_closed() -> TestResult {
    for scheme in ["socks4", "socks4a", "socks5"] {
        assert!(matches!(
            ProxyConfig::parse(&format!("{scheme}://relay.test:1080")),
            Err(EngineError::ProxyRejected(_))
        ));
    }
    for variable in ["HTTP_PROXY", "https_proxy", "ALL_PROXY"] {
        let env = fixed(&[(variable, "http://relay.test:8080")]);
        assert!(ProxyConfig::from_settings(Some("socks5h://relay.test:1080"), &env).is_err());
    }
    assert!(ProxyConfig::from_settings(None, &fixed(&[]))?.is_none());
    assert_eq!(
        ProxyConfig::parse("socks5h://relay.test:1080")?.host(),
        "relay.test"
    );
    assert_eq!(ProxyConfig::parse("https://relay.test:443")?.port(), 443);
    Ok(())
}

#[test]
fn socks5h_and_http_connect_use_the_target_hostname() -> TestResult {
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

    runtime()?.block_on(async {
        let proxy = ProxyConfig::parse("socks5h://relay.test:1080")?;
        let (mut client, mut mock) = tokio::io::duplex(256);
        let dial = async move { proxy.handshake(&mut client, "target.test", 443).await };
        let socks = async move {
            let mut greeting = [0; 3];
            mock.read_exact(&mut greeting).await?;
            assert_eq!(greeting, [5, 1, 0]);
            mock.write_all(&[5, 0]).await?;
            let mut request = [0; 18];
            mock.read_exact(&mut request).await?;
            assert_eq!(
                request.as_slice(),
                b"\x05\x01\x00\x03\x0btarget.test\x01\xbb"
            );
            mock.write_all(&[5, 0, 0, 1, 0, 0, 0, 0, 0, 0]).await
        };
        let (dial, socks) =
            tokio::time::timeout(Duration::from_secs(2), async { tokio::join!(dial, socks) })
                .await?;
        dial?;
        socks?;

        let proxy = ProxyConfig::parse("http://relay.test:8080")?;
        let (mut client, mock) = tokio::io::duplex(256);
        let dial = async move { proxy.handshake(&mut client, "target.test", 443).await };
        let http = async move {
            let mut mock = BufReader::new(mock);
            let mut line = String::new();
            mock.read_line(&mut line).await?;
            assert_eq!(line, "CONNECT target.test:443 HTTP/1.1\r\n");
            loop {
                line.clear();
                if mock.read_line(&mut line).await? == 0 {
                    return Err(ErrorKind::UnexpectedEof.into());
                }
                if line == "\r\n" {
                    break;
                }
            }
            mock.get_mut()
                .write_all(b"HTTP/1.1 200 Connected\r\n\r\n")
                .await
        };
        let (dial, http) =
            tokio::time::timeout(Duration::from_secs(2), async { tokio::join!(dial, http) })
                .await?;
        dial?;
        http?;
        Ok(())
    })
}

#[test]
fn rejected_proxy_handshake_returns_the_failure() -> TestResult {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    runtime()?.block_on(async {
        let proxy = ProxyConfig::parse("socks5h://relay.test:1080")?;
        let (mut client, mut mock) = tokio::io::duplex(32);
        let dial = async move { proxy.handshake(&mut client, "unresolved.test", 443).await };
        let reject = async move {
            let mut greeting = [0; 3];
            mock.read_exact(&mut greeting).await?;
            mock.write_all(&[5, 0xff]).await?;
            let mut stray = Vec::new();
            mock.read_to_end(&mut stray).await?;
            assert!(stray.is_empty());
            Ok::<(), io::Error>(())
        };
        let (dial, reject) =
            tokio::time::timeout(Duration::from_secs(2), async { tokio::join!(dial, reject) })
                .await?;
        reject?;
        assert!(matches!(dial, Err(EngineError::ProxyRejected(_))));
        Ok(())
    })
}

#[test]
fn only_a_failed_lookup_is_an_unanswered_one() {
    let failed = |error: io::Error| !answered::<()>(&Err(error.into()));
    for kind in [ErrorKind::NotFound, ErrorKind::AddrNotAvailable] {
        assert!(!failed(kind.into()), "filtered {kind}");
        assert!(failed(tag_dns_error(kind.into())), "lookup {kind}");
    }
    assert!(failed(ErrorKind::WouldBlock.into()));
    assert!(failed(ErrorKind::BrokenPipe.into()));
}
