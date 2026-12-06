use serde_json::Value;

use super::{Args, MethodCtx, RpcError, invalid};

const MAX_GROUP_NAME_BYTES: usize = 256;

pub(super) async fn get(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    let mut names = Vec::new();
    if let Some(value) = args.get("name") {
        let values = value
            .as_array()
            .map_or_else(|| std::slice::from_ref(value), Vec::as_slice);
        names.extend(values.iter().filter_map(Value::as_str).map(str::to_owned));
    }
    Ok(ctx
        .engine
        .group_get((!names.is_empty()).then_some(names))
        .await?)
}

pub(super) async fn set(ctx: &MethodCtx, args: Args) -> Result<Value, RpcError> {
    let Some(name) = args.get("name").and_then(Value::as_str).map(str::trim) else {
        return Err(invalid("No group name given"));
    };
    if name.is_empty() {
        return Err(invalid("No group name given"));
    }
    if name.len() > MAX_GROUP_NAME_BYTES {
        return Err(invalid(format!(
            "bandwidth group name exceeds {MAX_GROUP_NAME_BYTES} bytes"
        )));
    }
    for key in ["speed_limit_down", "speed_limit_up"] {
        if let Some(value) = args.get(key)
            && value.as_i64().is_none_or(|speed| speed < 0)
        {
            return Err(invalid(format!("{key} must be a nonnegative integer")));
        }
    }
    Ok(ctx.engine.group_set(Value::Object(args)).await?)
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::time::Duration;
    use std::{
        fs, io,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    use serde_json::json;
    use tr_codec::rpc_types::{RpcErrorCode, RpcMethod};
    use tr_engine::{
        ClockMode, Engine, EngineConfig, EngineSeams, EnvMode, ManualClock, PrivacyProfile,
        RngMode, StorageRoots, acquire_config_lock,
    };

    use super::MAX_GROUP_NAME_BYTES;
    use crate::rpc::methods::{MethodCtx, dispatch};

    const MAX_BANDWIDTH_GROUPS: usize = 1_024;

    type TestResult = Result<(), Box<dyn Error>>;

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn group_and_torrent_set_return_invalid_params_on_caps() -> TestResult {
        let base = std::env::temp_dir().canonicalize()?;
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let mut n = 0u64;
        let root = loop {
            let p = base.join(format!("tr-grp-rpc-{}-{stamp}-{n}", std::process::id()));
            match fs::create_dir(&p) {
                Ok(()) => break p,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => n += 1,
                Err(e) => return Err(e.into()),
            }
        };
        let _guard = Dir(root.clone());
        let (cfg_dir, dl_dir) = (root.join("cfg"), root.join("dl"));
        fs::create_dir(&cfg_dir)?;
        fs::create_dir(&dl_dir)?;
        let seams = EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            clock: ClockMode::Manual(ManualClock::new(200_000)),
            rng: RngMode::Seeded(1),
            ..EngineSeams::default()
        };
        let roots =
            StorageRoots::new(&dl_dir, None, None, &seams.env)?.with_config_dir(&cfg_dir)?;
        let raw = json!({
            "download_dir": dl_dir.to_string_lossy(),
            "dht_enabled": false,
            "lpd_enabled": false,
            "port_forwarding_enabled": false,
            "scrape_paused_torrents_enabled": false,
            "blocklist_url": ""
        });
        let cfg = EngineConfig {
            raw_settings: raw,
            config_dir: cfg_dir.clone(),
            profile: PrivacyProfile::UpstreamCompat,
            roots: roots.clone(),
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: true,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        };
        let engine = Engine::start(cfg, seams, acquire_config_lock(&cfg_dir)?).await?;
        let ctx = MethodCtx::new(engine.handle(), roots, PrivacyProfile::UpstreamCompat);
        let over = "x".repeat(MAX_GROUP_NAME_BYTES + 1);
        for (method, args) in [
            (RpcMethod::GroupSet, json!({"name": over})),
            (RpcMethod::TorrentSet, json!({"group": over})),
        ] {
            let err = dispatch(&ctx, method, args)
                .await
                .err()
                .ok_or("expected >256 err")?;
            assert_eq!(err.code, RpcErrorCode::InvalidParams);
        }
        for i in 0..MAX_BANDWIDTH_GROUPS {
            dispatch(
                &ctx,
                RpcMethod::GroupSet,
                json!({"name": format!("g{i:04}")}),
            )
            .await?;
        }
        dispatch(
            &ctx,
            RpcMethod::GroupSet,
            json!({"name": "g0000", "speed_limit_down": 12}),
        )
        .await?;
        for (method, args) in [
            (RpcMethod::GroupSet, json!({"name": "overflow"})),
            (RpcMethod::TorrentSet, json!({"group": "overflow"})),
        ] {
            let err = dispatch(&ctx, method, args)
                .await
                .err()
                .ok_or("expected >1024 err")?;
            assert_eq!(err.code, RpcErrorCode::InvalidParams);
        }
        dispatch(&ctx, RpcMethod::TorrentSet, json!({"group": ""})).await?;
        assert!(!engine.close(Duration::from_secs(2)).await.0.timed_out);
        Ok(())
    }
}
