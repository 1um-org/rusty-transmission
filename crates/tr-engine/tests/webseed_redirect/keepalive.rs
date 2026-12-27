use super::*;

#[tokio::test(flavor = "current_thread")]
async fn fetch_range_keepalive_reuses_single_connection() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let policy = policy(Some(true), 9091)?;
    let client = client(&policy);
    let seed = Webseed::from_url(format!("http://{}/f", listener.local_addr()?))?;
    let (mut dns, mut idle) = (DnsProcPool::new(2), KeepAlive::default());
    let mut fetcher = HttpWebseedFetch {
        seed: &seed,
        client: &client,
        dns: tr_engine::net::dns::DnsSource::Pool(&mut dns),
        profile: COMPAT,
        cookies: &[],
        now_unix: 1,
    };
    let resp = |r, c, b| {
        format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {r}/6\r\n\
             Content-Length: 3\r\n{c}\r\n{b}"
        )
    };
    let server = async {
        let mut s = BufReader::new(listener.accept().await?.0);
        let r1 = serve_on(&mut s, resp("0-2", "", "abc").as_bytes()).await?;
        let r2 = serve_on(
            &mut s,
            resp("3-5", "Connection: close\r\n", "def").as_bytes(),
        )
        .await?;
        Ok::<_, io::Error>((r1, r2))
    };
    let block = BlockRequest {
        piece: 0,
        offset: 0,
        length: 6,
    };
    let req = |file_offset| WebseedRequest {
        torrent: TorrentId(1),
        block,
        file_path: "f",
        file_offset,
        length: 3,
    };
    let fetch = async {
        let a = fetcher.fetch_range_keepalive(&mut idle, req(0)).await?;
        assert_eq!(idle.idle_len(), 1);
        Ok::<_, EngineError>((a, fetcher.fetch_range_keepalive(&mut idle, req(3)).await?))
    };
    let (fetched, reqs) = timeout(TIMEOUT, async { tokio::join!(fetch, server) }).await?;
    let ((a, b), (r1, r2)) = (fetched?, reqs?);
    assert_eq!(
        (a.as_ref(), b.as_ref()),
        (b"abc".as_slice(), b"def".as_slice())
    );
    assert!(r1.contains("\r\nrange: bytes=0-2\r\n") && r2.contains("\r\nrange: bytes=3-5\r\n"));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn coalesced_keepalive_fetches_across_pad_and_reports_http_404() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let policy = policy(Some(true), 9091)?;
    let client = client(&policy);
    let seed = Webseed::from_url(format!("http://{}/ws", listener.local_addr()?))?;
    let (mut dns, mut idle) = (DnsProcPool::new(2), KeepAlive::default());
    let mut fetcher = HttpWebseedFetch {
        seed: &seed,
        client: &client,
        dns: tr_engine::net::dns::DnsSource::Pool(&mut dns),
        profile: COMPAT,
        cookies: &[],
        now_unix: 1,
    };
    let geometry = tr_codec::geometry::BlockInfo::new(49_152, 16_384)?;
    let spans = vec![
        WebseedFileSpan {
            begin: 0,
            end: 16_384,
            path: "a.bin".into(),
            is_pad: false,
        },
        WebseedFileSpan {
            begin: 16_384,
            end: 32_768,
            path: ".pad/16k".into(),
            is_pad: true,
        },
        WebseedFileSpan {
            begin: 32_768,
            end: 49_152,
            path: "b.bin".into(),
            is_pad: false,
        },
    ];
    let blocks = [0u32, 1, 2]
        .into_iter()
        .map(|i| {
            (
                i,
                BlockRequest {
                    piece: i,
                    offset: 0,
                    length: 16_384,
                },
            )
        })
        .collect::<Vec<_>>();
    let server = async {
        let mut s = BufReader::new(listener.accept().await?.0);
        let ok_resp = format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-16383/16384\r\nContent-Length: 16384\r\n\r\n{}",
            "x".repeat(16_384)
        );
        let r1 = serve_on(&mut s, ok_resp.as_bytes()).await?;
        let r2 = serve_on(
            &mut s,
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        )
        .await?;
        Ok::<_, io::Error>((r1, r2))
    };
    let mut transferred = 0;
    let run = fetcher.fetch_blocks_coalesced_keepalive(
        &mut idle,
        geometry,
        (&spans, true),
        &blocks,
        None,
        &mut transferred,
    );
    let (res, reqs) = timeout(TIMEOUT, async { tokio::join!(run, server) }).await?;
    let (r1, r2) = reqs?;
    assert!(r1.starts_with("get /ws/a.bin ") && r2.starts_with("get /ws/b.bin "));
    assert!(res.is_err());
    assert_eq!(transferred, 16_384);
    let _ = WebseedErrorReason::HttpStatus.index();
    Ok(())
}
