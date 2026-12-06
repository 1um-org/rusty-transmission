#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use tr_codec::base64_decode_capped;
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
    pub(in crate::session) sync: bool,
}

pub(in crate::session) enum AddSource {
    Metainfo(Vec<u8>),
    Magnet(MagnetMetainfo),
    Url {
        url: String,
        cookies: Option<String>,
    },
}

pub(in crate::session) fn prepare_add(
    config: &EngineConfig,
    args: Value,
    sync: bool,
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
            AddSource::Metainfo(super::read_metainfo_path(config, &path)?)
        }
    } else if let Some(encoded) = args.get("metainfo").and_then(Value::as_str) {
        AddSource::Metainfo(base64_decode_capped(encoded, MAX_METAINFO_BYTES)?)
    } else {
        return Err(invalid("missing torrent source"));
    };
    Ok(AddRequest {
        source,
        args,
        download_dir,
        incomplete_dir,
        sync,
    })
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
    pub(super) fn parse(
        args: &Value,
        count: Option<usize>,
        adding: bool,
    ) -> Result<Self, EngineError> {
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
            if values.is_empty()
                && !adding
                && let Some(count) = count
            {
                indices.extend(0..count);
            }
            for value in values {
                let index = value
                    .as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .filter(|index| count.is_none_or(|n| *index < n))
                    .ok_or_else(|| invalid(format!("invalid file index in {key}")))?;
                indices.push(index);
            }
            edits.push((edit, indices));
        }
        Ok(Self(edits))
    }

    pub(super) fn apply(self, entry: &mut TorrentEntry) -> Result<(), TorrentError> {
        if !entry.torrent.has_metadata() {
            if self.0.iter().any(|(_, files)| !files.is_empty()) {
                let pending = entry.flags.pending_file_options.get_or_insert_default();
                for (edit, files) in self.0 {
                    match edit {
                        FileEdit::Wanted(true) => pending.wanted.extend(files),
                        FileEdit::Wanted(false) => pending.unwanted.extend(files),
                        FileEdit::Priority(-1) => pending.priority_low.extend(files),
                        FileEdit::Priority(0) => pending.priority_normal.extend(files),
                        FileEdit::Priority(_) => pending.priority_high.extend(files),
                    }
                }
            }
            return Ok(());
        }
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

pub(in crate::session) fn write_coalesced(
    id: u64,
    writes: &[(u32, bytes::Bytes)],
    buf: &mut Vec<u8>,
    store: &mut dyn crate::disk::cache::BlockStorage,
) -> Result<(), EngineError> {
    const BLOCK_BYTES: u64 = tr_codec::geometry::BlockInfo::BLOCK_SIZE as u64;
    let mut idx = 0;
    while let Some((first_blk, first_data)) = writes.get(idx) {
        buf.clear();
        let (mut next, mut single, mut end) =
            (first_blk.saturating_add(1), Some(first_data), idx + 1);
        if first_data.len() == BLOCK_BYTES as usize {
            while let Some((b, d)) = writes.get(end) {
                let cur = single.map_or(buf.len(), bytes::Bytes::len);
                if *b != next || cur + d.len() > 256 * 1024 {
                    break;
                }
                if let Some(first) = single.take() {
                    buf.extend_from_slice(first);
                }
                buf.extend_from_slice(d);
                next = b.saturating_add(1);
                end += 1;
                if d.len() != BLOCK_BYTES as usize {
                    break;
                }
            }
        }
        let slice = single.map_or(buf.as_slice(), |b| b.as_ref());
        store.write_torrent_bytes(id, u64::from(*first_blk) * BLOCK_BYTES, slice)?;
        idx = end;
    }
    Ok(())
}
