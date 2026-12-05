#![forbid(unsafe_code)]

use std::path::Path;

use tr_codec::crypto::Sha1Hasher;
use tr_codec::geometry::BlockInfo;

use crate::disk::ConfinedDir;
use crate::disk::open_files::OpenFiles;
use crate::error::{EngineError, TorrentError};
use crate::peer::wire::piece_io::PieceStorage;
use crate::seams::EngineSeams;
use crate::session::EngineConfig;
use crate::session::scripts::{HookResult, ScriptEvent, submit_hook};
use crate::spawner::DnsProcPool;
use crate::torrent::completion::{self, CompletionIo, PieceCompletion};
use crate::torrent::state::TorrentEntry;
use crate::torrent::verify::apply_piece_result;

use super::invalid;

pub use crate::torrent::completion::recheck_completeness as completion_actions;

pub fn on_block_received(entry: &mut TorrentEntry, block: u32) -> Result<Vec<u32>, TorrentError> {
    let geometry = entry.torrent.blocks;
    if block >= geometry.block_count() {
        return Err(invalid("disk result has an invalid block index"));
    }
    let index = block as usize;
    if entry.torrent.completed_blocks.test(index) {
        return Ok(Vec::new());
    }
    entry.torrent.completed_blocks.set(index, true);
    entry.flags.mark_dirty(&mut entry.torrent);
    entry.resume.downloaded = Some(
        entry
            .resume
            .downloaded
            .unwrap_or_default()
            .saturating_add(u64::from(geometry.block_size_at(block))),
    );
    let first = geometry.block_loc(block).piece;
    let last = geometry.block_last_loc(block).piece;
    Ok((first..=last)
        .filter(|&piece| piece_ready(entry, piece))
        .collect())
}

fn piece_ready(entry: &TorrentEntry, piece: u32) -> bool {
    let torrent = &entry.torrent;
    let span = torrent.blocks.block_span_for_piece(piece);
    piece < torrent.blocks.piece_count()
        && span.begin < span.end
        && torrent
            .completed_blocks
            .count_range(span.begin as usize, span.end as usize)
            == (span.end - span.begin) as usize
}

pub fn check_piece(
    entry: &TorrentEntry,
    piece: u32,
    storage: &mut PieceStorage<'_>,
) -> Result<bool, TorrentError> {
    let torrent = &entry.torrent;
    let expected = torrent
        .metainfo
        .as_ref()
        .and_then(|m| m.pieces.get(piece as usize))
        .ok_or_else(|| invalid("piece has no expected hash"))?;
    let mut block = [0; BlockInfo::BLOCK_SIZE as usize];
    let mut hasher = Sha1Hasher::new();
    let span = torrent.blocks.byte_span_for_piece(piece);
    let mut offset = span.begin;
    while offset < span.end {
        let loc = torrent.blocks.byte_loc(offset);
        let available = torrent
            .blocks
            .block_size_at(loc.block)
            .saturating_sub(loc.block_offset);
        let len = (span.end - offset).min(u64::from(available)) as usize;
        let chunk = block
            .get_mut(..len)
            .filter(|slice| !slice.is_empty())
            .ok_or_else(|| invalid("piece hash made no progress"))?;
        storage.cache.read_block(
            torrent.id.0,
            loc.block,
            loc.block_offset,
            chunk,
            storage.files,
        )?;
        hasher.update(chunk);
        offset += len as u64;
    }
    Ok(&hasher.finalize() == expected)
}

pub fn on_piece_failed(entry: &mut TorrentEntry, piece: u32, now: i64) -> Result<(), TorrentError> {
    if piece >= entry.torrent.blocks.piece_count() {
        return Err(invalid("failed hash has an invalid piece index"));
    }
    let size = u64::from(entry.torrent.blocks.piece_size_at(piece));
    entry.resume.corrupt = Some(
        entry
            .resume
            .corrupt
            .unwrap_or_default()
            .saturating_add(size),
    );
    entry.resume.downloaded = Some(
        entry
            .resume
            .downloaded
            .unwrap_or_default()
            .saturating_sub(size),
    );
    apply_piece_result(&mut entry.torrent, piece, false);
    entry.torrent.mark_changed(now);
    entry.flags.mark_dirty(&mut entry.torrent);
    Ok(())
}

pub fn on_piece_completed(
    entry: &mut TorrentEntry,
    piece: u32,
    files: &mut OpenFiles,
    io: CompletionIo<'_>,
    flush: impl FnOnce() -> Result<(), TorrentError>,
) -> Result<PieceCompletion, TorrentError> {
    if !piece_ready(entry, piece) {
        return Err(invalid("cannot complete a piece with missing blocks"));
    }
    let now = io.now;
    let result = completion::on_piece_completed(entry, piece, files, io, flush)?;
    entry.torrent.mark_changed(now);
    Ok(result)
}

pub fn on_verified_files(entry: &TorrentEntry, files: &mut OpenFiles, io: &CompletionIo<'_>) {
    files.close_torrent(entry.torrent.id.0);
    completion::refresh_file_paths_after_verify(entry, io);
}

pub fn run_done_hook(
    pool: &mut DnsProcPool,
    config: &EngineConfig,
    seams: &EngineSeams,
    entry: &TorrentEntry,
    current_dir: &Path,
) -> Result<Option<HookResult>, EngineError> {
    submit_hook(pool, config, seams, ScriptEvent::Done, entry, current_dir)
}

pub struct MetadataServeDone {
    pub peer: crate::peer::PeerConnectionId,
    pub torrent: crate::torrent::TorrentId,
    pub piece: u32,
    pub total_size: u32,
    pub bytes: Result<Option<bytes::Bytes>, EngineError>,
}

impl MetadataServeDone {
    pub fn into_msg(&self) -> tr_codec::wire::ltep::UtMetadata<'_> {
        match &self.bytes {
            Ok(Some(data)) => tr_codec::wire::ltep::UtMetadata::Data {
                piece: self.piece,
                total_size: self.total_size as usize,
                data,
            },
            _ => tr_codec::wire::ltep::UtMetadata::Reject { piece: self.piece },
        }
    }
}

pub fn can_serve_metadata(entry: &TorrentEntry) -> bool {
    entry.torrent.state == crate::torrent::TorrentState::Running
        && !entry.flags.is_deleting
        && !entry
            .torrent
            .metainfo
            .as_ref()
            .is_some_and(|m| m.is_private)
}

pub fn prepare_metadata_serve(
    entry: &TorrentEntry,
    dir: &ConfinedDir,
    piece: u32,
) -> Result<
    Option<(
        ConfinedDir,
        tr_codec::InfoHash,
        tr_codec::metainfo::TorrentMetainfo,
        u32,
    )>,
    EngineError,
> {
    use tr_codec::wire::{MAX_METADATA_SIZE, METADATA_PIECE_SIZE};
    let Some(meta) =
        entry.torrent.metainfo.as_ref().filter(|m| {
            !m.is_private && m.info_dict_size > 0 && m.info_dict_size <= MAX_METADATA_SIZE
        })
    else {
        return Ok(None);
    };
    let Ok(total_size) = u32::try_from(meta.info_dict_size) else {
        return Ok(None);
    };
    if (piece as usize) > (meta.info_dict_size - 1) / METADATA_PIECE_SIZE {
        return Ok(None);
    }
    Ok(Some((
        dir.try_clone()?,
        entry.torrent.info_hash,
        meta.clone(),
        total_size,
    )))
}

pub fn read_metadata_piece(
    dir: &ConfinedDir,
    hash: tr_codec::InfoHash,
    meta: &tr_codec::metainfo::TorrentMetainfo,
    piece: u32,
    profile: crate::seams::PrivacyProfile,
) -> Result<Option<bytes::Bytes>, EngineError> {
    use tr_codec::wire::METADATA_PIECE_SIZE;
    let name = format!("{}.torrent", hash.to_hex());
    let opts = crate::disk::FileOpenOptions::new(nix::fcntl::OFlag::O_RDONLY, 0);
    let (file, _) = match dir.open_file(&name, opts, profile) {
        Ok(opened) => opened,
        Err(EngineError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let start = (piece as usize).saturating_mul(METADATA_PIECE_SIZE);
    let len = meta
        .info_dict_size
        .saturating_sub(start)
        .min(METADATA_PIECE_SIZE);
    let offset = meta.info_dict_offset.saturating_add(start);
    let end = offset.saturating_add(len);
    if len == 0 || file.metadata()?.len() < end as u64 {
        return Ok(None);
    }
    let mut buf = vec![0; len];
    crate::disk::inout::read_at_all(&file, &mut buf, offset as u64)?;
    Ok(Some(bytes::Bytes::from(buf)))
}

pub fn transport_prefs(raw: &tr_codec::json::Value) -> (bool, bool, bool) {
    let flag = |key| {
        raw.get(key)
            .and_then(tr_codec::json::Value::as_bool)
            .unwrap_or(true)
    };
    let (utp_flag, tcp_flag) = (flag("utp_enabled"), flag("tcp_enabled"));
    let Some(items) = raw
        .get("preferred_transports")
        .and_then(tr_codec::json::Value::as_array)
    else {
        return (utp_flag, tcp_flag, true);
    };
    let utp_pos = items.iter().position(|v| v.as_str() == Some("utp"));
    let tcp_pos = items.iter().position(|v| v.as_str() == Some("tcp"));
    let utp_first = match (utp_pos, tcp_pos) {
        (Some(u), Some(t)) => u <= t,
        (Some(_), None) => true,
        _ => false,
    };
    (
        utp_flag && utp_pos.is_some(),
        tcp_flag && tcp_pos.is_some(),
        utp_first,
    )
}

#[cfg(test)]
mod tests {
    use super::transport_prefs;
    use tr_codec::json::parse;

    #[test]
    fn transport_prefs_respects_tcp_enabled() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(transport_prefs(&parse(b"{}")?), (true, true, true));
        let off = parse(br#"{"tcp_enabled":false}"#)?;
        assert_eq!(transport_prefs(&off), (true, false, true));
        let both = parse(br#"{"tcp_enabled":false,"preferred_transports":["utp","tcp"]}"#)?;
        assert_eq!(transport_prefs(&both), (true, false, true));
        let tcp = parse(br#"{"tcp_enabled":false,"preferred_transports":["tcp","utp"]}"#)?;
        assert_eq!(transport_prefs(&tcp), (true, false, false));
        Ok(())
    }
}
