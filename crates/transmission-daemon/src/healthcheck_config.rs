//! Config, environment and credential loading shared by the probes.

use http::StatusCode;
use http::header::HeaderValue;
use serde_json::{Map, Value};
use std::path::Path;
use tr_engine::EnvMode;

use super::{ProbeResponse, failure, probe_error};
use crate::DaemonError;
use crate::cli::Cli;
use crate::config_load::{merged_settings_readonly, read_existing};

pub(super) fn load_settings(
    directory: &Path,
    cli: &Cli,
    env: &EnvMode,
) -> Result<Map<String, Value>, DaemonError> {
    let profile = cli.profile(env).map_err(probe_error)?;
    let file = read_existing(directory, profile)
        .map_err(probe_error)?
        .unwrap_or_default();
    let (settings, _) = merged_settings_readonly(cli, env, profile, file).map_err(probe_error)?;
    Ok(settings)
}

pub(super) fn credentials(env: &EnvMode) -> Result<Option<HeaderValue>, DaemonError> {
    let read = |key| -> Result<Option<String>, DaemonError> {
        env.var_os(key)
            .filter(|value| !value.is_empty())
            .map(|value| {
                value
                    .into_string()
                    .map_err(|_| failure("invalid RPC credentials"))
            })
            .transpose()
    };
    let raw = if let Some(auth) = read("TR_AUTH")? {
        auth
    } else {
        match (
            read("TRANSMISSION_RPC_USERNAME")?,
            read("TRANSMISSION_RPC_PASSWORD")?,
        ) {
            (None, None) => return Ok(None),
            (Some(user), Some(password)) => format!("{user}:{password}"),
            _ => {
                return Err(failure(
                    "RPC environment credentials require both username and password",
                ));
            }
        }
    };
    if !raw.contains(':') {
        return Err(failure("TR_AUTH must be in user:password form"));
    }
    let encoded = tr_codec::base64_encode(raw.as_bytes());
    let mut value = HeaderValue::from_str(&format!("Basic {encoded}")).map_err(probe_error)?;
    value.set_sensitive(true);
    Ok(Some(value))
}

pub fn validate_telemetry(response: ProbeResponse) -> Result<String, DaemonError> {
    if response.status != StatusCode::OK {
        return Err(failure(format!(
            "telemetry returned HTTP {}",
            response.status
        )));
    }
    let text = String::from_utf8(response.body.to_vec())
        .map_err(|_| failure("telemetry body is not UTF-8"))?;
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(_)) => Ok(text),
        _ => Err(failure("telemetry body is not a JSON object")),
    }
}

pub(super) fn valid_rpc_envelope(body: &[u8]) -> bool {
    let Ok(Value::Object(map)) = serde_json::from_slice::<Value>(body) else {
        return false;
    };
    let tr5_ok = map.get("jsonrpc").and_then(Value::as_str) == Some("2.0")
        && map.contains_key("result")
        && !map.contains_key("error");
    let tr4_ok = map.get("result").and_then(Value::as_str) == Some("success");
    tr5_ok || tr4_ok
}

#[cfg(test)]
mod parity_tests {
    use super::{credentials, load_settings};
    use crate::cli::Cli;
    use crate::config_load::config_load;
    use crate::temp_root::unique_temp_root;
    use serde_json::{Map, Value};
    use std::ffi::OsString;
    use std::fs;
    use std::os::unix::ffi::OsStringExt as _;
    use tr_engine::{EnvMode, acquire_config_lock};

    const FIELDS: [&str; 4] = [
        "rpc_bind_address",
        "rpc_port",
        "rpc_url",
        "rpc_authentication_required",
    ];

    fn pick(map: &Map<String, Value>) -> [Option<&Value>; 4] {
        FIELDS.map(|k| map.get(k))
    }

    #[test]
    fn healthcheck_auth_override_accepts_unusable_container_credentials()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = unique_temp_root("tr-probe-auth-override");
        let cli = Cli::parse(std::iter::empty::<&str>())?;
        let partial = std::collections::BTreeMap::from([(
            "TRANSMISSION_RPC_USERNAME".into(),
            "alice".into(),
        )]);
        let mut invalid = partial.clone();
        invalid.insert(
            "TRANSMISSION_RPC_PASSWORD".into(),
            OsString::from_vec(vec![0xff]),
        );

        for mut vars in [partial, invalid] {
            assert!(credentials(&EnvMode::Fixed(vars.clone())).is_err());
            vars.insert("TR_AUTH".into(), "user:pass".into());
            let env = EnvMode::Fixed(vars);
            let settings = load_settings(&dir, &cli, &env)?;
            assert_ne!(
                settings.get("rpc_authentication_required"),
                Some(&Value::Bool(true))
            );
            let authorization = credentials(&env)?.ok_or("missing TR_AUTH credentials")?;
            assert_eq!(authorization, "Basic dXNlcjpwYXNz");
        }
        Ok(())
    }

    #[test]
    fn healthcheck_and_daemon_settings_parity() -> Result<(), Box<dyn std::error::Error>> {
        type Row<'a> = (
            &'a str,
            Option<&'a str>,
            &'a [(&'a str, &'a str)],
            &'a [&'a str],
        );
        let rows: &[Row<'_>] = &[
            ("defaults", None, &[], &[]),
            (
                "settings_json",
                Some(
                    r#"{"rpc-bind-address":"127.0.0.1","rpc-port":9191,"rpc-url":"/custom/","rpc-authentication-required":true}"#,
                ),
                &[],
                &[],
            ),
            (
                "tr_setting_env",
                Some(r#"{"rpc-port":9191,"rpc-url":"/file/"}"#),
                &[
                    ("TR_SETTING_RPC_BIND_ADDRESS", "127.0.0.1"),
                    ("TR_SETTING_RPC_PORT", "9292"),
                    ("TR_SETTING_RPC_URL", "/env/"),
                    ("TR_SETTING_RPC_AUTHENTICATION_REQUIRED", "true"),
                ],
                &[],
            ),
            (
                "strict_profile",
                None,
                &[("TR_PRIVACY_PROFILE", "vpn-strict")],
                &[],
            ),
            (
                "cli_flags",
                None,
                &[
                    ("TR_SETTING_RPC_PORT", "9292"),
                    ("TR_SETTING_RPC_AUTHENTICATION_REQUIRED", "false"),
                ],
                &["--rpc-bind-address", "127.0.0.1", "-p", "9393", "--auth"],
            ),
            (
                "paired_creds_auth_false",
                Some(r#"{"rpc-authentication-required":false}"#),
                &[
                    ("TRANSMISSION_RPC_USERNAME", "alice"),
                    ("TRANSMISSION_RPC_PASSWORD", "secret"),
                ],
                &[],
            ),
            (
                "paired_creds_cli_no_auth",
                Some(r#"{"rpc-authentication-required":true}"#),
                &[
                    ("TRANSMISSION_RPC_USERNAME", "alice"),
                    ("TRANSMISSION_RPC_PASSWORD", "secret"),
                ],
                &["--no-auth"],
            ),
        ];

        for &(name, json_body, env_pairs, args) in rows {
            let dir = unique_temp_root(&format!("tr-probe-parity-{name}"));
            fs::create_dir(&dir)?;
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                if let Some(body) = json_body {
                    fs::write(dir.join("settings.json"), body)?;
                }
                let env = EnvMode::Fixed(
                    env_pairs
                        .iter()
                        .map(|&(k, v)| (k.into(), v.into()))
                        .collect(),
                );
                let cli = Cli::parse(args)?;
                let lock = acquire_config_lock(&dir)?;
                let daemon = config_load(&dir, &lock, &cli, &env)?;
                let probe = load_settings(&dir, &cli, &env)?;
                let daemon_map = daemon
                    .engine
                    .raw_settings
                    .as_object()
                    .ok_or("daemon raw_settings not an object")?;
                assert_eq!(
                    pick(&probe),
                    pick(daemon_map),
                    "row {name} differed: fields={FIELDS:?}"
                );
                Ok(())
            })();
            let _ = fs::remove_dir_all(&dir);
            result?;
        }
        Ok(())
    }
}
