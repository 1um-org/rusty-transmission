use super::*;
use crate::session::actor::actor_work::Completion;

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn webseed_bytes_exclude_the_limiter_charge_of_cancelled_and_failed_fetches() -> R {
    // 9091 is the local RPC port: SSRF refuses it before any socket is opened.
    for cancel in [true, false] {
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "ws-payload")?;
        let mut task = webseed_task(&mut actor)?;
        task.url = "http://127.0.0.1:9091/f".into();
        let job = actor.fetch_job(task.url.clone(), HeaderMap::new(), None)?;
        actor.network.http_cancel.send_replace(cancel);
        assert!(actor.spawn_http(Operation::Webseed(task), job));
        let Some(Completion::Http(done)) = actor.work.completed.recv().await else {
            return Err("expected an HTTP completion".into());
        };
        let Operation::Webseed(task) = &done.operation else {
            return Err("expected a webseed operation".into());
        };
        let charged = if cancel {
            task.requested_bytes()
        } else {
            16_384
        };
        assert_eq!(task.transferred, charged, "cancel={cancel}");
        actor.finish_http(*done);
        let mut t = crate::stats::telemetry::Telemetry::default();
        actor.network.discovery.announcer.drain_telemetry(&mut t);
        let d = t.discovery;
        assert_eq!((d.webseed_err, d.webseed_bytes), (1, 0), "cancel={cancel}");
    }
    // Completed blocks of a batch that failed later still count, and only those.
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "ws-partial")?;
    let mut task = webseed_task(&mut actor)?;
    task.url = "http://127.0.0.1:9091/f".into();
    let job = actor.fetch_job(task.url.clone(), HeaderMap::new(), None)?;
    assert!(actor.spawn_http(Operation::Webseed(task), job));
    let Some(Completion::Http(mut done)) = actor.work.completed.recv().await else {
        return Err("expected an HTTP completion".into());
    };
    done.net.webseed_payload_bytes = 7;
    actor.finish_http(*done);
    let mut t = crate::stats::telemetry::Telemetry::default();
    actor.network.discovery.announcer.drain_telemetry(&mut t);
    assert_eq!(t.discovery.webseed_bytes, 7);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn only_a_validated_206_counts_as_webseed_payload() -> R {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let good = "206 Partial Content\r\nContent-Range: bytes 0-16383/16384";
    for (head, length, bytes) in [(good, 16_384, 16_384), ("404 Not Found", 9, 0)] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "ws-206")?;
        let mut task = webseed_task(&mut actor)?;
        task.url = format!("http://{}/f", listener.local_addr()?);
        let mut job = actor.fetch_job(task.url.clone(), HeaderMap::new(), None)?;
        let (profile, env) = (PrivacyProfile::UpstreamCompat, job.env.clone());
        job.policy = SsrfPolicy::new(profile, Some(true), false, 9091, &env)?;
        assert!(actor.spawn_http(Operation::Webseed(task), job));
        let server = async {
            let mut stream = listener.accept().await?.0;
            let mut request = [0; 4096];
            let _ = stream.read(&mut request).await?;
            let head = format!("HTTP/1.1 {head}\r\nContent-Length: {length}\r\n\r\n");
            stream.write_all(head.as_bytes()).await?;
            stream.write_all(&vec![b'a'; length]).await?;
            Ok::<_, std::io::Error>(stream)
        };
        let (stream, done) = tokio::join!(server, actor.work.completed.recv());
        let (_stream, Some(Completion::Http(done))) = (stream?, done) else {
            return Err("expected an HTTP completion".into());
        };
        actor.finish_http(*done);
        let mut t = crate::stats::telemetry::Telemetry::default();
        actor.network.discovery.announcer.drain_telemetry(&mut t);
        assert_eq!(t.discovery.webseed_bytes, bytes, "{head}");
    }
    Ok(())
}
