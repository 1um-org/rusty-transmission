use serde_json::{Map, Value, json};
use tr_engine::{EnvMode, PrivacyProfile};

use super::finish_load;
use crate::cli::Cli;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// `dht_enabled` after loading `stored` (absent when `None`) under `profile` and `env`.
fn loaded_dht(
    profile: PrivacyProfile,
    stored: Option<bool>,
    env: &[(&str, &str)],
) -> TestResult<Value> {
    let dir = std::env::temp_dir()
        .canonicalize()?
        .join(format!("trd-profile-dht-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let mut file = Map::from_iter([
        ("download_dir".into(), json!(dir.to_string_lossy())),
        ("rpc_enabled".into(), json!(false)),
        ("rpc_authentication_required".into(), json!(false)),
    ]);
    if let Some(dht) = stored {
        file.insert("dht_enabled".into(), json!(dht));
    }
    let vars = env.iter().map(|&(k, v)| (k.into(), v.into())).collect();
    let loaded = finish_load(&dir, &Cli::default(), &EnvMode::Fixed(vars), profile, file)?;
    std::fs::remove_dir_all(&dir)?;
    Ok(loaded
        .engine
        .raw_settings
        .get("dht_enabled")
        .cloned()
        .ok_or("dht_enabled")?)
}

#[test]
fn vpn_netns_defaults_dht_on_and_env_upgrades_a_stored_false() -> TestResult {
    let (netns, strict) = (PrivacyProfile::VpnNetns, PrivacyProfile::VpnStrict);
    assert_eq!(loaded_dht(netns, None, &[])?, true);
    assert_eq!(loaded_dht(strict, None, &[])?, false);
    // A settings.json written under vpn-strict keeps its false until the template's override.
    assert_eq!(loaded_dht(netns, Some(false), &[])?, false);
    let on = [("TR_SETTING_DHT_ENABLED", "true")];
    assert_eq!(loaded_dht(netns, Some(false), &on)?, true);
    let off = [("TR_SETTING_DHT_ENABLED", "false")];
    assert_eq!(loaded_dht(netns, None, &off)?, false);
    Ok(())
}
