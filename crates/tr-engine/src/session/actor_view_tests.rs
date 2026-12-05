#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use tokio::sync::{broadcast, mpsc, oneshot, watch};
use tr_codec::json::Value;
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
use tr_codec::types::InfoHash;

use crate::bandwidth::{BandwidthScope, Direction, PeerKey, TorrentBandwidth, TorrentKey};
use crate::disk::lock::acquire_config_lock;
use crate::log::LogRing;
use crate::seams::{
    ClockMode, EngineSeams, EnvMode, HookMode, HookRecorder, ManualClock, PrivacyProfile, RngMode,
    StorageRoots,
};
use crate::session::actor::SessionActor;
use crate::session::cmd_torrent::TorrentCommands;
use crate::session::init::StartupState;
use crate::session::{EngineConfig, EngineEvent, EngineInbox};
use crate::torrent::lifecycle::AddTorrentParams;
use crate::torrent::{Torrent, TorrentId};
use crate::view::{TorrentGetFormat, TorrentGetId, TorrentGetIds, TorrentGetMode, TorrentGetReq};

use super::actor_view_row::missing_bytes;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[path = "actor_stop_flush_tests.rs"]
mod stop_flush_tests;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn meta(tag: u8, sizes: &[u64], piece_size: u32) -> TorrentMetainfo {
    let total: u64 = sizes.iter().sum();
    let count = total.div_ceil(u64::from(piece_size));
    let count = u32::try_from(count).unwrap_or(u32::MAX);
    TorrentMetainfo {
        info_hash: Some(InfoHash::from_bytes([tag; 20])),
        name: format!("t{tag}"),
        piece_size,
        piece_count: count,
        pieces: (0..count).map(|_| [tag; 20]).collect(),
        total_size: total,
        files: sizes
            .iter()
            .enumerate()
            .map(|(i, &length)| TorrentFile {
                path: format!("f{i}"),
                length,
                begin_piece: 0,
                end_piece: 0,
            })
            .collect(),
        ..TorrentMetainfo::default()
    }
}

fn actor(clock: &ManualClock) -> TestResult<(SessionActor, Dir)> {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir()
        .canonicalize()?
        .join(format!("tr-view-{}-{stamp}", std::process::id()));
    let (config_dir, downloads) = (root.join("config"), root.join("downloads"));
    fs::create_dir_all(&config_dir)?;
    fs::create_dir_all(&downloads)?;
    let guard = Dir(root);
    let env = EnvMode::Fixed(Default::default());
    let roots = StorageRoots::new(&downloads, None, None, &env)?.with_config_dir(&config_dir)?;
    let text = |k: &str, v: &str| (k.to_owned(), Value::from(v));
    let raw: Value = Value::Object(
        [
            text("bind_address_ipv4", "127.0.0.1"),
            text("bind_address_ipv6", ""),
            ("dht_enabled".to_owned(), false.into()),
            ("lpd_enabled".to_owned(), false.into()),
            ("port_forwarding_enabled".to_owned(), false.into()),
        ]
        .into_iter()
        .collect(),
    );
    let config = EngineConfig {
        raw_settings: raw,
        config_dir: config_dir.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        roots,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    };
    let seams = EngineSeams {
        clock: ClockMode::Manual(clock.clone()),
        rng: RngMode::Seeded(7),
        env: EnvMode::Fixed(Default::default()),
        hooks: HookMode::DryRun(HookRecorder::default()),
        ..EngineSeams::default()
    };
    let state = StartupState::load(&config, &seams)?;
    let (_ctx, commands) = mpsc::channel(4);
    let (events, _) = broadcast::channel(4);
    let (failure, _) = watch::channel(None);
    let (_close_tx, close) = oneshot::channel();
    let inbox = EngineInbox {
        config,
        state,
        restored: BTreeSet::new(),
        seams,
        commands,
        events,
        failure,
        close,
    };
    let lock = acquire_config_lock(&config_dir)?;
    Ok((SessionActor::new(inbox, LogRing::default(), lock)?, guard))
}

fn add(actor: &mut SessionActor, tag: u8, sizes: &[u64], now: i64) -> TestResult<TorrentId> {
    Ok(actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: InfoHash::from_bytes([tag; 20]),
        metainfo: Some(meta(tag, sizes, 16_384)),
        resume_bytes: None,
        is_new_torrent: true,
        ctor_paused: Some(true),
        download_dir: "/dl".into(),
        incomplete_dir: None,
        now_unix: now,
        has_local_data_override: None,
    })?)
}

fn req(ids: TorrentGetIds) -> TorrentGetReq {
    TorrentGetReq {
        ids,
        fields: vec!["id".into()],
        format: TorrentGetFormat::Table,
    }
}

fn chunk(offset: usize) -> TorrentGetMode {
    TorrentGetMode::Chunk {
        offset,
        expected_revision: None,
    }
}

#[tokio::test(flavor = "current_thread")]
async fn chunk_mode_pages_at_most_32_and_limits_removed_to_first_page() -> TestResult {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _dir) = actor(&clock)?;
    let now = clock.now_millis() / 1000;
    for tag in 1..=40 {
        add(&mut actor, tag, &[100], now)?;
    }
    actor.removed.push(900, now);
    let all = req(TorrentGetIds::All);
    let first = actor.torrent_get(&all, chunk(0))?;
    assert_eq!((first.rows.len(), first.has_more), (32, true));
    assert!(!first.fields.is_empty());
    let second = actor.torrent_get(&all, chunk(32))?;
    assert_eq!((second.rows.len(), second.has_more), (8, false));
    assert!(second.fields.is_empty() && second.removed.is_empty());
    let recent = req(TorrentGetIds::RecentlyActive);
    assert_eq!(actor.torrent_get(&recent, chunk(0))?.removed, vec![900]);
    assert!(actor.torrent_get(&recent, chunk(32))?.removed.is_empty());
    let snap = actor.torrent_get(&recent, TorrentGetMode::SyncSnapshot)?;
    assert_eq!(snap.removed, vec![900]);
    let all = actor.torrent_get(&all, TorrentGetMode::SyncSnapshot)?;
    assert_eq!(all.rows.len(), 40);
    // Duplicate selected IDs must yield one row each, not k^2 rows.
    let dup = req(TorrentGetIds::Selected(vec![
        TorrentGetId::Id(1),
        TorrentGetId::Id(1),
    ]));
    assert_eq!(actor.torrent_get(&dup, chunk(0))?.rows.len(), 2);
    assert_eq!(
        actor
            .torrent_get(&dup, TorrentGetMode::SyncSnapshot)?
            .rows
            .len(),
        2
    );
    Ok(())
}

#[test]
fn missing_bytes_handles_partial_complete_and_short_last_block() -> TestResult {
    let mut t = Torrent::from_metainfo(TorrentId(1), meta(1, &[40_000], 32_768))?;
    assert_eq!(missing_bytes(&t), 40_000);
    t.completed_blocks.set(0, true);
    assert_eq!(missing_bytes(&t), 40_000 - 16_384);
    t.completed_blocks.set(2, true);
    assert_eq!(missing_bytes(&t), 40_000 - 16_384 - 7_232);
    t.completed_blocks.set(1, true);
    assert_eq!(missing_bytes(&t), 0);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn rate_uses_monotonic_clock_not_wall_clock() -> TestResult {
    for wall in [0, 1_900_000_000_000] {
        let clock = ManualClock::new(wall);
        let (mut actor, _dir) = actor(&clock)?;
        let id = add(&mut actor, 1, &[100], 0)?;
        let key = TorrentKey::from(id);
        let bw = &mut actor.inbox.state.bandwidth;
        bw.put_torrent(key, TorrentBandwidth::default());
        assert!(bw.set_peer_torrent(PeerKey(1), key));
        let now = i64::try_from(actor.now_utp())?;
        let bw = &mut actor.inbox.state.bandwidth;
        bw.consume(PeerKey(1), Direction::Download, 50_000, true, now);
        let rate = actor.rate(BandwidthScope::Session, Direction::Download);
        assert!(rate > 0, "rate was {rate} with wall clock {wall}");
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn set_files_unwanted_updates_dnd_mask_and_emits_changed() -> TestResult {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _dir) = actor(&clock)?;
    let id = add(&mut actor, 1, &[16_384, 16_384], 1)?;
    let rpc = u32::try_from(id.0)?;
    let args = Value::Object(
        [
            ("ids".to_owned(), Value::from(vec![Value::from(rpc)])),
            (
                "files_unwanted".to_owned(),
                Value::from(vec![Value::from(0u32)]),
            ),
        ]
        .into_iter()
        .collect(),
    );
    let jobs = BTreeSet::new();
    let mut commands = TorrentCommands {
        state: &mut actor.inbox.state,
        config: &actor.inbox.config,
        seams: &actor.inbox.seams,
        discovery: &mut actor.network.discovery,
        dns: None,
        torrent_jobs: &jobs,
    };
    let reply = commands.set(&args)?;
    assert!(reply.events.contains(&EngineEvent::TorrentChanged(rpc)));
    let entry = actor
        .inbox
        .state
        .torrents
        .torrents
        .get(&id)
        .ok_or("entry")?;
    assert_eq!(entry.resume.dnd, vec![true, false]);
    let mask = crate::session::cmd_torrent::cmd_torrent_set::wanted_pieces_mask(entry);
    assert!(!mask.test(0) && mask.test(1));
    assert!(entry.flags.dirty_resume);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn runtime_fields_are_wired_for_idle_torrent() -> TestResult {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _dir) = actor(&clock)?;
    add(&mut actor, 1, &[16_384, 16_384], 1)?;
    let names = ["peers", "tracker_stats", "availability", "error_string"];
    let fields = [
        names.as_slice(),
        &["desired_available", "manual_announce_time"],
    ]
    .concat();
    let ids = TorrentGetIds::All;
    let fields = fields.iter().map(|f| (*f).to_owned()).collect();
    let get = TorrentGetReq {
        ids,
        fields,
        format: TorrentGetFormat::Object,
    };
    let page = actor.torrent_get(&get, TorrentGetMode::SyncSnapshot)?;
    let row = page.rows.first().ok_or("row")?;
    assert_eq!(row.get("peers"), Some(&Value::Array(Vec::new())));
    assert_eq!(row.get("availability"), Some(&Value::from(vec![0, 0])));
    assert_eq!(row.get("desired_available"), Some(&Value::from(0u64)));
    assert_eq!(row.get("manual_announce_time"), Some(&Value::from(0i64)));
    assert_eq!(row.get("error_string"), Some(&Value::from("")));
    Ok(())
}
