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

/// Runs one announce through the real pump. Returns its new pool hits, misses and stale count.
async fn announce(actor: &mut SessionActor, url: &str, tag: u8) -> R<[u64; 3]> {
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
    ])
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
    assert_eq!(pool.0.len(), 1);
    job.raw_proxy = Some("http://127.0.0.1:9".into());
    let other_route = pool.checkout(&job).ok_or("lease")?;
    assert_eq!((other_route.idle.idle_len(), pool.0.len()), (0, 1));
    pool.checkin(Some(other_route));
    assert_eq!(pool.0.len(), 1);
    pool.evict(Instant::now() + IDLE_TTL);
    assert!(pool.0.is_empty());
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
        assert_eq!(announce(&mut actor, &url, 1).await?, [0, 1, 0]);
        assert_eq!(announce(&mut actor, &url, 2).await?, [1, 1, 1]);
        R::Ok(())
    };
    run_with_server(serve, run).await?;
    Ok(())
}
