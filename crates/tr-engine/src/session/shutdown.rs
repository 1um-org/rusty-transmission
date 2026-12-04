//! Save-first close barrier with monotonic deadlines.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::time::Instant as StdInstant;

use tokio::time::{Instant, timeout_at};
use tr_codec::geometry::FilePieceMap;
use tr_codec::resume::{encode, resume_filename};
use tr_codec::{InfoHash, Style};

use crate::discovery::{dht::DhtHandle, portmap::Portmap};
use crate::disk::cache::{TorrentDiskIo, TorrentFileLayout};
use crate::disk::lock::{ConfigLock, write_state_atomic, write_state_nosync};
use crate::disk::prealloc::Preallocation;
use crate::disk::{ConfinedDir, DiskJobKind};
use crate::error::EngineError;
use crate::peer::{PeerIoCommand, PeerIoMailbox};
use crate::seams::EngineSeams;
use crate::session::{CloseReport, EngineConfig, init::StartupState, settings};
use crate::spawner::{DiskPool, DnsProcPool, ReactorTasks};
use crate::torrent::TorrentId;
use crate::torrent::queue::QUEUE_FILENAME;

pub struct CacheLayout {
    pub root: ConfinedDir,
    pub file_pieces: FilePieceMap,
    pub paths: Vec<PathBuf>,
    pub preallocation: Preallocation,
}

/// Layout whose root is an index into the deduplicated [`ShutdownIo::roots`].
pub struct SharedLayout {
    pub root: usize,
    pub file_pieces: FilePieceMap,
    pub paths: Vec<PathBuf>,
    pub preallocation: Preallocation,
}

pub struct ShutdownIo {
    /// Distinct root paths; opened inside the disk job so the reactor never blocks.
    pub roots: Vec<PathBuf>,
    /// Torrents whose move was unsettled (blocks drained) when the barrier started.
    pub unsettled_moves: BTreeSet<TorrentId>,
    pub disk: DiskPool,
    pub dns: DnsProcPool,
    pub dht: Option<DhtHandle>,
    pub portmap: Option<Portmap>,
    pub tasks: ReactorTasks<()>,
    pub peers: Vec<PeerIoMailbox>,
    pub layouts: BTreeMap<TorrentId, SharedLayout>,
    pub may_write_config: bool,
}

impl Default for ShutdownIo {
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            unsettled_moves: BTreeSet::new(),
            disk: DiskPool::new(64),
            dns: DnsProcPool::new(64),
            dht: None,
            portmap: None,
            tasks: ReactorTasks::default(),
            peers: Vec::new(),
            layouts: BTreeMap::new(),
            may_write_config: true,
        }
    }
}

#[path = "shutdown_util.rs"]
mod shutdown_util;
use shutdown_util::{active_torrents, await_disk, report_save};
#[path = "shutdown_flush.rs"]
mod shutdown_flush;

#[derive(Default)]
struct Saved {
    torrents: usize,
    stats: bool,
}

/// The caller has disabled new work. Dispatch stopped announces while sockets still exist.
pub async fn close_session<F: Future<Output = ()>>(
    state: StartupState,
    config: &EngineConfig,
    seams: &EngineSeams,
    lock: &ConfigLock,
    io: ShutdownIo,
    deadline: Instant,
    stopped: impl FnOnce(Vec<InfoHash>) -> F,
) -> CloseReport {
    close_session_with_dns(
        state,
        config,
        seams,
        lock,
        io,
        deadline,
        async move |active, _| stopped(active).await,
    )
    .await
}

pub(crate) async fn close_session_with_dns(
    state: StartupState,
    config: &EngineConfig,
    seams: &EngineSeams,
    lock: &ConfigLock,
    mut io: ShutdownIo,
    deadline: Instant,
    stopped: impl AsyncFnOnce(Vec<InfoHash>, &mut DnsProcPool),
) -> CloseReport {
    let start = Instant::now();
    let mut report = CloseReport::default();
    let active = active_torrents(&state);
    let config_dir = state.dirs.config.try_clone();
    if io.may_write_config && start < deadline {
        if state.settings_dirty
            && let Err(error) = settings::save(config, lock, &seams.env)
        {
            log::warn!("Saving session settings failed: {error}");
        }
        let style = settings::save_style(&seams.env);
        let profile = config.profile;
        let clock = seams.clock.clone();
        let layouts = std::mem::take(&mut io.layouts);
        let roots = std::mem::take(&mut io.roots);
        let unsettled = std::mem::take(&mut io.unsettled_moves);
        // An empty pool guarantees the single save job below is accepted.
        io.disk.drain(deadline.into_std()).await;
        if Instant::now() < deadline {
            match io.disk.try_submit(DiskJobKind::DurableWrite, move || {
                save_session(
                    state,
                    &roots,
                    &layouts,
                    &unsettled,
                    (style, profile),
                    &clock,
                    deadline.into_std(),
                )
            }) {
                Ok(reply) => {
                    if let Some(saved) = await_disk(&mut io.disk, reply, deadline).await {
                        report.torrents_saved = saved.torrents;
                        report.stats_saved = saved.stats;
                    }
                }
                Err(_) => log::warn!("Disk pool full at close; session save skipped"),
            }
        }
    }
    if let Some(dht) = io.dht.take()
        && let Ok(dir) = config_dir
        && let Ok(runtime) = tokio::runtime::Handle::try_current()
        && Instant::now() < deadline
        && let Ok(reply) = io.disk.try_submit(DiskJobKind::DurableWrite, move || {
            runtime.block_on(dht.shutdown_save(&dir, io.may_write_config))
        })
    {
        report.dht_saved = await_disk(&mut io.disk, reply, deadline)
            .await
            .is_some_and(|result| result.unwrap_or(false));
    }
    let _ = timeout_at(deadline, stopped(active, &mut io.dns)).await;
    for peer in io.peers {
        let _ = peer.try_send(PeerIoCommand::Close);
    }
    report.portmap_unmapped = match io.portmap {
        Some(portmap) => portmap.shutdown(deadline).await,
        None => true,
    };
    let _ = timeout_at(deadline, io.tasks.shutdown()).await;
    report.disk_pool_drained = io.disk.drain(deadline.into_std()).await;
    report.dns_proc_dropped_queued = io.dns.queued();
    report.dns_proc_stalled_active = io.dns.drop_queued_and_count_active();
    report.elapsed = start.elapsed();
    report.timed_out = Instant::now() >= deadline;
    report
}

fn save_session(
    mut state: StartupState,
    root_paths: &[PathBuf],
    layouts: &BTreeMap<TorrentId, SharedLayout>,
    unsettled: &BTreeSet<TorrentId>,
    (style, profile): (Style, crate::seams::PrivacyProfile),
    clock: &crate::seams::ClockMode,
    deadline: StdInstant,
) -> Saved {
    let now = clock.now_unix();
    if StdInstant::now() >= deadline {
        return Saved::default();
    }
    let queue_names: BTreeMap<_, _> = state
        .torrents
        .torrents
        .iter()
        .map(|(&id, entry)| (id, entry.store_filename()))
        .collect();
    let config = &state.dirs.config;
    report_save(
        state
            .bandwidth
            .encode_groups()
            .map_err(io::Error::other)
            .map_err(EngineError::from)
            .and_then(|bytes| {
                write_state_atomic(config, "bandwidth-groups.json", bytes.as_bytes(), false)
            }),
    );
    if state.torrents.queue.is_dirty() && StdInstant::now() < deadline {
        let queue = state
            .torrents
            .queue
            .to_json_string(|id| queue_names.get(&id).map(String::as_str));
        report_save(
            queue.and_then(|bytes| {
                write_state_atomic(config, QUEUE_FILENAME, bytes.as_bytes(), false)
            }),
        );
    }
    state.torrents.verify.abort_all();
    if StdInstant::now() < deadline {
        let roots: Vec<Option<ConfinedDir>> = root_paths
            .iter()
            .map(|path| {
                (StdInstant::now() < deadline)
                    .then(|| ConfinedDir::open_root(path, profile).ok())
                    .flatten()
            })
            .collect();
        let mut cache_io = TorrentDiskIo {
            open_files: &mut state.open_files,
            resolve: |id| {
                let layout = layouts.get(&TorrentId(id))?;
                Some(TorrentFileLayout {
                    root: roots.get(layout.root)?.as_ref()?,
                    file_pieces: &layout.file_pieces,
                    paths: &layout.paths,
                    preallocation: layout.preallocation,
                    profile,
                })
            },
        };
        report_save(state.cache.flush_all(&mut state.blocks, &mut cache_io));
    }
    shutdown_flush::clear_unflushed(&mut state, unsettled);
    let config = &state.dirs.config;
    state.open_files.close_all();
    let mut order: Vec<_> = state
        .torrents
        .torrents
        .iter()
        .map(|(&id, entry)| (Reverse(entry.resume.downloaded.unwrap_or(0)), id))
        .collect();
    order.sort_unstable();
    let mut saved = Saved::default();
    for (_, id) in order {
        if StdInstant::now() >= deadline {
            return saved;
        }
        if state.torrents.stop(id, now, false).is_ok()
            && let Some(e) = state.torrents.torrents.get_mut(&id)
            && (e.torrent.dirty || e.flags.dirty_resume)
            && !state.preserve_resume.contains(&e.torrent.info_hash)
        {
            let payload = encode(&e.snapshot_resume(), style);
            let name = resume_filename(&e.torrent.info_hash);
            match write_state_nosync(&state.dirs.resume, &name, &payload) {
                Ok(()) => {
                    e.flags.clear_dirty(&mut e.torrent);
                    saved.torrents += 1;
                }
                Err(error) => log::warn!("Saving torrent resume failed: {error}"),
            }
        }
    }
    let _ = state.dirs.resume.sync_dir();
    if StdInstant::now() < deadline {
        let snapshot = state.stats.snapshot(clock);
        saved.stats = report_save(
            snapshot
                .encode()
                .map_err(EngineError::from)
                .and_then(|b| write_state_atomic(config, "stats.json", b.as_bytes(), false)),
        );
        let _ = config.sync_dir();
    }
    saved
}
