#![forbid(unsafe_code)]

use std::io;
use std::time::{Duration, Instant};

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::time::timeout;
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::TorrentFile;
use tr_engine::net::http_client::HttpClient;
use tr_engine::net::ssrf::SsrfPolicy;
use tr_engine::peer::choke::{ChokePeerInput, ChokeScheduler, RechokeConfig};
use tr_engine::peer::webseed::{IDLE_INTERVAL, MAX_CONNECTIONS};
use tr_engine::peer::{
    BlockRequest, HttpWebseedFetch, PeerConnectionId, Webseed, WebseedKind, WebseedRequest,
};
use tr_engine::seams::{EnvMode, ManualClock, PrivacyProfile};
use tr_engine::spawner::DnsProcPool;
use tr_engine::torrent::TorrentId;

use super::{TIMEOUT, TestResult};

#[test]
fn optimistic_unchoke_is_held_for_fifty_seconds() -> TestResult {
    let clock = ManualClock::new(0);
    let mut scheduler = ChokeScheduler::new(1);
    let config = RechokeConfig {
        upload_slots: 0,
        ..RechokeConfig::default()
    };
    let mut peers = [1, 2].map(|id| ChokePeerInput {
        id: PeerConnectionId(id),
        rate: 0,
        is_interested: true,
        was_choked: true,
        is_upload_only: false,
    });
    scheduler.rechoke_uploads(&peers, config, clock.now_millis());
    let held = scheduler
        .optimistic_peer()
        .ok_or_else(|| io::Error::other("missing optimistic peer"))?;
    for peer in &mut peers {
        peer.is_interested = peer.id != held;
    }
    for _ in 0..4 {
        clock.advance(Duration::from_millis(9_999));
        assert!(!scheduler.is_due(clock.now_millis()));
        clock.advance(Duration::from_millis(1));
        assert!(scheduler.is_due(clock.now_millis()));
        let decisions = scheduler.rechoke_uploads(&peers, config, clock.now_millis());
        assert!(
            decisions
                .iter()
                .any(|item| item.peer == held && !item.choke && item.optimistic)
        );
    }
    clock.advance(Duration::from_secs(10));
    assert_eq!(clock.now_millis(), 50_000);
    let decisions = scheduler.rechoke_uploads(&peers, config, clock.now_millis());
    assert!(
        decisions
            .iter()
            .any(|item| item.peer != held && !item.choke && item.optimistic)
    );
    assert!(decisions.iter().any(|item| item.peer == held && item.choke));
    Ok(())
}

async fn serve(listener: &TcpListener, header: &str, body: &str) -> io::Result<String> {
    let (socket, _) = listener.accept().await?;
    let mut socket = BufReader::new(socket);
    let mut request = String::new();
    loop {
        let before = request.len();
        if socket.read_line(&mut request).await? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if request.get(before..) == Some("\r\n") {
            break;
        }
    }
    let response = format!(
        "HTTP/1.1 206 Partial Content\r\nContent-Range: {header}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    socket.get_mut().write_all(response.as_bytes()).await?;
    Ok(request.to_ascii_lowercase())
}

#[tokio::test(flavor = "current_thread")]
async fn http_webseed_assembles_files_and_rejects_mismatched_content_ranges() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let authority = listener.local_addr()?;
    let profile = PrivacyProfile::UpstreamCompat;
    let policy = SsrfPolicy::new(
        profile,
        None,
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
        timeout: TIMEOUT,
    };
    let files = ["root/a file.bin", "root/empty", "root/b#.bin"]
        .into_iter()
        .zip([2, 0, 2])
        .map(|(path, length)| TorrentFile {
            path: path.into(),
            length,
            begin_piece: 0,
            end_piece: 1,
            is_pad: false,
        })
        .collect::<Vec<_>>();
    let geometry = BlockInfo::new(4, 16_384)?;
    let layout = FilePieceMap::from_file_sizes(&geometry, &[2, 0, 2])?;
    let block = BlockRequest {
        piece: 0,
        offset: 0,
        length: 4,
    };
    let mut seed = Webseed::from_url(format!("http://{authority}/base?key=fixture"))?;
    assert_eq!(seed.kind, WebseedKind::Bep19GetRight);
    let now = Instant::now();
    let ticket = seed
        .try_start(now)
        .ok_or_else(|| io::Error::other("missing webseed slot"))?;
    let mut dns = DnsProcPool::new(2);
    let mut adapter = HttpWebseedFetch {
        seed: &seed,
        client: &client,
        dns: tr_engine::net::dns::DnsSource::Pool(&mut dns),
        profile,
        cookies: &[],
        now_unix: 1,
    };
    let server = async {
        let first = serve(&listener, "bytes 0-1/2", "ab").await?;
        let second = serve(&listener, "bytes 0-1/2", "cd").await?;
        assert!(first.starts_with("get /base/root/a%20file.bin?key=fixture "));
        assert!(second.starts_with("get /base/root/b%23.bin?key=fixture "));
        for request in [first, second] {
            assert!(request.contains("\r\nrange: bytes=0-1\r\n"));
        }
        Ok::<(), io::Error>(())
    };
    let (body, server) = timeout(TIMEOUT, async {
        tokio::join!(
            adapter.fetch_block(geometry, &layout, &files, block),
            server
        )
    })
    .await?;
    server?;
    assert_eq!(body?.as_ref(), b"abcd");
    assert!(seed.finish(ticket, true, now));

    let mut seed = Webseed::new(
        WebseedKind::Bep17GetRight,
        &format!("http://{authority}/file"),
    )?;
    let ticket = seed
        .try_start(now)
        .ok_or_else(|| io::Error::other("missing webseed slot"))?;
    let mut adapter = HttpWebseedFetch {
        seed: &seed,
        client: &client,
        dns: tr_engine::net::dns::DnsSource::Pool(&mut dns),
        profile,
        cookies: &[],
        now_unix: 1,
    };
    let request = WebseedRequest {
        torrent: TorrentId(1),
        block,
        file_path: "unused",
        file_offset: 1,
        length: 2,
    };
    let ((done, result), http) = timeout(TIMEOUT, async {
        tokio::join!(
            ticket.fetch(&mut adapter, request),
            serve(&listener, "bytes 0-1/4", "ab")
        )
    })
    .await?;
    assert!(http?.starts_with("get /file "));
    assert!(
        matches!(result, Err(tr_engine::EngineError::Io(error)) if error.kind() == io::ErrorKind::InvalidData)
    );
    assert!(seed.finish(done, false, now));
    // First failure: stepped backoff (5 s) pauses the seed, then one slot stays open.
    assert_eq!(seed.available(now), 0);
    assert_eq!(
        seed.available(now + Duration::from_secs(5) - Duration::from_millis(1)),
        0
    );
    assert_eq!(seed.available(now + Duration::from_secs(5)), 1);
    Ok(())
}

#[test]
fn webseed_scheduler_limits_parallel_jobs_and_retries_after_cooldown() -> TestResult {
    let mut seed = Webseed::from_url("http://127.0.0.1:8080/file".into())?;
    let start = Instant::now();
    let tickets: Vec<_> = (0..MAX_CONNECTIONS)
        .filter_map(|_| seed.try_start(start))
        .collect();
    assert_eq!(tickets.len(), MAX_CONNECTIONS);
    assert!(seed.try_start(start).is_none());
    assert!(seed.idle_due(start));
    assert!(!seed.idle_due(start + IDLE_INTERVAL - Duration::from_millis(1)));
    assert!(seed.idle_due(start + IDLE_INTERVAL));
    for ticket in tickets {
        assert!(seed.finish(ticket, false, start));
        assert!(!seed.finish(ticket, true, start));
    }
    assert!(
        seed.try_start(start + Duration::from_secs(30) - Duration::from_millis(1))
            .is_none()
    );
    let retry = start + Duration::from_secs(30);
    let ticket = seed
        .try_start(retry)
        .ok_or_else(|| io::Error::other("missing retry slot"))?;
    assert!(seed.try_start(retry).is_none());
    assert!(seed.finish(ticket, true, retry));
    assert_eq!(seed.available(retry), MAX_CONNECTIONS);
    Ok(())
}
