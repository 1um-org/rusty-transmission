#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use tr_codec::CodecError;
use tr_codec::json::Value;
use tr_codec::metainfo::{MagnetMetainfo, parse_magnet};
use tr_codec::url::Url;

use crate::error::{EngineError, TorrentError};
use crate::session::settings;
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{set_file_priorities, set_files_wanted};

use super::{EngineConfig, MAX_METAINFO_BYTES, command_error, invalid, validate_storage};

pub(in crate::session) struct AddRequest {
    pub source: AddSource,
    pub(super) args: Value,
    pub(super) download_dir: String,
    pub(super) incomplete_dir: Option<String>,
}

pub(in crate::session) enum AddSource {
    Metainfo(Vec<u8>),
    Magnet(MagnetMetainfo),
    Url {
        url: String,
        cookies: Option<String>,
    },
    Path(PathBuf),
}

pub(in crate::session) fn prepare_add(
    config: &EngineConfig,
    args: Value,
) -> Result<AddRequest, EngineError> {
    let download_dir = args
        .get("download_dir")
        .and_then(Value::as_str)
        .or_else(|| {
            config
                .raw_settings
                .get("download_dir")
                .and_then(Value::as_str)
        })
        .filter(|path| !path.is_empty())
        .ok_or_else(|| invalid("missing download_dir"))?
        .to_owned();
    validate_storage(config, Path::new(&download_dir))?;
    let incomplete_dir = config
        .raw_settings
        .get("incomplete_dir")
        .and_then(Value::as_str)
        .filter(|path| {
            !path.is_empty()
                && settings::flag(&config.raw_settings, "incomplete_dir_enabled", false)
        })
        .map(str::to_owned);
    if let Some(path) = &incomplete_dir {
        validate_storage(config, Path::new(path))?;
    }
    labels(&args)?;
    let filename = args
        .get("filename")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty());
    let source = if let Some(name) = filename {
        if name.starts_with("magnet:") {
            AddSource::Magnet(parse_magnet(name)?)
        } else if let Ok(magnet) = parse_magnet(name) {
            AddSource::Magnet(magnet)
        } else if let Some((scheme, _)) = name.split_once("://") {
            if !matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https") {
                return Err(command_error(TorrentError::UnsupportedUrlScheme(
                    scheme.into(),
                )));
            }
            Url::parse(name).map_err(|_| invalid("invalid torrent URL"))?;
            AddSource::Url {
                url: name.to_owned(),
                cookies: args
                    .get("cookies")
                    .and_then(Value::as_str)
                    .filter(|_| !config.profile.is_strict())
                    .map(str::to_owned),
            }
        } else {
            let path = PathBuf::from(name);
            let path = if config.profile.is_strict() {
                validate_storage(config, &path)?;
                path
            } else {
                std::path::absolute(path)?
            };
            AddSource::Path(path)
        }
    } else if let Some(encoded) = args.get("metainfo").and_then(Value::as_str) {
        AddSource::Metainfo(decode_base64(encoded)?)
    } else {
        return Err(invalid("missing torrent source"));
    };
    Ok(AddRequest {
        source,
        args,
        download_dir,
        incomplete_dir,
    })
}

fn decode_base64(encoded: &str) -> Result<Vec<u8>, EngineError> {
    let mut bytes = Vec::new();
    let mut quartet = Vec::with_capacity(4);
    let mut ended = false;
    for digit in encoded.bytes().filter(|b| !b.is_ascii_whitespace()) {
        if ended {
            return Err(invalid("invalid base64 padding"));
        }
        quartet.push(digit);
        if let [a, b, c, d] = quartet.as_slice() {
            let a = base64_digit(*a)?;
            let b = base64_digit(*b)?;
            let len = match (*c, *d) {
                (b'=', b'=') if b & 15 == 0 => 1,
                (b'=', _) => return Err(invalid("invalid base64 padding")),
                (_, b'=') => 2,
                _ => 3,
            };
            if bytes.len() + len > MAX_METAINFO_BYTES {
                return Err(CodecError::TooLarge {
                    max: MAX_METAINFO_BYTES,
                }
                .into());
            }
            bytes.push((a << 2) | (b >> 4));
            if len > 1 {
                let c = base64_digit(*c)?;
                bytes.push((b << 4) | (c >> 2));
                if len == 3 {
                    bytes.push((c << 6) | base64_digit(*d)?);
                } else if c & 3 != 0 {
                    return Err(invalid("invalid base64 padding"));
                }
            }
            quartet.clear();
            ended = len < 3;
        }
    }
    if !quartet.is_empty() {
        return Err(invalid("incomplete base64 data"));
    }
    Ok(bytes)
}

fn base64_digit(digit: u8) -> Result<u8, EngineError> {
    match digit {
        b'A'..=b'Z' => Ok(digit - b'A'),
        b'a'..=b'z' => Ok(digit - b'a' + 26),
        b'0'..=b'9' => Ok(digit - b'0' + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        _ => Err(invalid("invalid base64 digit")),
    }
}

pub(super) fn number<T: TryFrom<u64>>(args: &Value, field: &str) -> Result<Option<T>, EngineError> {
    args.get(field)
        .map(|value| {
            value
                .as_u64()
                .and_then(|number| T::try_from(number).ok())
                .ok_or_else(|| invalid(format!("invalid {field}")))
        })
        .transpose()
}

pub(super) fn priority(value: i64) -> Result<i8, EngineError> {
    if (-1..=1).contains(&value) {
        Ok(value as i8)
    } else {
        Err(invalid("invalid bandwidth_priority"))
    }
}

pub(super) fn labels(args: &Value) -> Result<Option<Vec<String>>, EngineError> {
    let Some(value) = args.get("labels") else {
        return Ok(None);
    };
    let values = value
        .as_array()
        .ok_or_else(|| invalid("labels must be an array"))?;
    let mut labels = Vec::new();
    for value in values {
        let label = value
            .as_str()
            .map(str::trim)
            .ok_or_else(|| invalid("labels must be strings"))?;
        if label.is_empty() || label.contains(',') {
            return Err(invalid("invalid label"));
        }
        if !labels.iter().any(|prior| prior == label) {
            labels.push(label.to_owned());
        }
    }
    Ok(Some(labels))
}

pub(super) struct FileOptions(Vec<(FileEdit, Vec<usize>)>);

#[derive(Clone, Copy)]
enum FileEdit {
    Wanted(bool),
    Priority(i8),
}

impl FileOptions {
    pub(super) fn parse(args: &Value, count: usize, adding: bool) -> Result<Self, EngineError> {
        const UNWANTED: (&str, FileEdit) = ("files_unwanted", FileEdit::Wanted(false));
        const WANTED: (&str, FileEdit) = ("files_wanted", FileEdit::Wanted(true));
        const LOW: (&str, FileEdit) = ("priority_low", FileEdit::Priority(-1));
        const NORMAL: (&str, FileEdit) = ("priority_normal", FileEdit::Priority(0));
        const HIGH: (&str, FileEdit) = ("priority_high", FileEdit::Priority(1));
        let fields = if adding {
            [UNWANTED, WANTED, LOW, NORMAL, HIGH]
        } else {
            [UNWANTED, WANTED, HIGH, LOW, NORMAL]
        };
        let mut edits = Vec::new();
        for (key, edit) in fields {
            let Some(value) = args.get(key) else {
                continue;
            };
            let values = value
                .as_array()
                .ok_or_else(|| invalid(format!("invalid {key}")))?;
            let mut indices = Vec::new();
            if values.is_empty() && !adding {
                indices.extend(0..count);
            }
            for value in values {
                let index = value
                    .as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .filter(|index| *index < count)
                    .ok_or_else(|| invalid(format!("invalid file index in {key}")))?;
                indices.push(index);
            }
            edits.push((edit, indices));
        }
        Ok(Self(edits))
    }

    pub(super) fn apply(self, entry: &mut TorrentEntry) -> Result<(), TorrentError> {
        for (edit, files) in self.0 {
            match edit {
                FileEdit::Wanted(wanted) => {
                    set_files_wanted(entry, &files, wanted)?;
                }
                FileEdit::Priority(priority) => {
                    set_file_priorities(entry, &files, priority)?;
                    entry.flags.bump_priority();
                }
            }
        }
        Ok(())
    }
}
