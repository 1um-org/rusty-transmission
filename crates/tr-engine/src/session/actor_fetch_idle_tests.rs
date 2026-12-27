use std::io;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tr_codec::{InfoHash, metainfo::AnnounceList};

use super::*;
use crate::discovery::announcer::AnnounceEvent;
use crate::net::ssrf::SsrfPolicy;
use crate::seams::{ManualClock, PrivacyProfile};
use crate::session::actor::SessionActor;
use crate::session::actor::actor_discovery::{Dispatched, TrackerJob};
use crate::session::actor::actor_fetch::Operation;
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use crate::session::actor::actor_work::Completion;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;
const NOW: i64 = 200_000_001;

async fn read_request(stream: &mut BufReader<TcpStream>) -> io::Result<()> {
    let mut line = String::new();
    while line != "\r\n" {
        line.clear();
        if stream.read_line(&mut line).await? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
    }
    Ok(())
}

async fn answer(stream: &mut BufReader<TcpStream>) -> io::Result<()> {
    read_request(stream).await?;
    let reply = b"HTTP/1.1 200 OK\r\nContent-Length: 18\r\n\r\nd8:intervali1800ee";
    stream.get_mut().write_all(reply).await
}

fn tracker_job(actor: &SessionActor, url: &str) -> R<FetchJob> {
    let mut job = actor.fetch_job(url.into(), http::HeaderMap::new(), None)?;
    let profile = PrivacyProfile::UpstreamCompat;
    job.policy = SsrfPolicy::new(profile, Some(true), true, 0, &job.env)?;
    Ok(job)
}

/// Runs one announce through the real pump. Returns its new pool hits, misses, stale, and retry_ok counts.
async fn announce_full(actor: &mut SessionActor, url: &str, tag: u8) -> R<[u64; 4]> {
    let hash = InfoHash::from_bytes([tag; 20]);
    let list = AnnounceList::from_tiers(&[vec![url.to_owned()]]);
    let ann = &mut actor.network.discovery.announcer;
    ann.register(hash, &list, NOW);
    ann.queue_event(hash, AnnounceEvent::Started, NOW);
    let due = ann.tick(NOW).announces.pop().ok_or("due announce")?;
    let job = tracker_job(actor, url)?;
    let operation = Operation::Tracker(TrackerJob::Announce(due, Dispatched::pending()));
    assert!(actor.spawn_http(operation, job));
    let done = tokio::time::timeout(Duration::from_secs(5), actor.work.completed.recv()).await?;
    let Some(Completion::Http(done)) = done else {
        return Err("expected an HTTP completion".into());
    };
    actor.finish_http(*done);
    let ann = &mut actor.network.discovery.announcer;
    assert!(ann.tracker_error(hash).is_none());
    let net = ann.net_counters().take_telemetry();
    Ok([
        net.http_pool_hits,
        net.http_pool_misses,
        net.http_pool_stale,
        net.http_pool_retry_ok,
    ])
}

async fn announce(actor: &mut SessionActor, url: &str, tag: u8) -> R<[u64; 3]> {
    let [h, m, s, _] = announce_full(actor, url, tag).await?;
    Ok([h, m, s])
}

async fn run_with_server<S>(
    serve: impl std::future::Future<Output = io::Result<S>>,
    run: impl std::future::Future<Output = R>,
) -> R<S> {
    tokio::pin!(serve, run);
    let (mut served, mut ran) = (None, None);
    tokio::time::timeout(Duration::from_secs(5), async {
        while served.is_none() || ran.is_none() {
            tokio::select! {
                s = &mut serve, if served.is_none() => served = Some(s),
                r = &mut run, if ran.is_none() => {
                    let failed = r.is_err();
                    ran = Some(r);
                    if failed {
                        break;
                    }
                }
            }
        }
    })
    .await?;
    ran.unwrap_or(Ok(()))?;
    Ok(served.ok_or("server did not finish")??)
}

#[tokio::test(flavor = "current_thread")]
async fn consecutive_announces_share_a_connection_until_it_expires() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(NOW), "idle-reuse")?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/announce", listener.local_addr()?);
    let serve = async move {
        let mut stream = BufReader::new(listener.accept().await?.0);
        answer(&mut stream).await?;
        answer(&mut stream).await?;
        Ok::<_, io::Error>(stream)
    };
    let run = async {
        assert_eq!(announce(&mut actor, &url, 1).await?, [0, 1, 0]);
        assert_eq!(announce(&mut actor, &url, 2).await?, [1, 0, 0]);
        R::Ok(())
    };
    let _open = run_with_server(serve, run).await?;

    let mut job = tracker_job(&actor, &url)?;
    let pool = &mut actor.network.http_in_flight.idle;
    assert_eq!(pool.len(), 1);
    job.raw_proxy = Some("http://127.0.0.1:9".into());
    let other_route = pool.checkout(&job).ok_or("lease")?;
    assert_eq!((other_route.idle.idle_len(), pool.len()), (0, 1));
    pool.checkin(Some(other_route));
    assert_eq!(pool.len(), 1);
    pool.evict(Instant::now() + IDLE_TTL);
    assert!(pool.is_empty());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn a_reused_connection_closed_by_the_tracker_is_replaced_once() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(NOW), "idle-stale")?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/announce", listener.local_addr()?);
    let serve = async move {
        let mut first = BufReader::new(listener.accept().await?.0);
        answer(&mut first).await?;
        // The second request arrives just as the tracker gives up on the idle connection.
        read_request(&mut first).await?;
        drop(first);
        let mut second = BufReader::new(listener.accept().await?.0);
        answer(&mut second).await
    };
    let run = async {
        assert_eq!(announce_full(&mut actor, &url, 1).await?, [0, 1, 0, 0]);
        assert_eq!(announce_full(&mut actor, &url, 2).await?, [1, 1, 1, 1]);
        R::Ok(())
    };
    run_with_server(serve, run).await?;
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn idle_pool_evicts_http_at_60s_and_keeps_https_until_90s() -> R {
    use crate::net::http_pool::{HTTP_IDLE_TTL, HTTPS_IDLE_TTL};

    let (mut actor, _tmp) = make_actor(&ManualClock::new(NOW), "idle-proto-ttl")?;
    let http_job = tracker_job(&actor, "http://192.0.2.10:80/announce")?;
    let https_job = tracker_job(&actor, "https://192.0.2.10:443/announce")?;
    let pool = &mut actor.network.http_in_flight.idle;

    let mut http_lease = pool.checkout(&http_job).ok_or("http lease")?;
    let (a, _a_peer) = tokio::io::duplex(64);
    http_lease
        .idle
        .store_duplex_for_test(http_lease.origin.clone(), a, Instant::now())
        .await?;
    pool.checkin(Some(http_lease));

    let mut https_lease = pool.checkout(&https_job).ok_or("https lease")?;
    let (b, _b_peer) = tokio::io::duplex(64);
    https_lease
        .idle
        .store_duplex_for_test(https_lease.origin.clone(), b, Instant::now())
        .await?;
    pool.checkin(Some(https_lease));
    assert_eq!(pool.len(), 2);

    tokio::time::advance(HTTP_IDLE_TTL + Duration::from_secs(5)).await;
    pool.evict(Instant::now());
    assert_eq!(pool.len(), 1);
    let kept = pool.checkout(&https_job).ok_or("https kept")?;
    assert_eq!(kept.idle.idle_len(), 1);
    pool.checkin(Some(kept));

    tokio::time::advance(HTTPS_IDLE_TTL).await;
    pool.evict(Instant::now());
    assert!(pool.is_empty());
    Ok(())
}
