//! Seeded engine fixture and deterministic session mutations.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::net::UdpSocket;
use tokio::sync::watch;
use tr_codec::crypto::{sha1_digest, sha256_digest};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta};
use tr_engine::spawner::ReactorTasks;
use tr_engine::{
    Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, PrivacyProfile, RngMode,
    StorageRoots, TorrentAction, TorrentGetIds, UdpMode, acquire_config_lock,
};

use crate::HarnessError;
use crate::bench::{ensure, error};

use super::{
    CLOSE, install_blocklist,
    relay::{TRACKER, relay_traffic},
    view,
};
const PIECE: usize = 16_384;
type ResidentFiles = Vec<(PathBuf, [u8; 32])>;

pub(super) struct Lab {
    engine: Engine,
    relay: ReactorTasks<Result<(), HarnessError>>,
    epoch: watch::Sender<u64>,
    resident: ResidentFiles,
    relocated: PathBuf,
    first_id: u64,
}

impl Lab {
    pub(super) async fn start(
        root: &Path,
        torrent_count: usize,
        peers: usize,
        blocklist: usize,
    ) -> Result<Self, HarnessError> {
        let config_dir = root.join("config");
        let downloads = root.join("downloads");
        let relocated = root.join("relocated");
        fs::create_dir_all(config_dir.join("blocklists"))?;
        fs::create_dir(&downloads)?;
        fs::create_dir(&relocated)?;
        install_blocklist(&config_dir, blocklist)?;
        let socket = UdpSocket::bind("127.0.0.1:0").await?;
        let port = std::net::TcpListener::bind("127.0.0.1:0")?
            .local_addr()?
            .port();
        let env = EnvMode::Fixed(Default::default());
        let config = EngineConfig {
            raw_settings: json!({
                "download_dir":downloads,"peer_port":port,"bind_address_ipv4":"127.0.0.1",
                "bind_address_ipv6":"","dht_enabled":false,"lpd_enabled":false,"pex_enabled":false,
                "port_forwarding_enabled":false,"download_queue_enabled":false,"seed_queue_enabled":false,
                "preferred_transports":["utp"],"encryption":"allowed","peer_limit_global":200,"blocklist_enabled":true,
                "cache_size_mib":4
            }),
            config_dir: config_dir.clone(),
            profile: PrivacyProfile::UpstreamCompat,
            roots: StorageRoots::new(&downloads, None, None, &env).map_err(error)?,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: true,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        };
        let lock = acquire_config_lock(&config_dir).map_err(error)?;
        let engine = Engine::start(
            config,
            EngineSeams {
                env,
                rng: RngMode::Seeded(20_261_115),
                udp: UdpMode::Relay(socket.local_addr()?),
                ..EngineSeams::default()
            },
            lock,
        )
        .await
        .map_err(error)?;

        let (epoch, phases) = watch::channel(0);
        let mut relay = ReactorTasks::default();
        relay
            .spawn(relay_traffic(socket, peers, phases))
            .map_err(error)?;
        let handle = engine.handle();
        let result = async {
            let stats = handle
                .session_get(Some(vec!["blocklist_size".into()]))
                .await
                .map_err(error)?;
            ensure(
                stats.get("blocklist_size").and_then(Value::as_u64) == Some(blocklist as u64),
                "soak blocklist size mismatch",
            )?;
            populate(root, &downloads, &handle, torrent_count).await
        }
        .await;
        let (resident, first_id) = match result {
            Ok(state) => state,
            Err(error) => {
                engine.close(CLOSE).await;
                return Err(error);
            }
        };
        let lab = Self {
            engine,
            relay,
            epoch,
            resident,
            relocated,
            first_id,
        };
        if let Err(error) = lab.verify_torrents().await {
            lab.close().await?;
            return Err(error);
        }
        Ok(lab)
    }

    pub(super) fn died(&self) -> watch::Receiver<Option<String>> {
        self.engine.died()
    }

    pub(super) async fn verify_torrents(&self) -> Result<(), HarnessError> {
        let handle = self.engine.handle();
        tokio::time::timeout(Duration::from_secs(30), async {
            loop {
                let view = view(&handle).await?;
                ensure(
                    view.len() == self.resident.len(),
                    "soak torrent inventory changed",
                )?;
                ensure(
                    view.iter()
                        .all(|row| row.get("corrupt_ever").and_then(Value::as_u64) == Some(0)),
                    "soak torrent corruption",
                )?;
                if view
                    .iter()
                    .all(|row| row.get("have_valid").and_then(Value::as_u64) == Some(PIECE as u64))
                {
                    return Ok::<(), HarnessError>(());
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        })
        .await
        .map_err(error)?
    }

    pub(super) fn verify_files(&self) -> Result<(), HarnessError> {
        for (path, expected) in &self.resident {
            let actual = if path.is_file() {
                path.clone()
            } else {
                self.relocated.join(
                    path.file_name()
                        .ok_or_else(|| error("missing fixture path name"))?,
                )
            };
            ensure(
                sha256_digest(&fs::read(actual)?) == *expected,
                format!("soak SHA-256 mismatch at {}", path.display()),
            )?;
        }
        Ok(())
    }

    pub(super) fn check_relay(&mut self) -> Result<(), HarnessError> {
        if let Some(result) = self.relay.try_join_next() {
            result.map_err(error)??;
            return Err(error("soak relay stopped early"));
        }
        Ok(())
    }

    pub(super) fn handle(&self) -> EngineHandle {
        self.engine.handle()
    }

    pub(super) async fn fault(&self, epoch: u64) -> Result<(), HarnessError> {
        self.epoch.send(epoch).map_err(error)?;
        let handle = self.engine.handle();
        match epoch % 4 {
            1 => {
                handle
                    .torrent_action(TorrentGetIds::All, TorrentAction::Reannounce)
                    .await
                    .map_err(error)?;
            }
            2 => {
                for action in [
                    TorrentAction::Stop,
                    TorrentAction::Verify,
                    TorrentAction::Start,
                ] {
                    handle
                        .torrent_action(TorrentGetIds::All, action)
                        .await
                        .map_err(error)?;
                }
            }
            3 => {
                let limit = 32 * (1 + (epoch / 4) % 4);
                handle
                    .session_set(json!({"speed_limit_up":limit,"speed_limit_up_enabled":true}))
                    .await
                    .map_err(error)?;
                handle.group_set(json!({"name":"soak","speed_limit_down":limit * 2,"speed_limit_down_enabled":true})).await.map_err(error)?;
                handle
                    .torrent_set(json!({"ids":[self.first_id],"group":"soak"}))
                    .await
                    .map_err(error)?;
            }
            _ => {
                let first = self.resident.first().ok_or_else(|| error("no soak file"))?;
                let target = if first.0.exists() {
                    self.relocated.as_path()
                } else {
                    first
                        .0
                        .parent()
                        .ok_or_else(|| error("no download directory"))?
                };
                handle
                    .torrent_set_location(
                        json!({"ids":[self.first_id],"location":target,"move":true}),
                    )
                    .await
                    .map_err(error)?;
            }
        }
        Ok(())
    }

    pub(super) async fn close(mut self) -> Result<(), HarnessError> {
        let (report, _lock) = self.engine.close(CLOSE).await;
        let relay = self.relay.try_join_next();
        self.relay.shutdown().await;
        if let Some(result) = relay {
            result.map_err(error)??;
        }
        ensure(
            !report.timed_out
                && report.disk_pool_drained
                && report.stats_saved
                && report.elapsed <= CLOSE,
            format!("soak shutdown: {report:?}"),
        )
    }
}

async fn populate(
    root: &Path,
    downloads: &Path,
    handle: &EngineHandle,
    count: usize,
) -> Result<(ResidentFiles, u64), HarnessError> {
    let trackers = AnnounceList::from_tiers(&[vec![format!("udp://{TRACKER}/announce")]]);
    let mut items = Vec::new();
    let mut first_id = None;
    for index in 0..count {
        let name = format!("soak-{index:03}.dat");
        let content = vec![index as u8; PIECE];
        let path = downloads.join(&name);
        let metainfo = root.join(format!("soak-{index:03}.torrent"));
        fs::write(&path, &content)?;
        fs::write(
            &metainfo,
            makemeta(&MakemetaInput {
                name: &name,
                files: &[(&name, PIECE as u64)],
                piece_size: PIECE as u32,
                piece_hashes: &[sha1_digest(&content)],
                announce_list: Some(&trackers),
                ..MakemetaInput::default()
            })
            .map_err(error)?,
        )?;
        let reply = handle
            .torrent_add(json!({"filename":metainfo,"paused":false}))
            .await
            .map_err(error)?;
        let id = reply
            .pointer("/torrent_added/id")
            .and_then(Value::as_u64)
            .ok_or_else(|| error("missing soak torrent id"))?;
        first_id.get_or_insert(id);
        items.push((path, sha256_digest(&content)));
    }
    Ok((items, first_id.ok_or_else(|| error("no soak torrents"))?))
}
