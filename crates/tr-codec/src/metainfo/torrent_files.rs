use super::limits;
use super::{TorrentFile, TorrentMetainfo, ensure_unique_paths, sanitize_subpath};
use crate::CodecError;

pub(super) fn new_file(path: String, length: u64, is_pad: bool) -> TorrentFile {
    TorrentFile {
        path,
        length,
        begin_piece: 0,
        end_piece: 0,
        is_pad,
    }
}

#[derive(Default)]
pub(super) struct FileEntryAcc {
    paths: limits::PathBuilder,
    length: u64,
    is_pad: bool,
    seen_utf8_path: bool,
}

impl FileEntryAcc {
    pub(super) fn set_length(&mut self, length: u64) {
        self.length = length;
    }

    pub(super) fn on_attr(&mut self, attr: &[u8]) {
        self.is_pad = attr.contains(&b'p');
    }

    pub(super) fn on_path_list_start(&mut self, key: &[u8]) {
        if key == b"path.utf-8" {
            self.paths.clear_current();
            self.seen_utf8_path = true;
        } else if key == b"path" && !self.seen_utf8_path {
            self.paths.clear_current();
        }
    }

    pub(super) fn on_path_component(&mut self, key: &[u8], raw: &[u8]) -> Result<(), CodecError> {
        if key == b"path.utf-8" || (key == b"path" && !self.seen_utf8_path) {
            self.paths.push_component(raw)?;
        }
        Ok(())
    }

    pub(super) fn finish_file(&mut self) -> Result<TorrentFile, CodecError> {
        let path = self.paths.finish_file()?;
        let file = new_file(path, self.length, self.is_pad);
        self.length = 0;
        self.is_pad = false;
        self.seen_utf8_path = false;
        Ok(file)
    }
}

pub(super) fn finalize_info_paths(t: &mut TorrentMetainfo) -> Result<(), CodecError> {
    let root = sanitize_subpath(&t.name, true);
    limits::validate_joined_paths(&t.files, &root)?;
    ensure_unique_paths(&t.files)?;
    for f in t.files.iter_mut().filter(|_| !root.is_empty()) {
        f.path = format!("{root}/{}", f.path);
    }
    Ok(())
}
