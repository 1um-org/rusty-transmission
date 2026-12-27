use super::*;
use crate::seams::ManualClock;
use crate::session::actor::Completion;
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use crate::spawner::DiskJobKind;
use std::time::Duration;

type R = Result<(), Box<dyn std::error::Error>>;

fn field(json: &str, key: &str) -> Option<u64> {
    let tail = json.split(&format!("\"{key}\":")).nth(1)?;
    let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn agy08_idle_peer_info_timer_prunes_removed_log() -> R {
    let clock = crate::seams::ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "agy08")?;
    actor.removed.push(1, clock.now_millis() / 1000);
    clock.advance(std::time::Duration::from_secs(65));
    tokio::time::advance(std::time::Duration::from_secs(61)).await;
    actor.on_timer()?;
    assert!(actor.removed.by_age.is_empty());
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn live_actor_path_reports_nonzero_counters() -> R {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "tel01")?;
    actor.work.disk(
        DiskJobKind::Read,
        || 1u8,
        |_| Completion::FreeSpaceRefresh(0),
    )?;
    actor.work.disk.wait_next().await;
    actor.inbox.state.open_files.get_cached(1, 0, false);
    actor.count_fault(IoFault::Verify);
    actor.tel().verify_enqueued += 1;
    actor.set_pool_throttled(true);
    tokio::time::advance(Duration::from_millis(30)).await;
    actor.set_pool_throttled(false);
    let armed = Instant::now();
    tokio::time::advance(Duration::from_millis(40)).await;
    actor.note_tick_lag(armed);
    let json = actor.telemetry_json(&RpcTelemetrySnapshot::default());
    for key in [
        "tick_lag_max_ms",
        "disk_pool_throttled_trips",
        "disk_pool_throttled_ms",
        "verify_enqueued",
        "open_files_misses",
    ] {
        assert!(field(&json, key).is_some_and(|v| v > 0), "{key}: {json}");
    }
    assert_eq!(field(&json, "torrents_total"), Some(0));
    assert!(actor.work.disk.stats().jobs_by_kind.iter().sum::<u64>() > 0);
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn telemetry_json_command_drains_all_six_engine_sections() -> R {
    use crate::discovery::announcer::AnnounceEvent;
    use crate::error::EngineError;
    use crate::net::telemetry::NetCounters;
    use crate::peer::handshake::HandshakeCrypto;
    use crate::peer::handshake::mse::RetryPlan;
    use crate::peer::{PeerDirection, TransportKind};
    use crate::seams::HookOutcome;
    use crate::session::EngineCommand;
    use crate::torrent::TorrentId;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use tr_codec::InfoHash;
    use tr_codec::json::{Value, parse};

    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "tel_all6")?;
    // Reactor & disk + hook + preserve_resume
    actor.record_hook_outcome(HookOutcome {
        ran: true,
        timed_out: true,
        nonzero: true,
    });
    let h = InfoHash::from_bytes([7; 20]);
    actor.inbox.state.enter_preserve_resume(h);
    actor.inbox.state.clear_preserve_resume(&h);
    actor.inbox.state.tel.skipped(true);
    actor.tel().tamper_detected += 1;
    // Transport + MSE + Swarm + Strikes
    actor.network.manager.register_torrent(TorrentId(1), None);
    actor
        .network
        .manager
        .set_torrent_state(TorrentId(1), true, false);
    let ip = IpAddr::V4(Ipv4Addr::new(10, 0, 0, 9));
    let addr = SocketAddr::new(ip, 6881);
    actor.network.manager.accept_connection(
        TorrentId(1),
        addr,
        TransportKind::Tcp,
        PeerDirection::Inbound,
        &actor.inbox.state.blocklist,
    )?;
    actor
        .tel_aux
        .mse_counts
        .record_crypto(&HandshakeCrypto::Plaintext);
    actor
        .tel_aux
        .mse_counts
        .record_handshake_failure(false, crate::stats::telemetry::HandshakeFailReason::IoOther);
    actor
        .tel_aux
        .mse_counts
        .record_handshake_failure(true, crate::stats::telemetry::HandshakeFailReason::Eof);
    actor.network.manager.note_pre_admission_reject(
        crate::stats::telemetry::PreAdmissionRejectReason::PendingDialRace,
    );
    actor.tel_aux.mse_counts.record_retry(
        TransportKind::Tcp,
        Some(RetryPlan::RetryPlain {
            transport: TransportKind::Tcp,
        }),
    );
    actor
        .network
        .manager
        .telemetry_mut()
        .note_block(16_384, true);
    actor.network.manager.telemetry_mut().note_uploaded(8_192);
    actor
        .network
        .manager
        .telemetry_mut()
        .note_piece_hash(true, 16_384);
    actor
        .network
        .manager
        .telemetry_mut()
        .note_piece_hash(false, 16_384);
    actor.network.manager.telemetry_mut().note_speed(2048, 1024);
    for _ in 0..3 {
        actor.network.strikes.record_strike(
            ip,
            100,
            crate::session::peer_strikes::StrikeReason::Wire,
        );
    }
    // Discovery + NetworkPrivacy + Blocklist
    let hash = InfoHash::from_bytes([1; 20]);
    let list = tr_codec::metainfo::AnnounceList::from_tiers(&[vec![
        "http://tracker.example/tr".to_owned(),
    ]]);
    let now = actor.inbox.seams.clock.now_unix();
    let ann = &mut actor.network.discovery.announcer;
    ann.register(hash, &list, now);
    ann.queue_event(hash, AnnounceEvent::Started, now);
    let due = ann.tick(now).announces.pop().ok_or("due announce")?;
    ann.note_announce(&due, true, 12);
    ann.note_udp_connect_coalesced(3);
    ann.note_http(
        true,
        &Err(crate::net::telemetry::SsrfBlockReason::PrivateAddress.into_error()),
    );
    ann.note_webseed_backoff();
    actor
        .work
        .webseeds
        .record_error(crate::peer::webseed::WebseedErrorReason::Timeout);
    let mut net = NetCounters::default();
    net.set_degraded_window(true);
    net.dns(true, true);
    net.dns_neg_hit();
    net.dns(false, false);
    net.tracker_err();
    net.pool(true);
    net.pool_for(true, true);
    net.pool_for(true, false);
    net.pool_retry_ok();
    net.pool_idle_age(Duration::from_millis(20_000));
    net.proxy(true);
    net.vpn_rollback();
    net.vpn_setting_watch(&EngineError::PrivacyBlocked("setting is locked".into()));
    actor.network.discovery.announcer.net_counters().merge(&net);
    actor.inbox.state.blocklist.note_hit();
    actor.inbox.state.blocklist.note_reload(true);
    let mut meta = crate::session::on_peer::PeerBook::sample_meta(9, false);
    meta.piece_count = 2;
    meta.pieces = vec![[9; 20]; 2];
    meta.total_size = 32_768;
    if let Some(f) = meta.files.first_mut() {
        f.length = 32_768;
        f.end_piece = 2;
    }
    let tor_h = meta.info_hash.ok_or("hash")?;
    let dl = _tmp.0.join("downloads").to_string_lossy().into_owned();
    let tid = actor
        .inbox
        .state
        .torrents
        .add(crate::session::on_peer::PeerBook::add_params(
            tor_h,
            Some(meta),
            &dl,
            now,
        ))?;
    if let Some(entry) = actor.inbox.state.torrents.torrents.get_mut(&tid) {
        entry.torrent.completed_blocks.set(0, true);
    }
    actor.fold_dht_detail(
        Some(crate::discovery::dht::DhtTelemetryDetail {
            inbound_queries: 7,
            inbound_rate_limit_drops: 2,
            outbound_queries: 11,
            outbound_timeouts: 3,
            outbound_rate_limit_drops: 4,
            ..Default::default()
        }),
        false,
    );
    let (tx, rx) = tokio::sync::oneshot::channel();
    actor
        .on_command(EngineCommand::TelemetryJson(Box::default(), tx))
        .await;
    let body = rx.await??;
    let v = parse(body.as_bytes())?;
    let u = |ptr: &str| v.pointer(ptr).and_then(Value::as_u64);
    assert_eq!(u("/meta/schema_version"), Some(2));
    assert_eq!(u("/reactor_disk/hook_runs"), Some(1));
    assert_eq!(u("/reactor_disk/hook_timeouts"), Some(1));
    assert_eq!(u("/reactor_disk/hook_nonzero"), Some(1));
    assert_eq!(u("/reactor_disk/preserve_resume_enters"), Some(1));
    assert_eq!(u("/reactor_disk/preserve_resume_clears"), Some(1));
    assert_eq!(u("/reactor_disk/preserve_resume_skips"), Some(1));
    assert_eq!(u("/transport/accepts_tcp"), Some(1));
    assert_eq!(u("/transport/peers_peak"), Some(1));
    assert_eq!(u("/transport/mse_plain"), Some(1));
    assert_eq!(u("/transport/mse_failed"), Some(1));
    assert_eq!(u("/transport/plain_failed"), Some(1));
    assert_eq!(u("/transport/mse_failed_by_reason/3"), Some(1));
    assert_eq!(u("/transport/plain_failed_by_reason/0"), Some(1));
    assert_eq!(u("/transport/pre_admission_rejects_by_reason/1"), Some(1));
    assert_eq!(u("/transport/mse_to_plain_fallbacks"), Some(1));
    assert_eq!(u("/swarm/downloaded_bytes"), Some(16_384));
    assert_eq!(u("/swarm/uploaded_bytes"), Some(8_192));
    assert_eq!(u("/swarm/endgame_blocks"), Some(1));
    assert_eq!(u("/swarm/piece_hash_ok"), Some(1));
    assert_eq!(u("/swarm/piece_hash_fail"), Some(1));
    assert_eq!(u("/swarm/corrupt_bytes"), Some(16_384));
    assert_eq!(u("/swarm/strikes_issued"), Some(3));
    assert_eq!(u("/swarm/peers_banned"), Some(1));
    assert_eq!(u("/swarm/speed_down_peak_bps"), Some(2048));
    assert_eq!(u("/swarm/speed_up_peak_bps"), Some(1024));
    assert_eq!(u("/discovery/tracker_http_ok"), Some(1));
    assert_eq!(u("/discovery/tracker_udp_connect_coalesced"), Some(3));
    assert_eq!(u("/discovery/tracker_latency_ok_ms_buckets/2"), Some(1));
    assert_eq!(u("/discovery/dht_inbound_queries"), Some(7));
    assert_eq!(u("/discovery/dht_inbound_rate_limit_drops"), Some(2));
    assert_eq!(u("/discovery/dht_outbound_queries"), Some(11));
    assert_eq!(u("/discovery/dht_outbound_timeouts"), Some(3));
    assert_eq!(u("/discovery/dht_outbound_rate_limit_drops"), Some(4));
    assert_eq!(u("/discovery/webseed_errors_by_reason/1"), Some(1));
    assert_eq!(u("/discovery/webseed_err"), Some(1));
    assert_eq!(u("/discovery/webseed_backoffs"), Some(1));
    assert_eq!(u("/discovery/blocklist_hits"), Some(1));
    assert_eq!(u("/discovery/blocklist_reload_ok"), Some(1));
    assert_eq!(u("/network_privacy/dns_hits"), Some(1));
    assert_eq!(u("/network_privacy/dns_neg_hits"), Some(1));
    assert_eq!(u("/network_privacy/dns_err_degraded"), Some(1));
    assert_eq!(u("/network_privacy/tracker_err_degraded"), Some(1));
    assert_eq!(u("/network_privacy/http_pool_hits"), Some(2));
    assert_eq!(u("/network_privacy/http_pool_misses"), Some(1));
    assert_eq!(u("/network_privacy/http_pool_retry_ok"), Some(1));
    assert_eq!(u("/network_privacy/http_pool_https_hits"), Some(1));
    assert_eq!(u("/network_privacy/http_pool_https_misses"), Some(1));
    assert_eq!(
        u("/network_privacy/http_pool_idle_age_ms_buckets/3"),
        Some(1)
    );
    assert_eq!(u("/network_privacy/proxy_connect_ok"), Some(1));
    assert_eq!(u("/network_privacy/vpn_strict_rebind_rollbacks"), Some(1));
    assert_eq!(u("/network_privacy/vpn_strict_setting_locks"), Some(1));
    assert_eq!(u("/network_privacy/ssrf_blocks_by_reason/5"), Some(1));
    assert!(u("/process/mem_metainfo_bytes").is_some_and(|n| n > 0));
    assert!(u("/process/mem_torrent_buffers_bytes").is_some_and(|n| n > 0));
    Ok(())
}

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
