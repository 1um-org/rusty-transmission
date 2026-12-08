//! Config, environment and credential loading shared by the probes.

use http::StatusCode;
use http::header::HeaderValue;
use serde_json::{Map, Value};
use std::path::Path;
use tr_engine::EnvMode;

use super::{ProbeResponse, failure, probe_error};
use crate::DaemonError;
use crate::cli::{Cli, default_download_dir};
use crate::config_load::read_existing;

pub(super) fn load_settings(
    directory: &Path,
    cli: &Cli,
    env: &EnvMode,
) -> Result<Map<String, Value>, DaemonError> {
    let profile = cli.profile(env).map_err(probe_error)?;
    let mut file = read_existing(directory, profile)
        .map_err(probe_error)?
        .unwrap_or_default();
    if profile.is_strict() {
        file.entry("rpc_bind_address")
            .or_insert_with(|| Value::from("127.0.0.1"));
    }
    let (settings, _) = cli
        .merged_settings(file, env_settings(env)?, &default_download_dir(env))
        .map_err(probe_error)?;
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

fn env_settings(env: &EnvMode) -> Result<Vec<(String, String)>, DaemonError> {
    let vars: Vec<_> = match env {
        EnvMode::Fixed(vars) => vars
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
        EnvMode::Process => std::env::vars_os().collect(),
    };
    vars.into_iter()
        .filter_map(
            |(key, value)| match (key.into_string(), value.into_string()) {
                (Ok(key), Ok(value)) if key.starts_with("TR_SETTING_") => Some(Ok((key, value))),
                (Ok(key), Err(_)) if key.starts_with("TR_SETTING_") => {
                    Some(Err(failure(format!("invalid environment setting {key}"))))
                }
                _ => None,
            },
        )
        .collect()
}

pub(super) fn validate_telemetry(response: ProbeResponse) -> Result<String, DaemonError> {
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
