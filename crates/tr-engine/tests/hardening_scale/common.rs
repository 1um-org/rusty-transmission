use tr_codec::InfoHash;
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
use tr_engine::torrent::state::TorrentEntry;
use tr_engine::torrent::{Torrent, TorrentId};

pub type TestResult = Result<(), Box<dyn std::error::Error>>;

pub const TIB: u64 = 1 << 40;
pub const BLOCK: u64 = 16_384;
pub const PIECE: u32 = 1 << 24;
/// 10 TiB minus 100 bytes: forces a short final block and a short final piece.
pub const TEN_TIB: u64 = 10 * TIB - 100;
pub const FILE0: u64 = 4 * TIB;
pub const FILE1: u64 = 5 * TIB;

pub fn hash(n: u32) -> InfoHash {
    let mut bytes = [0u8; 20];
    let (head, _) = bytes.split_at_mut(4);
    head.copy_from_slice(&n.to_be_bytes());
    InfoHash::from_bytes(bytes)
}

pub fn ten_tib_meta(n: u32) -> TorrentMetainfo {
    let file = |name: &str, length: u64| TorrentFile {
        path: name.to_owned(),
        length,
        begin_piece: 0,
        end_piece: 0,
    };
    TorrentMetainfo {
        info_hash: Some(hash(n)),
        name: "ten-tib".to_owned(),
        piece_size: PIECE,
        total_size: TEN_TIB,
        files: vec![
            file("a", FILE0),
            file("b", FILE1),
            file("c", TEN_TIB - FILE0 - FILE1),
        ],
        ..TorrentMetainfo::default()
    }
}

pub fn ten_tib_torrent() -> Result<Torrent, Box<dyn std::error::Error>> {
    Ok(Torrent::from_metainfo(TorrentId(1), ten_tib_meta(1))?)
}

pub fn ten_tib_entry() -> Result<TorrentEntry, Box<dyn std::error::Error>> {
    Ok(TorrentEntry::new(
        ten_tib_torrent()?,
        "/dl".to_owned(),
        None,
        1,
    ))
}
