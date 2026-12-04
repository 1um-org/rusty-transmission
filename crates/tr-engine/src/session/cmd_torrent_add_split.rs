#![forbid(unsafe_code)]

use tr_codec::metainfo::{MagnetMetainfo, TorrentMetainfo, parse_torrent};

use crate::error::EngineError;

/// Parse metainfo; v2-only torrents (no v1 pieces) degrade to a magnet link.
pub(super) fn split_v1(
    magnet: Option<MagnetMetainfo>,
    bytes: &[u8],
) -> Result<(Option<TorrentMetainfo>, Option<MagnetMetainfo>), EngineError> {
    if magnet.is_some() {
        return Ok((None, magnet));
    }
    let meta = parse_torrent(bytes)?;
    if meta.has_v1_metadata() {
        return Ok((Some(meta), None));
    }
    let magnet = MagnetMetainfo {
        info_hash: meta.info_hash,
        info_hash_v2: meta.info_hash_v2,
        name: meta.name,
        announce_list: meta.announce_list,
        webseeds: meta.webseeds,
    };
    Ok((None, Some(magnet)))
}
