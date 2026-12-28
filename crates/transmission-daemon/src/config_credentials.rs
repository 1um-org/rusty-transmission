//! RPC credential precedence and storage hashing.

use serde_json::{Map, Value};
use tr_codec::crypto::ssha1;
use tr_engine::{EngineError, EnvMode, RngMode};

use crate::DaemonError;
use crate::cli::CliError;

pub(crate) fn read_rpc_pair(env: &EnvMode) -> Result<Option<(String, String)>, CliError> {
    let credential = |name| -> Result<Option<String>, CliError> {
        env.var_os(name)
            .filter(|value| !value.is_empty())
            .map(|value| value.into_string().map_err(|_| CliError::Invalid(name)))
            .transpose()
    };
    let username = credential("TRANSMISSION_RPC_USERNAME")?;
    let password = credential("TRANSMISSION_RPC_PASSWORD")?;
    match (username, password) {
        (None, None) => Ok(None),
        (Some(username), Some(password)) => Ok(Some((username, password))),
        _ => Err(CliError::Message(
            "set both TRANSMISSION_RPC_USERNAME and TRANSMISSION_RPC_PASSWORD".into(),
        )),
    }
}

/// Apply the container credential pair after generic setting overrides.
pub(super) fn apply_rpc_environment(
    settings: &mut Map<String, Value>,
    previous_password: Option<&Value>,
    env: &EnvMode,
    rng: &mut RngMode,
) -> Result<(), DaemonError> {
    let Some((username, password)) = read_rpc_pair(env)? else {
        return Ok(());
    };
    let password = match previous_password.and_then(Value::as_str) {
        Some(stored) if ssha1::verify(stored, &password) => stored.to_owned(),
        _ => salted(&password, rng)?,
    };
    settings.insert("rpc_authentication_required".into(), true.into());
    settings.insert("rpc_username".into(), username.into());
    settings.insert("rpc_password".into(), password.into());
    Ok(())
}

pub(crate) fn salt_password(
    settings: &mut Map<String, Value>,
    rng: &mut RngMode,
) -> Result<(), EngineError> {
    if let Some(value) = settings.get_mut("rpc_password")
        && let Some(password) = value.as_str()
        && !password.is_empty()
        && !ssha1::is_salted_format(password)
    {
        *value = salted(password, rng)?.into();
    }
    Ok(())
}

fn salted(password: &str, rng: &mut RngMode) -> Result<String, EngineError> {
    let mut entropy = [0; 8];
    rng.fill_bytes(&mut entropy)?;
    Ok(ssha1::hash_from_entropy(password, entropy))
}
