//! Upstream settings defaults and the CLI/file/environment merge.

use std::fs;
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use tr_codec::CodecError;
use tr_codec::compat::{Style, convert_incoming};
use tr_codec::json::state_files::{encode_settings, parse_settings};
use tr_codec::settings_schema::{
    SettingDefault, SettingType, SettingsSchema, normalize_setting_value,
};
use tr_engine::EnvMode;

use super::{Cli, CliError, Edit};

const OVERRIDE_PREFIX: &str = "TR_SETTING_";
const MAX_SETTINGS_BYTES: usize = 32 * 1024 * 1024;

impl Cli {
    pub fn config_path(&self, env: &EnvMode) -> PathBuf {
        self.config_dir
            .clone()
            .or_else(|| {
                env.var_os("TRANSMISSION_HOME")
                    .filter(|dir| !dir.is_empty())
                    .map(PathBuf::from)
            })
            .unwrap_or_else(|| default_config_dir(env))
    }

    pub fn merged_settings(
        &self,
        file: Map<String, Value>,
        env: impl IntoIterator<Item = (String, String)>,
        download_dir: &Path,
    ) -> Result<(Map<String, Value>, Vec<String>), CliError> {
        self.merged_settings_dyn(file, &mut env.into_iter(), download_dir)
    }

    fn merged_settings_dyn(
        &self,
        file: Map<String, Value>,
        env: &mut dyn Iterator<Item = (String, String)>,
        download_dir: &Path,
    ) -> Result<(Map<String, Value>, Vec<String>), CliError> {
        let schema = SettingsSchema::canonical();
        let mut warnings = Vec::new();
        let mut settings: Map<_, _> = schema
            .specs()
            .iter()
            .filter(|spec| spec.key != "preferred_transports")
            .filter_map(|spec| {
                let value = match spec.effective_default(true) {
                    SettingDefault::RuntimeXdgDownloads => {
                        Value::from(download_dir.to_string_lossy().into_owned())
                    }
                    default => default.to_json()?,
                };
                Some((spec.key.to_owned(), value))
            })
            .collect();
        let mut file = Value::Object(file);
        convert_incoming(&mut file, Style::Tr5);
        if let Value::Object(mut file) = file {
            file.iter_mut()
                .for_each(|(k, v)| normalize_setting_value(k, v));
            let (mut good, bad): (Vec<_>, Vec<_>) = file.into_iter().partition(|(key, value)| {
                schema
                    .lookup(key)
                    .is_none_or(|spec| type_matches(spec.ty, value))
            });
            for (key, value) in bad {
                let expected = schema.lookup(&key).map_or("", |spec| type_name(spec.ty));
                warnings.push(format!(
                    "Ignoring wrong-typed value for {} in settings.json: expected {expected}, got {}; using default",
                    key.replace('_', "-"),
                    json_kind(&value)
                ));
            }
            for (key, value) in &mut good {
                if let Some(spec) = schema.lookup(key) {
                    check_numeric(key, spec.ty, value)?;
                }
            }
            settings.extend(good);
        }
        warnings.extend(apply_environment(&mut settings, env)?);
        for edit in &self.edits {
            match edit {
                Edit::Set(key, value) => {
                    settings.insert((*key).to_owned(), value.clone());
                }
                Edit::Utp(enable) => adjust_utp(&mut settings, *enable),
            }
        }
        Ok((settings, warnings))
    }

    pub fn dump_settings(
        &self,
        env: &EnvMode,
        overrides: impl IntoIterator<Item = (String, String)>,
    ) -> Result<String, CliError> {
        let path = self.config_path(env).join("settings.json");
        let file = match fs::File::open(path) {
            Ok(file) => read_settings_file(file)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Map::new(),
            Err(error) => return Err(error.into()),
        };
        let (settings, warnings) =
            self.merged_settings(file, overrides, &default_download_dir(env))?;
        for warning in warnings {
            writeln!(io::stderr().lock(), "{warning}")?;
        }
        Ok(encode_settings(&settings)?)
    }
}

pub fn default_config_dir(env: &EnvMode) -> PathBuf {
    #[cfg(target_os = "macos")]
    let directory = home(env).join("Library/Application Support");
    #[cfg(not(target_os = "macos"))]
    let directory = xdg_config(env);
    directory.join("transmission-daemon")
}

pub fn default_download_dir(env: &EnvMode) -> PathBuf {
    let home = home(env);
    let config = xdg_config(env).join("user-dirs.dirs");
    if let Ok(content) = fs::read_to_string(config)
        && let Some((_, value)) = content.split_once("XDG_DOWNLOAD_DIR=\"")
        && let Some((value, _)) = value.split_once('"')
        && !value.is_empty()
    {
        return PathBuf::from(value.replacen("$HOME", &home.to_string_lossy(), 1));
    }
    home.join("Downloads")
}

fn home(env: &EnvMode) -> PathBuf {
    env.var_os("HOME")
        .filter(|value| !value.is_empty())
        .map_or_else(|| PathBuf::from("."), PathBuf::from)
}

fn xdg_config(env: &EnvMode) -> PathBuf {
    env.var_os("XDG_CONFIG_HOME")
        .filter(|dir| !dir.is_empty())
        .map_or_else(|| home(env).join(".config"), PathBuf::from)
}

pub fn apply_environment(
    settings: &mut Map<String, Value>,
    env: impl IntoIterator<Item = (String, String)>,
) -> Result<Vec<String>, CliError> {
    let schema = SettingsSchema::canonical();
    let mut warnings = Vec::new();
    for (name, value) in env {
        if let Some(key) = name.strip_prefix(OVERRIDE_PREFIX) {
            let (key, value) = schema
                .validate_env(key, &value)
                .map_err(|_| CliError::Environment(name))?;
            if let Some(spec) = schema.lookup(key) {
                settings.remove(spec.legacy_key);
            }
            settings.remove(&key.replace('_', "-"));
            settings.insert(key.to_owned(), value);
        } else if name.to_ascii_uppercase().starts_with(OVERRIDE_PREFIX) {
            let msg = format!("Ignoring mixed-case setting environment name {name:?}");
            warnings.push(msg);
        }
    }
    Ok(warnings)
}

pub(crate) fn apply_env_mode(
    settings: &mut Map<String, Value>,
    env: &EnvMode,
) -> Result<Vec<String>, CliError> {
    let vars = match env {
        EnvMode::Fixed(vars) => vars.clone(),
        EnvMode::Process => std::env::vars_os().collect(),
    };
    let pairs = vars
        .into_iter()
        .filter_map(|(k, v)| match (k.into_string(), v.into_string()) {
            (Ok(k), Ok(v)) => Some(Ok((k, v))),
            (Ok(k), Err(_)) if k.starts_with(OVERRIDE_PREFIX) => {
                Some(Err(CliError::Environment(k)))
            }
            _ => None,
        })
        .collect::<Result<Vec<_>, _>>()?;
    apply_environment(settings, pairs)
}

fn read_settings_file(file: fs::File) -> Result<Map<String, Value>, CliError> {
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a regular file").into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_SETTINGS_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    let max = MAX_SETTINGS_BYTES;
    if bytes.len() > max {
        return Err(CodecError::TooLarge { max }.into());
    }
    if bytes.is_empty() {
        return Ok(Map::new());
    }
    Ok(parse_settings(&bytes)?)
}

fn check_numeric(key: &str, ty: SettingType, value: &mut Value) -> Result<(), CliError> {
    let ok = match ty {
        SettingType::Uint => {
            value.as_u64().is_some()
                || normalize_int_float(value, 0.0, u64::MAX as f64, |n| Value::from(n as u64))
        }
        SettingType::Int => {
            value.as_i64().is_some()
                || normalize_int_float(value, i64::MIN as f64, i64::MAX as f64, |n| {
                    Value::from(n as i64)
                })
        }
        SettingType::Double => value.as_f64().is_some_and(f64::is_finite),
        _ => true,
    };
    if ok {
        return Ok(());
    }
    let msg = format!("invalid numeric value for {}", key.replace('_', "-"));
    Err(CodecError::Invalid(msg).into())
}

fn normalize_int_float(value: &mut Value, min: f64, sup: f64, build: fn(f64) -> Value) -> bool {
    let Some(n) = value
        .as_f64()
        .filter(|&f| f.is_finite() && f.fract() == 0.0 && f >= min && f < sup)
    else {
        return false;
    };
    *value = build(n);
    true
}

fn type_name(ty: SettingType) -> &'static str {
    match ty {
        SettingType::Bool => "boolean",
        SettingType::Uint | SettingType::Int | SettingType::Double => "number",
        SettingType::Str => "string",
        SettingType::StrOrNull => "string or null",
        SettingType::Array => "array",
    }
}

fn json_kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn type_matches(ty: SettingType, value: &Value) -> bool {
    match ty {
        SettingType::Bool => value.is_boolean(),
        SettingType::Uint | SettingType::Int | SettingType::Double => value.is_number(),
        SettingType::Str => value.is_string(),
        SettingType::StrOrNull => value.is_string() || value.is_null(),
        SettingType::Array => value.is_array(),
    }
}

fn adjust_utp(settings: &mut Map<String, Value>, enable: bool) {
    const KEY: &str = "preferred_transports";
    settings.insert("utp_enabled".to_owned(), enable.into());
    if settings
        .get(KEY)
        .and_then(Value::as_str)
        .is_some_and(|protocol| enable != (protocol == "utp"))
    {
        settings.remove(KEY);
    }
    let Some(transports) = settings.get_mut(KEY).and_then(Value::as_array_mut) else {
        return;
    };
    if enable {
        if transports.iter().all(|value| value.as_str() != Some("utp")) {
            transports.insert(0, "utp".into());
        }
    } else {
        transports.retain(|transport| transport.as_str() != Some("utp"));
    }
}
