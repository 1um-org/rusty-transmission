//! Unit tests for Wave-A1 telemetry hooks: monotonic boot/uptime, cfg knobs, cache/pool, busy_ms, 48h rings.

use super::*;
use crate::disk::cache::{BLOCK_SIZE, BlockCache};
use crate::seams::{ClockMode, ManualClock};
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use bytes::Bytes;
use std::time::Duration;
use tr_codec::json::{Value, parse};

type R = Result<(), Box<dyn std::error::Error>>;

fn u64_at(v: &Value, ptr: &str) -> Option<u64> {
    v.pointer(ptr).and_then(Value::as_u64)
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn boot_unix_s_and_uptime_stay_monotonic_across_stats_clear() -> R {
    let clock = ManualClock::new(1_700_000_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "tel_boot")?;
    let boot_s = 1_700_000_000u64;

    tokio::time::advance(Duration::from_secs(12)).await;
    clock.advance(Duration::from_secs(12));
    let v1 = parse(
        actor
            .telemetry_json(&RpcTelemetrySnapshot::default())
            .as_bytes(),
    )?;
    assert_eq!(u64_at(&v1, "/meta/boot_unix_s"), Some(boot_s));
    assert_eq!(u64_at(&v1, "/meta/uptime_s"), Some(12));
    assert_eq!(u64_at(&v1, "/meta/captured_unix_s"), Some(boot_s + 12));

    // Clearing session stats and stepping the wall clock backwards must not reset boot/uptime.
    actor
        .inbox
        .state
        .stats
        .clear(&ClockMode::Manual(clock.clone()));
    clock.set_millis(1_600_000_000_000);
    tokio::time::advance(Duration::from_secs(8)).await;
    let v2 = parse(
        actor
            .telemetry_json(&RpcTelemetrySnapshot::default())
            .as_bytes(),
    )?;
    assert_eq!(u64_at(&v2, "/meta/boot_unix_s"), Some(boot_s));
    assert_eq!(u64_at(&v2, "/meta/uptime_s"), Some(20));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn meta_cfg_knobs_and_encryption_modes_reflect_settings() -> R {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "tel_cfg")?;
    let obj = actor
        .inbox
        .config
        .raw_settings
        .as_object_mut()
        .ok_or("settings obj")?;
    obj.insert("peer_limit_global".into(), 320u64.into());
    obj.insert("peer_limit_per_torrent".into(), 64u64.into());
    obj.insert("cache_size_mib".into(), 16u64.into());
    obj.insert("upload_slots_per_torrent".into(), 10u64.into());
    obj.insert("utp_enabled".into(), false.into());
    obj.insert("dht_enabled".into(), true.into());
    obj.insert("encryption".into(), "allowed".into());
    let v = parse(
        actor
            .telemetry_json(&RpcTelemetrySnapshot::default())
            .as_bytes(),
    )?;
    assert_eq!(u64_at(&v, "/meta/cfg_peer_limit_global"), Some(320));
    assert_eq!(u64_at(&v, "/meta/cfg_peer_limit_per_torrent"), Some(64));
    assert_eq!(u64_at(&v, "/meta/cfg_cache_size_mib"), Some(16));
    assert_eq!(u64_at(&v, "/meta/cfg_upload_slots_per_torrent"), Some(10));
    assert_eq!(u64_at(&v, "/meta/cfg_encryption_mode"), Some(0));
    assert_eq!(u64_at(&v, "/meta/cfg_utp_enabled"), Some(0));
    assert_eq!(u64_at(&v, "/meta/cfg_dht_enabled"), Some(1));

    for (enc, want) in [("preferred", 1u64), ("required", 2u64)] {
        actor
            .inbox
            .config
            .raw_settings
            .as_object_mut()
            .ok_or("obj")?
            .insert("encryption".into(), enc.into());
        let v = parse(
            actor
                .telemetry_json(&RpcTelemetrySnapshot::default())
                .as_bytes(),
        )?;
        assert_eq!(u64_at(&v, "/meta/cfg_encryption_mode"), Some(want), "{enc}");
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn block_cache_and_pool_metrics_stay_monotonic_across_resize_and_replace() -> R {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "tel_cache")?;
    let bs = BLOCK_SIZE as u64;
    let state = &mut actor.inbox.state;
    state
        .cache
        .insert_block(&mut state.blocks, 1, 0, Bytes::from(vec![1u8; BLOCK_SIZE]))?;
    state
        .cache
        .insert_block(&mut state.blocks, 1, 1, Bytes::from(vec![2u8; BLOCK_SIZE]))?;
    let evicted = state.cache.take_evictable(|_| false).ok_or("evictable")?;
    for (_, buf) in evicted.1 {
        state.blocks.reclaim(buf);
    }
    let v1 = parse(
        actor
            .telemetry_json(&RpcTelemetrySnapshot::default())
            .as_bytes(),
    )?;
    assert_eq!(u64_at(&v1, "/reactor_disk/block_cache_bytes_now"), Some(0));
    assert_eq!(
        u64_at(&v1, "/reactor_disk/block_cache_bytes_peak"),
        Some(2 * bs)
    );
    assert_eq!(u64_at(&v1, "/reactor_disk/block_cache_evictions"), Some(2));
    assert!(
        u64_at(&v1, "/reactor_disk/block_pool_spare_bytes").is_some_and(|n| n >= 2 * bs),
        "expected reclaimed spare slabs"
    );

    // Resizing or replacing the BlockCache must keep peak & eviction totals monotonic.
    actor.inbox.state.cache.set_max_bytes(0);
    actor.inbox.state.cache = BlockCache::new(BLOCK_SIZE);
    let v2 = parse(
        actor
            .telemetry_json(&RpcTelemetrySnapshot::default())
            .as_bytes(),
    )?;
    assert_eq!(
        u64_at(&v2, "/reactor_disk/block_cache_bytes_peak"),
        Some(2 * bs)
    );
    assert_eq!(u64_at(&v2, "/reactor_disk/block_cache_evictions"), Some(2));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn reactor_busy_ms_accumulates_sub_millisecond_work_and_48h_rings_export() -> R {
    let clock = ManualClock::new(360_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "tel_busy")?;
    // Two 600us active intervals must sum to 1200us => 1ms without truncation loss.
    let s1 = Instant::now();
    tokio::time::advance(Duration::from_micros(600)).await;
    actor.note_handler(crate::stats::telemetry::HandlerKind::Timer, s1, None);
    assert_eq!(actor.tel().reactor_busy_ms, 0);
    let s2 = Instant::now();
    tokio::time::advance(Duration::from_micros(600)).await;
    actor.note_handler(crate::stats::telemetry::HandlerKind::Timer, s2, None);
    assert_eq!(actor.tel().reactor_busy_ms, 1);

    // Record two proc samples in the same hour and verify 48h min/max + extended fields in JSON.
    let first = ProcSample {
        rss_kib: 100,
        rss_anon_kib: 80,
        rss_file_kib: 20,
        vm_hwm_kib: 150,
        vm_swap_kib: 4,
        ctxt_switches_voluntary: 11,
        ctxt_switches_nonvoluntary: 2,
        io_read_bytes: 512,
        io_write_bytes: 1024,
        ..Default::default()
    };
    let second = ProcSample {
        rss_kib: 250,
        rss_anon_kib: 210,
        rss_file_kib: 40,
        vm_hwm_kib: 260,
        ..first
    };
    actor.finish_proc_sample(Some(first));
    actor.finish_proc_sample(Some(second));
    let v = parse(
        actor
            .telemetry_json(&RpcTelemetrySnapshot::default())
            .as_bytes(),
    )?;
    assert_eq!(u64_at(&v, "/reactor_disk/reactor_busy_ms"), Some(1));
    assert_eq!(u64_at(&v, "/process/rss_anon_kib_now"), Some(210));
    assert_eq!(u64_at(&v, "/process/rss_anon_kib_peak"), Some(210));
    assert_eq!(u64_at(&v, "/process/rss_file_kib_now"), Some(40));
    assert_eq!(u64_at(&v, "/process/vm_hwm_kib"), Some(260));
    assert_eq!(u64_at(&v, "/process/vm_swap_kib_now"), Some(4));
    assert_eq!(u64_at(&v, "/process/ctxt_switches_voluntary"), Some(11));
    assert_eq!(u64_at(&v, "/process/ctxt_switches_nonvoluntary"), Some(2));
    assert_eq!(u64_at(&v, "/process/io_read_bytes"), Some(512));
    assert_eq!(u64_at(&v, "/process/io_write_bytes"), Some(1024));
    let slot = usize::try_from((360_000u64 / 3600) % 48).unwrap_or(0);
    assert_eq!(
        u64_at(&v, &format!("/process/rss_kib_48h_min/{slot}")),
        Some(100)
    );
    assert_eq!(
        u64_at(&v, &format!("/process/rss_kib_48h_max/{slot}")),
        Some(250)
    );
    Ok(())
}
#[tokio::test(start_paused = true)]
async fn actor_run_loop_records_select_arm_reactor_busy_microseconds() -> R {
    use crate::session::EngineCommand;
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "tel_run_busy")?;
    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::channel(8);
    let (close_tx, close_rx) = tokio::sync::oneshot::channel();
    actor.inbox.commands = cmd_rx;
    actor.inbox.close = close_rx;
    let completions = actor.work.completion.clone();
    let driver = async {
        for _ in 0..8 {
            let (tx, rx) = tokio::sync::oneshot::channel();
            cmd_tx
                .send((
                    std::time::Instant::now(),
                    EngineCommand::TelemetryJson(Box::default(), tx),
                ))
                .await
                .map_err(|_| "send")?;
            let _ = rx.await??;
        }
        let handler = async move {
            tokio::time::advance(Duration::from_millis(250)).await;
            let _ = close_tx.send(Instant::now());
        };
        completions
            .try_send(crate::session::actor::Completion::TestHandler(Box::pin(
                handler,
            )))
            .map_err(|_| "completion")?;
        Ok::<(), Box<dyn std::error::Error>>(())
    };
    let (mut actor, res) = tokio::join!(actor.run(), driver);
    assert_eq!(actor.tel().handler_wall_max_ms, 250);
    assert_eq!(
        actor.tel().slow_handlers_by_kind,
        [0, 0, 1, 0, 0, 0, 0, 0, 0, 0]
    );
    res?;
    assert!(
        actor.tel_aux.reactor_busy_us > 0,
        "expected nonzero select-arm busy microseconds"
    );
    assert!(actor.tel().reactor_wakeups >= 9);
    assert_eq!(actor.tel().reactor_empty_wakeups, 0);
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn poll_timed_excludes_suspended_await_time_from_reactor_busy() -> R {
    use crate::session::timers::poll_timed;
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "tel_poll_timed")?;
    let before = Instant::now();
    let (res, busy_us) = poll_timed(async {
        tokio::time::sleep(Duration::from_millis(500)).await;
        7u8
    })
    .await;
    assert_eq!(res, 7);
    assert!(before.elapsed() >= Duration::from_millis(500));
    actor.record_reactor_busy_us(busy_us);
    assert!(
        busy_us < 50_000,
        "500ms suspended await charged {busy_us}us"
    );
    assert!(
        actor.tel().reactor_busy_ms < 50,
        "500ms suspended await charged {}ms",
        actor.tel().reactor_busy_ms
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn slow_handler_is_attributed_even_when_it_only_waits() -> R {
    use crate::stats::telemetry::HandlerKind;
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "tel_slow_handler")?;
    for (kind, ms) in [
        (HandlerKind::Peer, 100),
        (HandlerKind::Command, 101),
        (HandlerKind::Dht, 250),
    ] {
        let from = Instant::now();
        tokio::time::advance(Duration::from_millis(ms)).await;
        actor.note_handler(kind, from, Some(0));
    }
    let t = actor.tel();
    assert_eq!(t.slow_handlers_by_kind, [0, 1, 0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!((t.handler_wall_max_ms, t.reactor_busy_ms), (250, 0));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn torrents_errored_splits_tracker_and_local_errors() -> R {
    use crate::discovery::{
        TrackerErrorKind,
        announcer::{AnnounceEvent, TrackerFailure},
    };
    use crate::session::on_peer::PeerBook;
    use tr_codec::metainfo::AnnounceList;

    let clock = ManualClock::new(200_000_000);
    let (mut actor, tmp) = make_actor(&clock, "tel_err_split")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let now = clock.now_millis() / 1000;
    let mut hashes = Vec::new();
    for tag in [1u8, 2, 3, 4] {
        let mut meta = PeerBook::sample_meta(tag, false);
        meta.piece_count = 1;
        meta.pieces = vec![[tag; 20]];
        meta.total_size = 16_384;
        if let Some(f) = meta.files.first_mut() {
            f.length = 16_384;
            f.end_piece = 1;
        }
        let hash = meta.info_hash.ok_or("hash")?;
        let id =
            actor
                .inbox
                .state
                .torrents
                .add(PeerBook::add_params(hash, Some(meta), &dl, now))?;
        hashes.push((id, hash));
    }
    let fail = || {
        Err(TrackerFailure {
            kind: TrackerErrorKind::TimedOut,
        })
    };
    let list = AnnounceList::from_tiers(&[vec!["http://tracker.example/tr".to_owned()]]);
    let mut rng = crate::seams::RngMode::Seeded(7);
    let [
        (_, _clean),
        (id_local, _),
        (_, h_tracker),
        (id_both, h_both),
    ] = <[_; 4]>::try_from(hashes).map_err(|_| "4 torrents")?;
    if let Some(e) = actor.inbox.state.torrents.torrents.get_mut(&id_local) {
        e.flags.local_error = Some("disk full".into());
    }
    if let Some(e) = actor.inbox.state.torrents.torrents.get_mut(&id_both) {
        e.flags.local_error = Some("permission denied".into());
    }
    for h in [h_tracker, h_both] {
        let ann = &mut actor.network.discovery.announcer;
        ann.register(h, &list, now);
        ann.queue_event(h, AnnounceEvent::Started, now);
        let due = ann
            .tick(now)
            .announces
            .into_iter()
            .find(|a| a.tier.info_hash == h)
            .ok_or("due")?;
        assert!(ann.finish_announce(&due, fail(), now, &mut rng));
    }
    let v = parse(
        actor
            .telemetry_json(&RpcTelemetrySnapshot::default())
            .as_bytes(),
    )?;
    assert_eq!(u64_at(&v, "/meta/torrents_total"), Some(4));
    assert_eq!(u64_at(&v, "/meta/torrents_errored"), Some(3));
    assert_eq!(u64_at(&v, "/meta/torrents_errored_local"), Some(2));
    assert_eq!(u64_at(&v, "/meta/torrents_errored_tracker"), Some(2));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn reactor_empty_wakeups_and_memory_attribution_gauges_report_counts() -> R {
    use crate::discovery::blocklist::IpRange;
    use crate::session::listeners::UdpIngress;
    use tr_codec::IpAddr as CodecIp;

    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "tel_wake_mem")?;
    assert!(!actor.on_timer_counted()?);
    assert!(!actor.on_udp_counted(UdpIngress::DeferredAcks)?);

    // Populate block_pool spare, peer_mgr candidate, and blocklist so memory gauges stay > 0.
    let buf = actor.inbox.state.blocks.allocate(16_384)?;
    actor.inbox.state.blocks.reclaim(buf.freeze());
    let range = IpRange {
        first: CodecIp::V4([10, 0, 0, 1]),
        second: CodecIp::V4([10, 0, 0, 2]),
    };
    actor.inbox.state.blocklist =
        crate::discovery::blocklist::Blocklist::try_from_codec_ranges(true, [range])?;
    actor
        .network
        .manager
        .register_torrent(crate::torrent::TorrentId(1), None);
    let addr = std::net::SocketAddr::from(([198, 51, 100, 7], 51413));
    let added = actor.network.manager.add_candidate(
        crate::torrent::TorrentId(1),
        addr,
        crate::peer::PeerSource::Pex,
        &actor.inbox.state.blocklist,
    )?;
    assert!(added);
    let v = parse(
        actor
            .telemetry_json(&RpcTelemetrySnapshot::default())
            .as_bytes(),
    )?;
    assert!(u64_at(&v, "/process/mem_block_pool_bytes").is_some_and(|n| n >= 16_384));
    assert!(u64_at(&v, "/process/mem_blocklist_bytes").is_some_and(|n| n > 0));
    assert!(u64_at(&v, "/process/mem_peer_mgr_bytes").is_some_and(|n| n > 0));
    assert_eq!(u64_at(&v, "/process/mem_peer_buffers_bytes"), Some(0));
    assert_eq!(u64_at(&v, "/process/mem_utp_bytes"), Some(0));
    assert_eq!(u64_at(&v, "/process/mem_torrent_resume_bytes"), Some(0));
    assert_eq!(u64_at(&v, "/process/mem_work_queues_bytes"), Some(0));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn memory_attribution_gauges_report_nonzero_for_utp_resume_and_work_queues() -> R {
    use crate::peer::PeerConnectionId;
    use crate::session::on_peer::PeerBook;

    let clock = ManualClock::new(200_000_000);
    let (mut actor, tmp) = make_actor(&clock, "tel_mem_nonzero")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let meta = PeerBook::sample_meta(5, false);
    let hash = meta.info_hash.ok_or("hash")?;
    let id = actor
        .inbox
        .state
        .torrents
        .add(PeerBook::add_params(hash, Some(meta), &dl, 0))?;
    if let Some(entry) = actor.inbox.state.torrents.torrents.get_mut(&id) {
        entry.resume.mtimes.push(1);
    }
    let addr = std::net::SocketAddr::from(([198, 51, 100, 8], 51413));
    actor.network.utp.set_enabled(true);
    actor.network.utp.connect(addr, 1)?;
    actor.work.pending_pieces.insert(id, vec![0, 1]);
    actor.network.peers_by_id.insert(PeerConnectionId(1), id);

    let v = parse(
        actor
            .telemetry_json(&RpcTelemetrySnapshot::default())
            .as_bytes(),
    )?;
    assert!(u64_at(&v, "/process/mem_utp_bytes").is_some_and(|n| n > 0));
    assert!(u64_at(&v, "/process/mem_torrent_resume_bytes").is_some_and(|n| n > 0));
    assert!(u64_at(&v, "/process/mem_work_queues_bytes").is_some_and(|n| n > 0));
    Ok(())
}
