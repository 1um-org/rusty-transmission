use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta};
use tr_codec::rpc_types::{RpcErrorCode, SESSION_GET_KEYS, TORRENT_GET_FIELDS};
use tr_engine::{
    ClockMode, Engine, EngineConfig, EngineSeams, EnvMode, ManualClock, PrivacyProfile, RngMode,
    StorageRoots, acquire_config_lock,
};

use crate::rpc::{RpcServer, RpcSettings};

use super::{MethodCtx, RpcError, dispatch, resolve};

#[path = "methods_async_tests.rs"]
mod async_tests;

#[path = "methods_contract_tests.rs"]
mod contracts;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;

struct Fixture {
    root: PathBuf,
    config: PathBuf,
    downloads: PathBuf,
}

impl Fixture {
    fn new() -> TestResult<Self> {
        let base = std::env::temp_dir().canonicalize()?;
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let mut attempt = 0u64;
        let root = loop {
            let candidate = base.join(format!("tr-rpc-{}-{stamp}-{attempt}", std::process::id()));
            match fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => attempt += 1,
                Err(error) => return Err(error.into()),
            }
        };
        let config = root.join("config");
        let downloads = root.join("downloads");
        fs::create_dir(&config)?;
        fs::create_dir(&downloads)?;
        Ok(Self {
            root,
            config,
            downloads,
        })
    }

    async fn engine(&self, profile: PrivacyProfile) -> TestResult<(Engine, RpcServer)> {
        let seams = EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            clock: ClockMode::Manual(ManualClock::new(200_000)),
            rng: RngMode::Seeded(9),
            ..EngineSeams::default()
        };
        let roots = StorageRoots::new(&self.downloads, None, None, &seams.env)?
            .with_config_dir(&self.config)?;
        let raw_settings = json!({
            "download_dir": self.downloads.to_string_lossy(),
            "speed_limit_down": 20,
            "dht_enabled": false,
            "lpd_enabled": false,
            "port_forwarding_enabled": false,
            "scrape_paused_torrents_enabled": false,
            "blocklist_url": ""
        });
        let config = EngineConfig {
            raw_settings,
            config_dir: self.config.clone(),
            profile,
            roots: roots.clone(),
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: !profile.is_strict(),
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        };
        let engine = Engine::start(config, seams, acquire_config_lock(&self.config)?).await?;
        let settings = RpcSettings::from_settings(&Default::default(), profile)?;
        let (server, _shutdown) =
            RpcServer::new(settings, MethodCtx::new(engine.handle(), roots, profile));
        Ok((engine, server))
    }

    fn metainfo(&self) -> TestResult<PathBuf> {
        let path = self.downloads.join("input.torrent");
        let bytes = makemeta(&MakemetaInput {
            name: "payload",
            files: &[("payload", 4)],
            piece_size: 16_384,
            piece_hashes: &[sha1_digest(b"data")],
            ..MakemetaInput::default()
        })?;
        fs::write(&path, bytes)?;
        Ok(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

async fn request(ctx: &MethodCtx, name: &str, args: Value) -> Result<Value, RpcError> {
    dispatch(ctx, resolve(name)?.method, args).await
}

fn check_code(result: Result<Value, RpcError>, code: RpcErrorCode) -> TestResult {
    let error = result
        .err()
        .ok_or_else(|| io::Error::other("expected RPC method error"))?;
    assert_eq!(error.code, code, "{error}");
    assert_eq!(error.status(), http::StatusCode::OK);
    Ok(())
}

async fn close(engine: Engine) {
    let (report, _lock) = engine.close(Duration::from_secs(2)).await;
    assert!(!report.timed_out);
    assert!(report.disk_pool_drained);
}

#[tokio::test(flavor = "current_thread")]
async fn dispatches_each_method_through_the_live_engine() -> TestResult {
    let fixture = Fixture::new()?;
    let (engine, server) = fixture.engine(COMPAT).await?;
    let ctx = &server.methods;
    let session = request(ctx, "session_get", Value::Null).await?;
    assert_eq!(
        session.as_object().map(serde_json::Map::len),
        Some(SESSION_GET_KEYS.len())
    );
    assert_eq!(
        SESSION_GET_KEYS.iter().filter(|key| key.writable).count(),
        52
    );
    request(
        ctx,
        "session_set",
        json!({"speed_limit_down": 42,"version": "ignored"}),
    )
    .await?;
    let subset = request(
        ctx,
        "session_get",
        json!({"fields": ["speed_limit_down","unknown"]}),
    )
    .await?;
    assert_eq!(subset, json!({"speed_limit_down": 42}));
    assert!(
        request(ctx, "session_stats", Value::Null)
            .await?
            .get("cumulative_stats")
            .is_some()
    );

    request(
        ctx,
        "group_set",
        json!({"name":"work","speed_limit_up":7,"speed_limit_up_enabled":true}),
    )
    .await?;
    let group = request(ctx, "group_get", json!({"name":["work"]})).await?;
    assert_eq!(group.pointer("/group/0/speed_limit_up"), Some(&json!(7)));
    let path = fixture.metainfo()?;
    let args = json!({"filename":path.to_string_lossy(),"paused":true,"labels":["fixture"],"peer_limit":19});
    let added = request(ctx, "torrent_add", args.clone()).await?;
    let id = added
        .pointer("/torrent_added/id")
        .and_then(Value::as_u64)
        .ok_or_else(|| io::Error::other("missing ID"))?;
    let duplicate = request(ctx, "torrent_add", args).await?;
    assert_eq!(
        duplicate
            .pointer("/torrent_duplicate/id")
            .and_then(Value::as_u64),
        Some(id)
    );
    request(ctx, "torrent_set", json!({
        "ids":id,"files_unwanted":[],"priority_high":[],"upload_limit":128,"upload_limited":true,
        "tracker_list":"https://fixture.example/announce"
    })).await?;
    let all = request(
        ctx,
        "torrent_get",
        json!({"ids":id,"fields": TORRENT_GET_FIELDS.as_slice()}),
    )
    .await?;
    let torrent = all
        .pointer("/torrents/0")
        .and_then(Value::as_object)
        .ok_or_else(|| io::Error::other("missing torrent"))?;
    assert_eq!(torrent.len(), 80);
    assert_eq!(torrent.get("wanted"), Some(&json!([false])));
    assert_eq!(torrent.get("priorities"), Some(&json!([1])));
    assert_eq!(torrent.get("upload_limit"), Some(&json!(128)));
    let table = request(
        ctx,
        "torrent_get",
        json!({"ids":id,"format":"table","fields":["id","name","unknown"]}),
    )
    .await?;
    assert_eq!(table, json!({"torrents":[["id","name"],[id,"payload"]]}));

    request(ctx, "torrent_set", json!({"ids":id,"tracker_list":""})).await?;

    for method in [
        "torrent_stop",
        "torrent_start",
        "torrent_start_now",
        "torrent_stop",
        "torrent_verify",
        "torrent_reannounce",
        "torrent_stop",
        "queue_move_bottom",
        "queue_move_top",
        "queue_move_down",
        "queue_move_up",
    ] {
        request(ctx, method, json!({"ids":[id,id]})).await?;
    }

    let destination = fixture.downloads.join("moved");
    fs::create_dir(&destination)?;
    request(
        ctx,
        "torrent_set_location",
        json!({"ids":id,"location": destination.to_string_lossy()}),
    )
    .await?;
    fs::write(destination.join("payload"), b"data")?;
    let renamed = request(
        ctx,
        "torrent_rename_path",
        json!({"ids":id,"path":"payload","name":"renamed"}),
    )
    .await?;
    assert_eq!(renamed, json!({"id":id,"path":"payload","name":"renamed"}));
    assert_eq!(fs::read(destination.join("renamed"))?, b"data");
    let space = request(
        ctx,
        "free_space",
        json!({"path":destination.to_string_lossy()}),
    )
    .await?;
    assert!(space.get("size_bytes").and_then(Value::as_u64).is_some());
    assert!(space.get("total_size").and_then(Value::as_u64).is_some());
    check_code(
        request(ctx, "blocklist_update", Value::Null).await,
        RpcErrorCode::InvalidParams,
    )?;
    check_code(
        request(ctx, "port_test", json!({"ip_protocol":"invalid"})).await,
        RpcErrorCode::InvalidParams,
    )?;
    request(
        ctx,
        "torrent_remove",
        json!({"ids":[id,id],"delete_local_data":true}),
    )
    .await?;
    assert!(!destination.join("renamed").exists());
    let removed = request(
        ctx,
        "torrent_get",
        json!({"ids":"recently_active","fields":["id"]}),
    )
    .await?;
    assert_eq!(removed.get("removed"), Some(&json!([id])));
    let listed = request(
        ctx,
        "torrent_get",
        json!({"ids":["recently_active"],"fields":["id"]}),
    )
    .await?;
    assert!(listed.get("removed").is_none());
    assert_eq!(request(ctx, "session_close", Value::Null).await?, json!({}));
    assert!(*server.shutdown.borrow());
    close(engine).await;
    Ok(())
}
