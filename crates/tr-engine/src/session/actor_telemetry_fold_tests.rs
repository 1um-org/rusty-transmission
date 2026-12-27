//! DHT counter folding and process sampling.

use super::*;

#[test]
fn fold_dht_accumulates_across_rebind_and_clears_node_gauge() {
    use crate::discovery::dht::{DhtHandle, DhtTelemetrySnapshot};
    use crate::session::actor::actor_telemetry::sync::fold_dht;
    use crate::stats::telemetry::Telemetry;
    let (mut tel, mut seen) = (Telemetry::default(), DhtTelemetrySnapshot::default());
    let (wtx1, wrx1) = tokio::sync::watch::channel(DhtTelemetrySnapshot {
        nodes_now: 5,
        queries_sent: 10,
        queries_ok: 4,
        queries_timeout: 2,
        rate_limit_drops: 1,
        peers_found: 3,
    });
    let h1 = DhtHandle::from_watch(wrx1);
    fold_dht(&mut tel, &mut seen, Some(&h1), false);
    assert_eq!(
        (tel.discovery.dht_nodes_now, tel.discovery.dht_queries_sent),
        (5, 10)
    );
    wtx1.send_replace(DhtTelemetrySnapshot {
        nodes_now: 7,
        queries_sent: 14,
        queries_ok: 6,
        queries_timeout: 3,
        rate_limit_drops: 1,
        peers_found: 5,
    });
    fold_dht(&mut tel, &mut seen, Some(&h1), true);
    assert_eq!(
        (tel.discovery.dht_nodes_now, tel.discovery.dht_queries_sent),
        (0, 14)
    );
    let (_wtx2, wrx2) = tokio::sync::watch::channel(DhtTelemetrySnapshot {
        nodes_now: 2,
        queries_sent: 3,
        queries_ok: 1,
        ..Default::default()
    });
    fold_dht(
        &mut tel,
        &mut seen,
        Some(&DhtHandle::from_watch(wrx2)),
        false,
    );
    assert_eq!(
        (
            tel.discovery.dht_nodes_now,
            tel.discovery.dht_queries_sent,
            tel.discovery.dht_queries_ok,
        ),
        (2, 17, 7)
    );
}

#[tokio::test(flavor = "current_thread")]
async fn failed_proc_sample_keeps_last_good_sample() -> R {
    use crate::stats::proc::ProcSample;
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "tel_proc")?;
    let good = ProcSample {
        rss_kib: 5,
        fds_now: 7,
        threads_now: 3,
        ..Default::default()
    };
    actor.finish_proc_sample(Some(good));
    actor.finish_proc_sample(None);
    let p = &actor.telemetry.process;
    assert_eq!((p.rss_kib_now, p.fds_now, p.threads_now), (5, 7, 3));
    Ok(())
}
