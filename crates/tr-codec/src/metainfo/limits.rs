use super::{TorrentFile, convert_utf8, sanitize_subpath};
use crate::CodecError;

pub const MAX_NAME_BYTES: usize = 255;
pub const MAX_PATH_BYTES: usize = 4_096;
pub const MAX_TOTAL_PATH_BYTES: usize = 32 * 1024 * 1024;

fn inv(msg: &'static str) -> CodecError {
    CodecError::Invalid(msg.into())
}

fn nul_prefix(raw: &[u8]) -> &[u8] {
    raw.split(|&b| b == 0).next().unwrap_or(&[])
}

fn trim_slashes(mut bytes: &[u8]) -> &[u8] {
    while let Some((&b'/', rest)) = bytes.split_first() {
        bytes = rest;
    }
    while let Some((&b'/', rest)) = bytes.split_last() {
        bytes = rest;
    }
    bytes
}

pub(crate) fn checked_piece_size(val: i64) -> Result<u32, CodecError> {
    u32::try_from(val)
        .ok()
        .filter(|&n| n <= crate::geometry::BlockInfo::MAX_PIECE_SIZE)
        .ok_or_else(|| inv("piece length out of range"))
}

pub(crate) fn checked_name(raw: &[u8]) -> Result<String, CodecError> {
    if nul_prefix(raw).len() > MAX_NAME_BYTES {
        return Err(inv("info name too long"));
    }
    let name = convert_utf8(raw);
    if name.len() > MAX_NAME_BYTES {
        return Err(inv("info name too long"));
    }
    Ok(name)
}

pub(crate) fn checked_single_file_path(name: &str) -> Result<String, CodecError> {
    let path = sanitize_subpath(name, true);
    if path.is_empty() {
        return Err(inv("invalid single-file name"));
    }
    if path.len() > MAX_PATH_BYTES {
        return Err(inv("file path too long"));
    }
    Ok(path)
}

#[derive(Default)]
pub(crate) struct PathBuilder {
    parts: Vec<String>,
    part_len: usize,
    total_bytes: usize,
}

impl PathBuilder {
    pub(crate) fn clear_current(&mut self) {
        self.parts.clear();
        self.part_len = 0;
    }

    pub(crate) fn push_component(&mut self, raw: &[u8]) -> Result<(), CodecError> {
        if !cfg!(windows) && trim_slashes(nul_prefix(raw)).len() > MAX_PATH_BYTES {
            return Err(inv("file path too long"));
        }
        let comp = sanitize_subpath(&convert_utf8(raw), true);
        if comp.is_empty() {
            return Ok(());
        }
        let sep = usize::from(!self.parts.is_empty());
        let next_len = self.part_len.saturating_add(sep).saturating_add(comp.len());
        if next_len > MAX_PATH_BYTES {
            return Err(inv("file path too long"));
        }
        self.part_len = next_len;
        self.parts.push(comp);
        Ok(())
    }

    pub(crate) fn finish_file(&mut self) -> Result<String, CodecError> {
        self.part_len = 0;
        let path = core::mem::take(&mut self.parts).join("/");
        if path.is_empty() {
            return Err(inv("invalid path []"));
        }
        if path.len() > MAX_PATH_BYTES {
            return Err(inv("file path too long"));
        }
        self.total_bytes = self.total_bytes.saturating_add(path.len());
        if self.total_bytes > MAX_TOTAL_PATH_BYTES {
            return Err(inv("total file paths too large"));
        }
        Ok(path)
    }
}

pub(crate) fn validate_joined_paths(files: &[TorrentFile], root: &str) -> Result<(), CodecError> {
    let prefix_len = if root.is_empty() {
        0
    } else {
        root.len().saturating_add(1)
    };
    let mut total = 0usize;
    for f in files {
        let joined = f.path.len().saturating_add(prefix_len);
        if joined > MAX_PATH_BYTES {
            return Err(inv("file path too long"));
        }
        total = total.saturating_add(joined);
        if total > MAX_TOTAL_PATH_BYTES {
            return Err(inv("total file paths too large"));
        }
    }
    Ok(())
}
