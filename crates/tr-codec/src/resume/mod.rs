pub mod codec;

pub use crate::Style;
pub use codec::{decode, decode_fields, encode};

/// Bitmask constants selecting which resume fields to load or save.
pub mod fields {
    pub const DOWNLOADED: u64 = 1;
    pub const UPLOADED: u64 = 1 << 1;
    pub const CORRUPT: u64 = 1 << 2;
    pub const PEERS: u64 = 1 << 3;
    pub const PROGRESS: u64 = 1 << 4;
    pub const DND: u64 = 1 << 5;
    pub const FILE_PRIORITIES: u64 = 1 << 6;
    pub const BANDWIDTH_PRIORITY: u64 = 1 << 7;
    pub const SPEEDLIMIT: u64 = 1 << 8;
    pub const RUN: u64 = 1 << 9;
    pub const DOWNLOAD_DIR: u64 = 1 << 10;
    pub const INCOMPLETE_DIR: u64 = 1 << 11;
    pub const MAX_PEERS: u64 = 1 << 12;
    pub const ADDED_DATE: u64 = 1 << 13;
    pub const DONE_DATE: u64 = 1 << 14;
    pub const ACTIVITY_DATE: u64 = 1 << 15;
    pub const RATIOLIMIT: u64 = 1 << 16;
    pub const IDLELIMIT: u64 = 1 << 17;
    pub const TIME_SEEDING: u64 = 1 << 18;
    pub const TIME_DOWNLOADING: u64 = 1 << 19;
    pub const FILENAMES: u64 = 1 << 20;
    pub const NAME: u64 = 1 << 21;
    pub const LABELS: u64 = 1 << 22;
    pub const GROUP: u64 = 1 << 23;
    pub const SEQUENTIAL_DOWNLOAD: u64 = 1 << 24;
    pub const SEQUENTIAL_DOWNLOAD_FROM_PIECE: u64 = 1 << 25;
    pub const QUEUE_STALLED: u64 = 1 << 26;
    pub const ALL: u64 = u64::MAX;
}

/// Torrent geometry needed when interpreting or encoding resume progress data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumeShape<'a> {
    pub file_sizes: &'a [u64],
    pub piece_count: u32,
    pub block_count: u32,
}

/// Per-direction speed limit settings stored in a resume file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SpeedLimitResume {
    pub speed_bps: Option<u64>,
    pub use_speed_limit: Option<bool>,
    pub use_global_speed_limit: Option<bool>,
}

/// Per-torrent ratio limit settings stored in a resume file.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RatioLimitResume {
    pub ratio_limit: Option<f64>,
    pub ratio_mode: Option<u8>,
}

/// Per-torrent idle limit settings stored in a resume file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IdleLimitResume {
    pub idle_limit: Option<u16>,
    pub idle_mode: Option<u8>,
}

/// Remembered IPv4 peer endpoint and PEX flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumePeer4 {
    pub addr: crate::SocketAddr4,
    pub flags: u8,
}

/// Remembered IPv6 peer endpoint and PEX flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResumePeer6 {
    pub addr: crate::SocketAddr6,
    pub flags: u8,
}

/// Decoded or pending torrent resume state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResumeData {
    pub downloaded: Option<u64>,
    pub uploaded: Option<u64>,
    pub corrupt: Option<u64>,
    pub paused: Option<bool>,
    pub pieces: Option<crate::bitfield::Bitfield>,
    pub blocks: Option<crate::bitfield::Bitfield>,
    pub mtimes: Vec<i64>,
    pub dnd: Vec<bool>,
    pub file_priorities: Vec<i8>,
    pub bandwidth_priority: Option<i8>,
    pub download_dir: Option<String>,
    pub incomplete_dir: Option<String>,
    pub name: Option<String>,
    pub group: Option<String>,
    pub labels: Vec<String>,
    pub added_date: Option<i64>,
    pub done_date: Option<i64>,
    pub activity_date: Option<i64>,
    pub seconds_downloading: Option<u64>,
    pub seconds_seeding: Option<u64>,
    pub max_peers: Option<u16>,
    pub sequential_download: Option<bool>,
    pub sequential_download_from_piece: Option<u32>,
    pub filenames: Vec<String>,
    pub speed_limit_up: Option<SpeedLimitResume>,
    pub speed_limit_down: Option<SpeedLimitResume>,
    pub ratio_limit: Option<RatioLimitResume>,
    pub idle_limit: Option<IdleLimitResume>,
    pub peers_v4: Vec<ResumePeer4>,
    pub peers_v6: Vec<ResumePeer6>,
    /// Set while a running torrent is queue-stalled. Not an upstream key.
    pub queue_stalled: Option<bool>,
    pub fields_loaded: u64,
}

/// Returns the modern hash-based resume filename (`<info_hash>.resume`).
pub fn resume_filename(info_hash: &crate::InfoHash) -> String {
    format!("{}.resume", info_hash.to_hex())
}

/// Returns the legacy resume filename (`<name>.<16-char-hash-prefix>.resume`).
pub fn legacy_resume_filename(name: &str, info_hash: &crate::InfoHash) -> String {
    let hex = info_hash.to_hex();
    format!("{name}.{}.resume", hex.get(..16).unwrap_or(&hex))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_masks_and_filenames() {
        assert_eq!(fields::DOWNLOADED, 1);
        assert_eq!(fields::SEQUENTIAL_DOWNLOAD_FROM_PIECE, 1 << 25);
        assert_eq!(fields::ALL, u64::MAX);

        let hash = crate::InfoHash::from_bytes([0xab; 20]);
        assert_eq!(
            resume_filename(&hash),
            "abababababababababababababababababababab.resume"
        );
        assert_eq!(
            legacy_resume_filename("ubuntu", &hash),
            "ubuntu.abababababababab.resume"
        );

        let shape = ResumeShape {
            file_sizes: &[1024, 2048],
            piece_count: 3,
            block_count: 6,
        };
        assert_eq!(shape.piece_count, 3);
        assert_eq!(ResumeData::default().downloaded, None);
    }
}
