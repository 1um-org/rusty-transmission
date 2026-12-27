use std::{error::Error, io, time::Duration};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::TorrentFile;

use crate::net::{http_client::HttpClient, http_pool::KeepAlive, ssrf::SsrfPolicy};
use crate::peer::BlockRequest;
use crate::peer::webseed::{HttpWebseedFetch, Webseed};
use crate::seams::{EnvMode, PrivacyProfile};
use crate::spawner::DnsProcPool;

type TestResult = Result<(), Box<dyn Error>>;

async fn read_http_req(stream: &mut BufReader<TcpStream>) -> io::Result<String> {
    let mut raw = String::new();
    loop {
        let before = raw.len();
        if stream.read_line(&mut raw).await? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if raw.get(before..) == Some("\r\n") {
            return Ok(raw.to_ascii_lowercase());
        }
    }
}

fn make_file(path: &str, length: u64, is_pad: bool) -> TorrentFile {
    TorrentFile {
        path: path.into(),
        length,
        begin_piece: 0,
        end_piece: 1,
        is_pad,
    }
}

#[tokio::test(flavor = "current_thread")]
async fn pad_files_are_zero_filled_and_keepalive_reuses_socket() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/ws", listener.local_addr()?);
    let profile = PrivacyProfile::UpstreamCompat;
    let policy = SsrfPolicy::new(
        profile,
        Some(true),
        false,
        9091,
        &EnvMode::Fixed(Default::default()),
    )?;
    let client = HttpClient {
        tls: None,
        proxy: None,
        policy: &policy,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_secs(4),
    };
    let files = vec![
        make_file("a.bin", 2, false),
        make_file(".pad/2", 2, true),
        make_file("b.bin", 2, false),
        make_file(".pad/4", 4, true),
    ];
    let geometry = BlockInfo::new(10, 16_384)?;
    let layout = FilePieceMap::from_file_sizes(&geometry, &[2, 2, 2, 4])?;
    let (seed, mut dns, mut idle) = (
        Webseed::from_url(url)?,
        DnsProcPool::new(2),
        KeepAlive::default(),
    );
    let mut fetcher = HttpWebseedFetch {
        seed: &seed,
        client: &client,
        dns: crate::net::dns::DnsSource::Pool(&mut dns),
        profile,
        cookies: &[],
        now_unix: 1,
    };
    let serve = async {
        let mut stream = BufReader::new(listener.accept().await?.0);
        let r1 = read_http_req(&mut stream).await?;
        let resp1 = "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-1/2\r\nContent-Length: 2\r\n\r\nab";
        stream.get_mut().write_all(resp1.as_bytes()).await?;
        let r2 = read_http_req(&mut stream).await?;
        let resp2 = "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-1/2\r\nContent-Length: 2\r\nConnection: close\r\n\r\ncd";
        stream.get_mut().write_all(resp2.as_bytes()).await?;
        Ok::<_, io::Error>((r1, r2))
    };
    let fetch = async {
        let (mut tx, mut out) = (0, Vec::new());
        for (offset, length) in [(0, 6), (6, 4)] {
            let req = BlockRequest {
                piece: 0,
                offset,
                length,
            };
            out.push(
                fetcher
                    .fetch_block_accounted_keepalive(
                        &mut idle, geometry, &layout, &files, req, &mut tx,
                    )
                    .await?,
            );
        }
        Ok::<_, crate::error::EngineError>((out, tx))
    };
    let (served, fetched) =
        tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(serve, fetch) })
            .await
            .map_err(|e| io::Error::new(io::ErrorKind::TimedOut, e))?;
    let ((r1, r2), (out, transferred)) = (served?, fetched?);
    assert!(r1.starts_with("get /ws/a.bin ") && r2.starts_with("get /ws/b.bin "));
    assert_eq!(
        out.first().map(|b| b.as_ref()),
        Some(b"ab\0\0cd".as_slice())
    );
    assert_eq!(out.get(1).map(|b| b.as_ref()), Some([0u8; 4].as_slice()));
    assert_eq!(transferred, 4);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
#[expect(
    clippy::too_many_lines,
    reason = "one scenario test checks capped webseed reads and error classification"
)]
async fn coalesced_fetch_splits_at_one_mib_cap_and_gaps_and_classifies_errors() -> TestResult {
    use crate::net::http_caps::ResponseKind;
    use crate::peer::webseed::{WebseedErrorReason, WebseedFileSpan, classify_error};
    use http::StatusCode;
    use std::time::Instant;

    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/ws", listener.local_addr()?);
    let profile = PrivacyProfile::UpstreamCompat;
    let policy = SsrfPolicy::new(
        profile,
        Some(true),
        false,
        9091,
        &EnvMode::Fixed(Default::default()),
    )?;
    let client = HttpClient {
        tls: None,
        proxy: None,
        policy: &policy,
        bind: None,
        ipv6_enabled: false,
        timeout: Duration::from_secs(4),
    };
    let (seed, mut dns, mut idle) = (
        Webseed::from_url(url)?,
        DnsProcPool::new(2),
        KeepAlive::default(),
    );
    // 65 contiguous 16 KiB blocks = 1 MiB + 16 KiB -> must split at 64 blocks (1 MiB) + 1 block,
    // plus 1 non-contiguous block after a gap.
    let total_blocks = 67u32;
    let piece_size = total_blocks * 16_384;
    let geometry = BlockInfo::new(u64::from(piece_size), piece_size)?;
    let spans = vec![WebseedFileSpan {
        begin: 0,
        end: u64::from(piece_size),
        path: "big.bin".into(),
        is_pad: false,
    }];
    let mut blocks: Vec<(u32, BlockRequest)> = (0..65u32)
        .map(|i| {
            (
                i,
                BlockRequest {
                    piece: 0,
                    offset: i * 16_384,
                    length: 16_384,
                },
            )
        })
        .collect();
    blocks.push((
        66,
        BlockRequest {
            piece: 0,
            offset: 66 * 16_384,
            length: 16_384,
        },
    ));
    let server = async {
        let mut s = BufReader::new(listener.accept().await?.0);
        let mut reqs = Vec::new();
        for (expected_len, close) in [
            (ResponseKind::Webseed.cap(), false),
            (16_384, false),
            (16_384, true),
        ] {
            let req = read_http_req(&mut s).await?;
            let range_line = req
                .lines()
                .find(|l| l.starts_with("range: bytes="))
                .unwrap_or_default()
                .to_owned();
            let suffix = range_line
                .strip_prefix("range: bytes=")
                .unwrap_or_default()
                .to_owned();
            reqs.push(range_line);
            let conn = if close { "Connection: close\r\n" } else { "" };
            let head = format!(
                "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {suffix}/{piece_size}\r\n\
                     Content-Length: {expected_len}\r\n{conn}\r\n"
            );
            s.get_mut().write_all(head.as_bytes()).await?;
            s.get_mut().write_all(&vec![0x5Au8; expected_len]).await?;
        }
        Ok::<_, io::Error>(reqs)
    };
    let mut fetcher = HttpWebseedFetch {
        seed: &seed,
        client: &client,
        dns: crate::net::dns::DnsSource::Pool(&mut dns),
        profile,
        cookies: &[],
        now_unix: 1,
    };
    let mut transferred = 0;
    let fetch = fetcher.fetch_blocks_coalesced_keepalive(
        &mut idle,
        geometry,
        (&spans, false),
        &blocks,
        None,
        &mut transferred,
    );
    let (res, srv) = tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(fetch, server)
    })
    .await
    .map_err(|e| io::Error::new(io::ErrorKind::TimedOut, e))?;
    let out = res?;
    let reqs = srv?;
    assert_eq!(reqs.len(), 3);
    assert_eq!(
        reqs.first().map(String::as_str),
        Some("range: bytes=0-1048575")
    );
    assert_eq!(
        reqs.get(1).map(String::as_str),
        Some("range: bytes=1048576-1064959")
    );
    assert_eq!(
        reqs.get(2).map(String::as_str),
        Some("range: bytes=1081344-1097727")
    );
    assert_eq!(out.len(), 66);
    assert_eq!(transferred, 66u64 * 16_384);

    // Verify 404 triggers immediate long quarantine, while 503 uses transient escalation.
    let mut seed_404 = Webseed::from_url(format!("http://{}/missing", listener.local_addr()?))?;
    let now = Instant::now();
    let t1 = seed_404.try_start(now).ok_or("ticket")?;
    let err_404: crate::error::EngineError = io::Error::new(
        io::ErrorKind::InvalidData,
        super::WebseedFetchError::HttpStatus(StatusCode::NOT_FOUND),
    )
    .into();
    assert_eq!(
        classify_error(&err_404),
        (WebseedErrorReason::HttpStatus, true)
    );
    assert_eq!(
        seed_404.finish_with_error(t1, Some(&err_404), now),
        (true, Some(WebseedErrorReason::HttpStatus))
    );
    assert_eq!(seed_404.available(now + Duration::from_secs(119)), 0);
    assert_eq!(seed_404.available(now + Duration::from_secs(120)), 1);

    let err_503: crate::error::EngineError = io::Error::new(
        io::ErrorKind::InvalidData,
        super::WebseedFetchError::HttpStatus(StatusCode::SERVICE_UNAVAILABLE),
    )
    .into();
    assert_eq!(
        classify_error(&err_503),
        (WebseedErrorReason::HttpStatus, false)
    );
    Ok(())
}
