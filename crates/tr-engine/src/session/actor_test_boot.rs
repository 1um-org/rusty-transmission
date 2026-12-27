use std::path::Path;

use tokio::sync::{broadcast, mpsc, oneshot, watch};

use crate::seams::{
    ClockMode, EngineSeams, EnvMode, ManualClock, PrivacyProfile, RngMode, StorageRoots,
};
use crate::session::actor::SessionActor;
use crate::session::{EngineConfig, EngineInbox, init::StartupState};
use crate::{disk::lock::acquire_config_lock, log::LogRing};

/// Boots an actor on `root`, so a test can restart on the same config folder.
pub(in crate::session::actor) fn boot_at(
    root: &Path,
    clock: &ManualClock,
    seed: u64,
) -> Result<SessionActor, Box<dyn std::error::Error>> {
    let (cfg_dir, dl_dir) = (root.join("config"), root.join("downloads"));
    std::fs::create_dir_all(&cfg_dir)?;
    std::fs::create_dir_all(&dl_dir)?;
    let env = EnvMode::Fixed(Default::default());
    let roots = StorageRoots::new(&dl_dir, None, None, &env)?.with_config_dir(&cfg_dir)?;
    let raw = tr_codec::json::parse(br#"{"bind_address_ipv4":"127.0.0.1","bind_address_ipv6":"","dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false}"#)?;
    let config = EngineConfig {
        raw_settings: raw,
        config_dir: cfg_dir.clone(),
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
        rng: RngMode::Seeded(seed),
        env,
        ..EngineSeams::default()
    };
    let state = StartupState::load(&config, &seams)?;
    let inbox = EngineInbox {
        config,
        state,
        restored: Default::default(),
        seams,
        commands: mpsc::channel(4).1,
        events: broadcast::channel(4).0,
        failure: watch::channel(None).0,
        close: oneshot::channel().1,
    };
    let actor = SessionActor::new(inbox, LogRing::default(), acquire_config_lock(&cfg_dir)?)?;
    Ok(actor)
}
