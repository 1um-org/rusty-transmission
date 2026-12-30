//! Exact-delta tests for fault, open-file, throttle, proc-sample, verify and seed counters.

use super::*;
use crate::disk::open_files::{LayoutCache, OpenFileRequest, OpenFiles};
use crate::disk::{ConfinedDir, prealloc::Preallocation};
use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::seams::{ManualClock, PrivacyProfile};
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use crate::session::actor::actor_work::{UploadBatchDone, UploadWorker};
use crate::session::cmd_torrent::DiskWorker;
use crate::torrent::{Torrent, TorrentState, state::TorrentEntry};
use tr_codec::InfoHash;
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

type R = Result<(), Box<dyn std::error::Error>>;

fn json_field(actor: &mut SessionActor, key: &str) -> Option<u64> {
    let json = actor.telemetry_json(&RpcTelemetrySnapshot::default());
    let tail = json.split(&format!("\"{key}\":")).nth(1)?;
    let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

fn faults(actor: &mut SessionActor, fault: IoFault) -> u64 {
    actor
        .tel()
        .io_faults_by_kind
        .get(fault.index())
        .copied()
        .unwrap_or(0)
}

fn running_entry(tag: u8, id: u64) -> Result<TorrentEntry, Box<dyn std::error::Error>> {
    let files = ["a.bin", "b.bin"]
        .iter()
        .enumerate()
        .map(|(i, p)| TorrentFile {
            path: (*p).into(),
            length: 16_384,
            begin_piece: i as u32,
            end_piece: i as u32 + 1,
            is_pad: false,
        });
    let m = TorrentMetainfo {
        info_hash: Some(InfoHash::from_bytes([tag; 20])),
        name: "pair".into(),
        piece_size: 16_384,
        piece_count: 2,
        pieces: vec![[1; 20], [2; 20]],
        total_size: 32_768,
        files: files.collect(),
        ..TorrentMetainfo::default()
    };
    let t = Torrent::from_metainfo(TorrentId(id), m)?;
    let mut e = TorrentEntry::new(t, "/dl".into(), None, 10);
    e.torrent.state = TorrentState::Running;
    Ok(e)
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn wire_disk_and_read_faults_count_exactly_once() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "tel_fault")?;
    let before = faults(&mut actor, IoFault::Write);
    let err = EngineError::Io(std::io::Error::other("disk full"));
    actor.fail_wire_disk(TorrentId(1), Vec::new(), Vec::new(), IoFault::Write, &err);
    assert_eq!(faults(&mut actor, IoFault::Write) - before, 1);
    let id = TorrentId(5);
    actor
        .inbox
        .state
        .torrents
        .torrents
        .insert(id, running_entry(5, 5)?);
    let peer = PeerConnectionId(9);
    actor.network.peers_by_id.insert(peer, id);
    let before = faults(&mut actor, IoFault::Read);
    let req = BlockRequest {
        piece: 0,
        offset: 0,
        length: 16_384,
    };
    actor.finish_upload(peer, req, Err(err));
    assert_eq!(faults(&mut actor, IoFault::Read) - before, 1);
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn open_file_counters_stay_monotonic_across_worker_lifecycle() -> R {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "tel_open")?;
    let root = ConfinedDir::open_root(tmp.0.join("downloads"), PrivacyProfile::UpstreamCompat)?;
    std::fs::write(tmp.0.join("downloads").join("a"), b"x")?;
    let open_a = |f: &mut OpenFiles, idx: u32| {
        let request = OpenFileRequest {
            root: &root,
            path: std::path::Path::new("a"),
            writable: false,
            expected_len: 1,
            preallocation: Preallocation::None,
            profile: PrivacyProfile::UpstreamCompat,
        };
        f.get_or_open(1, idx, request).map(|_| ())
    };
    let new_worker = || UploadWorker {
        files: OpenFiles::new(),
        layouts: LayoutCache::new(),
        fd_epoch: 0,
    };
    let mut last = 0;
    let mut check = |a: &mut SessionActor| {
        a.sync_disk_stats();
        let p = &a.telemetry.process;
        let sum = p.open_files_hits + p.open_files_misses + p.open_files_evict_idle;
        assert!(sum >= last, "counters moved backwards");
        last = sum;
    };
    // Reactor cache miss, idle upload worker, DiskWorker miss and one in-flight worker.
    actor.inbox.state.open_files.get_cached(1, 0, false);
    let mut idle = new_worker();
    open_a(&mut idle.files, 0)?;
    actor.work.upload_workers.push(idle);
    let mut dw = DiskWorker::new();
    open_a(dw.files_mut(), 1)?;
    actor.work.disk_workers.push(dw);
    open_a(&mut actor.inbox.state.open_files, 2)?;
    actor.tel_aux.inflight_open = 2;
    check(&mut actor);
    let p = &actor.telemetry.process;
    assert_eq!((p.open_files_now, p.open_files_peak), (5, 5));
    assert_eq!(
        p.open_files_misses, 4,
        "reactor + worker + DiskWorker misses"
    );
    // A checked-out worker errors (None), another is dropped because the pool is full.
    let epoch = actor.work.fd_epoch;
    let done = |worker| UploadBatchDone {
        items: Vec::new(),
        worker,
        epoch,
        open_at_checkout: 2,
    };
    actor.finish_upload_batch(done(None));
    assert_eq!(actor.tel_aux.inflight_open, 0);
    actor.work.upload_workers.push(new_worker());
    let mut extra = new_worker();
    extra.files.get_cached(7, 7, false);
    actor.finish_upload_batch(done(Some(extra)));
    check(&mut actor);
    assert_eq!(
        actor.telemetry.process.open_files_misses, 5,
        "dropped worker folded first"
    );
    // Pruning clears idle DiskWorkers only after folding them.
    let mut dw = DiskWorker::new();
    dw.files_mut().get_cached(8, 8, false);
    actor.work.disk_workers.push(dw);
    let (work, state, tel) = (
        &mut actor.work,
        &mut actor.inbox.state,
        &mut actor.telemetry,
    );
    work.prune_idle(&mut state.open_files, &mut tel.process);
    assert!(actor.work.disk_workers.is_empty());
    check(&mut actor);
    assert_eq!(actor.telemetry.process.open_files_misses, 6);
    // Peak reflects the simultaneous maximum, not a sum of per-cache lifetime peaks.
    assert_eq!(actor.telemetry.process.open_files_peak, 5);
    assert!(actor.telemetry.process.open_files_now < 5);
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn proc_sampling_coalesces_and_json_does_not_block() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "tel_proc")?;
    let pending = actor.work.pending;
    actor.schedule_proc_sample(true);
    actor.schedule_proc_sample(true);
    actor.schedule_proc_sample(false);
    assert!(actor.tel_aux.proc_sampling);
    assert_eq!(
        actor.work.pending,
        pending + 1,
        "one job despite three calls"
    );
    let ev = actor.work.completed.recv().await.ok_or("completion")?;
    actor.work.pending -= 1;
    actor.on_completion(ev).await;
    assert!(!actor.tel_aux.proc_sampling && actor.tel_aux.proc_sampled_at.is_some());
    // Within one second a non-forced request (as `telemetry_json` makes) schedules nothing.
    let _ = actor.telemetry_json(&RpcTelemetrySnapshot::default());
    assert_eq!(actor.work.pending, pending);
    tokio::time::advance(Duration::from_secs(2)).await;
    actor.schedule_proc_sample(false);
    assert_eq!(actor.work.pending, pending + 1);
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn throttle_edges_count_without_timer_and_export_does_not_double_count() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "tel_thr")?;
    actor.set_pool_throttled(true);
    actor.set_pool_throttled(true);
    tokio::time::advance(Duration::from_millis(30)).await;
    actor.set_pool_throttled(false);
    let t = actor.tel();
    assert_eq!(
        (t.disk_pool_throttled_trips, t.disk_pool_throttled_ms),
        (1, 30)
    );
    actor.set_pool_throttled(true);
    tokio::time::advance(Duration::from_millis(40)).await;
    assert_eq!(json_field(&mut actor, "disk_pool_throttled_ms"), Some(70));
    tokio::time::advance(Duration::from_millis(10)).await;
    actor.set_pool_throttled(false);
    let t = actor.tel();
    assert_eq!(
        (t.disk_pool_throttled_trips, t.disk_pool_throttled_ms),
        (2, 80)
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn running_partial_seed_counts_as_seeding() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "tel_seed")?;
    let mut e = running_entry(3, 3)?;
    e.torrent.completed_blocks.set(0, true);
    e.resume.dnd = vec![false, true];
    actor.inbox.state.torrents.torrents.insert(TorrentId(3), e);
    let mut leech = running_entry(4, 4)?;
    leech.torrent.completed_blocks.set(0, true);
    actor
        .inbox
        .state
        .torrents
        .torrents
        .insert(TorrentId(4), leech);
    let m = actor.torrent_counts();
    assert_eq!((m.torrents_seeding, m.torrents_downloading), (1, 1));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn added_hooks_past_64_all_reach_telemetry_and_full_queue_skips() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "tel_hook")?;
    let recorder = crate::seams::HookRecorder::default();
    actor.inbox.seams.hooks = crate::seams::HookMode::DryRun(recorder.clone());
    actor.inbox.config.allow_scripts = true;
    let obj = actor
        .inbox
        .config
        .raw_settings
        .as_object_mut()
        .ok_or("obj")?;
    obj.insert("script_torrent_added_enabled".into(), true.into());
    obj.insert("script_torrent_added_filename".into(), "/bin/echo".into());
    let hash = InfoHash::from_bytes([3; 20]);
    actor
        .inbox
        .state
        .torrents
        .add(crate::torrent::lifecycle::AddTorrentParams {
            info_hash: hash,
            metainfo: None,
            resume_bytes: None,
            is_new_torrent: true,
            ctor_paused: Some(true),
            download_dir: "/dl".into(),
            incomplete_dir: None,
            now_unix: 0,
            has_local_data_override: None,
        })?;
    (0..80).for_each(|_| actor.submit_added_hook(hash));
    for _ in 0..80 {
        if let Some(d) = &mut actor.work.dns
            && d.has_active()
        {
            d.wait_next().await;
        }
        let done = actor.work.completed.recv().await.ok_or("completion")?;
        actor.work.pending = actor.work.pending.saturating_sub(1);
        actor.on_completion(done).await;
    }
    assert_eq!(actor.tel().hook_runs, 80);
    assert_eq!(recorder.drain()?.len(), 80);
    actor.work.pending = crate::session::actor::WORK_CAPACITY;
    actor.submit_added_hook(hash);
    assert!(recorder.drain()?.is_empty());
    actor.record_hook_outcome(Default::default());
    assert_eq!(actor.tel().hook_runs, 80);
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn wire_piece_hash_read_bytes_folds_into_reactor_and_logical_reads() -> R {
    use crate::session::actor::actor_transfer::WireDiskDone;
    use crate::session::cmd_torrent::WireDiskItem;
    use tokio::sync::oneshot;

    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "tel_hash_read")?;
    let item = WireDiskItem {
        id: TorrentId(99),
        writes: Vec::new(),
        pieces: Ok(Vec::new()),
        piece_hash_read_bytes: 49_152,
        moved_to: None,
        file_stamps: Vec::new(),
    };
    let (sent, finished) = std::sync::mpsc::channel();
    assert!(sent.send(item).is_ok());
    let (tx, rx) = oneshot::channel();
    assert!(tx.send(DiskWorker::new()).is_ok());
    let done = WireDiskDone::receive(
        Ok(rx),
        finished,
        vec![(TorrentId(99), Vec::new(), vec![0])],
        0,
    )
    .await;
    actor.work.wire_disk_active = 1;
    actor.finish_wire_disk(done);
    assert_eq!(actor.tel().piece_hash_read_bytes, 49_152);
    assert_eq!(actor.telemetry.process.logical_disk_read_bytes, 49_152);
    assert_eq!(
        json_field(&mut actor, "piece_hash_read_bytes"),
        Some(49_152)
    );
    Ok(())
}
