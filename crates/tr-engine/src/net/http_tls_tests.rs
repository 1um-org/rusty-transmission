use std::error::Error;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use http::HeaderMap;
use http::header::{AUTHORIZATION, REFERER};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tr_codec::{BoundedBody, CodecError};

use super::http_client::{HttpClient, append_body};
use super::http_fetch::{
    ByteRange, FetchOptions, cookie_header, fetch, parse_cookies_txt, redirect_url,
};
use super::ssrf::{AllowedUrl, MAX_REDIRECTS, SsrfPolicy};
use super::tls::{SharedTlsConfig, load_roots, require_cpu_floor};
use crate::error::EngineError;
use crate::seams::{EnvMode, PrivacyProfile};
use crate::spawner::DnsProcPool;

type TestResult = Result<(), Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;
const TEST_CA: &str = r#"
-----BEGIN CERTIFICATE-----
MIIBnjCCAUOgAwIBAgIUAq7Y4iCY7oGckHAMzeQKmUMnmz0wCgYIKoZIzj0EAwIw
JDEiMCAGA1UEAwwZdHItZW5naW5lIG9mZmxpbmUgdGVzdCBDQTAeFw0yNjEyMDEw
MTE1MjBaFw0zNjExMjgwMTE1MjBaMCQxIjAgBgNVBAMMGXRyLWVuZ2luZSBvZmZs
aW5lIHRlc3QgQ0EwWTATBgcqhkjOPQIBBggqhkjOPQMBBwNCAARyaL10L5Ou3MvA
2fOLb6LSihrHBEEXq5xy5bzyeY2MP+Kp4qxk9Jm2ogPek7tbWxpFKTv2DPw43ItC
4e4rnE8xo1MwUTAdBgNVHQ4EFgQUuz///eBQIYYWPrzta8DghVfDJ+swHwYDVR0j
BBgwFoAUuz///eBQIYYWPrzta8DghVfDJ+swDwYDVR0TAQH/BAUwAwEB/zAKBggq
hkjOPQQDAgNJADBGAiEA7BdnuOef6q8LfjQ+3gw8CMi6IU9WDm9qqLZ1q35XJSEC
IQCSvS5LDsF1Jt2E9hbUojY0VaKmcE0VmLsH4VixmNtbEQ==
-----END CERTIFICATE-----
"#;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Result<Self, Box<dyn Error>> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let path = std::env::temp_dir().join(format!("{tag}-{}-{stamp}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn runtime() -> io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(5)
        .build()
}

fn empty_env() -> EnvMode {
    EnvMode::Fixed(Default::default())
}

fn client(policy: &SsrfPolicy) -> HttpClient<'_> {
    HttpClient {
        tls: None,
        proxy: None,
        policy,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_secs(2),
    }
}

fn fixed_env(pairs: &[(&str, &OsStr)]) -> EnvMode {
    let entries = pairs
        .iter()
        .map(|&(k, v)| (OsString::from(k), v.to_os_string()));
    EnvMode::Fixed(entries.collect())
}

#[test]
fn ca_bundle_loading_and_cpu_probe_fail_closed() -> TestResult {
    #[cfg(target_arch = "aarch64")]
    {
        let mask = fixed_env(&[("TR_MASK_ARM64_CRYPTO", OsStr::new("1"))]);
        assert!(matches!(
            SharedTlsConfig::from_env(&mask),
            Err(EngineError::TlsCpuFloor)
        ));
    }
    require_cpu_floor(&empty_env())?;
    let temp = TempDir::new("tr-b2")?;
    let cert = temp.0.join("fixture.pem");
    let env = fixed_env(&[("CURL_CA_BUNDLE", cert.as_os_str())]);
    assert!(matches!(
        SharedTlsConfig::from_env(&env),
        Err(EngineError::Io(e)) if e.kind() == ErrorKind::NotFound
    ));
    fs::write(&cert, "invalid")?;
    assert!(matches!(
        SharedTlsConfig::from_env(&env),
        Err(EngineError::Io(e)) if e.kind() == ErrorKind::InvalidData
    ));
    fs::write(&cert, TEST_CA)?;
    assert_eq!(load_roots(&cert)?.len(), 1);
    SharedTlsConfig::from_env(&env)?;
    Ok(())
}

#[test]
fn ssl_cert_file_fallback_and_malformed_cert_survival() -> TestResult {
    let temp = TempDir::new("tr-f20")?;
    let (good, mixed) = (temp.0.join("good.pem"), temp.0.join("mixed.pem"));
    let (only_bad, missing) = (temp.0.join("bad.pem"), temp.0.join("missing.pem"));
    let bad_der = "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n";
    let bad_pem = "-----BEGIN CERTIFICATE-----\n!!!bad!!!\n-----END CERTIFICATE-----\n";
    fs::write(&good, TEST_CA)?;
    fs::write(&mixed, format!("{bad_der}{bad_pem}{TEST_CA}"))?;
    fs::write(&only_bad, bad_der)?;
    assert_eq!(load_roots(&mixed)?.len(), 1);
    assert!(matches!(
        load_roots(&only_bad),
        Err(EngineError::Io(e)) if e.kind() == ErrorKind::InvalidData
    ));
    let (g, m, miss) = (good.as_os_str(), mixed.as_os_str(), missing.as_os_str());
    for env in [
        fixed_env(&[("SSL_CERT_FILE", m)]),
        fixed_env(&[("CURL_CA_BUNDLE", OsStr::new("")), ("SSL_CERT_FILE", m)]),
        fixed_env(&[("CURL_CA_BUNDLE", g), ("SSL_CERT_FILE", miss)]),
    ] {
        SharedTlsConfig::from_env(&env)?;
    }
    let curl_missing = fixed_env(&[("CURL_CA_BUNDLE", miss), ("SSL_CERT_FILE", g)]);
    assert!(matches!(
        SharedTlsConfig::from_env(&curl_missing),
        Err(EngineError::Io(e)) if e.kind() == ErrorKind::NotFound
    ));
    Ok(())
}

#[test]
fn cookies_match_netscape_domain_path_secure_and_expiry() -> TestResult {
    let cookies = parse_cookies_txt(concat!(
        "# ignore\n",
        "#HttpOnly_.EXAMPLE.test\tTRUE\t/download\tTRUE\t0\tshared\tyes\r\n",
        "example.test\tFALSE\t/\tFALSE\t10\texact\tvalue\n",
        "example.test\tTRUE\t/\tFALSE\t5\texpired\tvalue\n",
        "malformed\n",
    ));
    assert_eq!(cookies.len(), 3);
    for (url, expected) in [
        ("https://sub.example.test/download/file", Some("shared=yes")),
        (
            "https://example.test/download",
            Some("shared=yes; exact=value"),
        ),
        ("https://sub.example.test/downloader", None),
        ("http://sub.example.test/download", None),
        ("https://badexample.test/download", None),
    ] {
        let url = AllowedUrl::parse(url)?;
        let cookie = cookie_header(&cookies, &url, COMPAT, 5);
        assert_eq!(
            cookie.as_ref().and_then(|value| value.to_str().ok()),
            expected
        );
        assert!(cookie_header(&cookies, &url, STRICT, 5).is_none());
    }
    Ok(())
}

#[test]
fn body_cap_accepts_exact_limit_and_rejects_one_more_byte() -> TestResult {
    let max = BoundedBody::MAX_HTTP_BODY;
    let mut data = Vec::new();
    let chunk = vec![0; 4 * 1024 * 1024];
    for _ in 0..(max / chunk.len()) {
        append_body(&mut data, &chunk)?;
    }
    assert_eq!(data.len(), max);
    assert_eq!(
        append_body(&mut data, b"x"),
        Err(CodecError::TooLarge { max })
    );
    Ok(())
}

#[test]
fn redirect_policy_checks_limits_and_literal_ipv6_before_dial() -> TestResult {
    let policy = SsrfPolicy::new(COMPAT, None, false, 9091, &empty_env())?;
    let base = AllowedUrl::parse("https://example.test/a/b?old")?;
    let relative = redirect_url(&base, "../asset?new#fragment")?;
    assert_eq!(relative.as_url().full, "https://example.test/asset?new");
    assert!(
        policy
            .check_redirect(&base, &relative, MAX_REDIRECTS - 1)
            .is_ok()
    );
    assert!(
        policy
            .check_redirect(&base, &relative, MAX_REDIRECTS)
            .is_err()
    );
    let downgraded = AllowedUrl::parse("http://example.test/")?;
    assert!(policy.check_redirect(&base, &downgraded, 0).is_err());

    runtime()?.block_on(async {
        let mut pool = DnsProcPool::new(2);
        let url = AllowedUrl::parse("http://[::1]:8080/")?;
        let error = client(&policy)
            .get(&mut pool, &url, HeaderMap::new(), false)
            .await;
        assert!(matches!(error, Err(EngineError::PrivacyBlocked(_))));
        Ok(())
    })
}

async fn request_text(stream: &mut BufReader<tokio::net::TcpStream>) -> io::Result<String> {
    let mut request = String::new();
    loop {
        let mut line = String::new();
        if stream.read_line(&mut line).await? == 0 {
            return Err(ErrorKind::UnexpectedEof.into());
        }
        request.push_str(&line.to_ascii_lowercase());
        if line == "\r\n" {
            return Ok(request);
        }
    }
}

#[test]
fn loopback_fetch_keeps_range_and_drops_credentials_on_redirect() -> TestResult {
    runtime()?.block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let authority = listener.local_addr()?;
        let serve = async {
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            let first = request_text(&mut stream).await?;
            assert!(first.starts_with("get /begin http/1.1\r\n"));
            assert!(first.contains("range: bytes=1-3\r\n"));
            assert!(first.contains("user-agent: transmission/4.1.4\r\n"));
            assert!(first.contains("accept: */*\r\n"));
            assert!(first.contains("authorization: basic fixture\r\n"));
            assert!(first.contains("cookie: fromjar=yes\r\n"));
            assert!(!first.contains("referer:"));
            stream.get_mut().write_all(b"HTTP/1.1 302 Found\r\nLocation: /next\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await?;
            let (stream, _) = listener.accept().await?;
            let mut stream = BufReader::new(stream);
            let second = request_text(&mut stream).await?;
            assert!(second.starts_with("get /next http/1.1\r\n"));
            assert!(second.contains("range: bytes=1-3\r\n"));
            assert!(second.contains("user-agent: transmission/4.1.4\r\n"));
            assert!(second.contains("accept: */*\r\n"));
            for field in ["authorization:", "cookie:", "referer:"] {
                assert!(!second.contains(field), "{field}");
            }
            stream.get_mut().write_all(b"HTTP/1.1 206 Partial Content\r\nContent-Length: 3\r\nConnection: close\r\n\r\nyes").await
        };

        let policy = SsrfPolicy::new(COMPAT, None, false, 9091, &empty_env())?;
        let client = client(&policy);
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, "Basic fixture".parse()?);
        headers.insert(REFERER, "https://referrer.test".parse()?);
        let cookies = parse_cookies_txt("127.0.0.1\tFALSE\t/\tFALSE\t0\tfromjar\tyes");
        let url = format!("http://{authority}/begin");
        let mut pool = DnsProcPool::new(2);
        let options = FetchOptions {
            url: &url, headers, range: Some(ByteRange { start: 1, end_inclusive: 3 }),
            cookies: &cookies, profile: COMPAT, now_unix: 1,
        };
        let (answer, server) = tokio::time::timeout(Duration::from_secs(4), async {
            tokio::join!(fetch(&client, &mut pool, options), serve)
        }).await?;
        server?;
        let answer = answer?;
        assert_eq!(answer.status(), 206);
        assert_eq!(answer.body().as_slice(), b"yes");
        Ok(())
    })
}
