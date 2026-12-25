use core::ops::Range;

use super::helpers::ParsedPeer;
use crate::bencode::BencEvent;
use crate::resume::{ResumeData, ResumePeer4, ResumePeer6};

#[derive(Clone, Copy, Default)]
pub(super) enum TopKey {
    #[default]
    Skip,
    Corrupt,
    Downloaded,
    Uploaded,
    DoneDate,
    AddedDate,
    Name,
    MaxPeers,
    Paused,
    ActivityDate,
    QueueStalled,
    Group,
    Destination,
    IncompleteDir,
    TimeSeeding,
    TimeDownloading,
    SequentialDownload,
    BandwidthPriority,
    SequentialDownloadFromPiece,
    Priority,
    Dnd,
    Labels,
    Files,
    Peers2,
    Peers26,
    Progress,
    SpeedLimitUp,
    SpeedLimitDown,
    RatioLimit,
    IdleLimit,
}
#[derive(Clone, Copy, Default)]
pub(super) enum SubKey {
    #[default]
    Other,
    SocketAddr,
    Flags,
    Bps,
    Kbps,
    UseLim,
    UseGlob,
    RatioLimit,
    RatioMode,
    IdleLimit,
    IdleMode,
    Mtimes,
    TimeChecked,
    Pieces,
    Blocks,
    Bitfield,
}
#[derive(Clone, Copy, Default)]
pub(super) enum Mode {
    #[default]
    BeforeRoot,
    Root,
    ListPri,
    ListDnd,
    ListLabels,
    ListFiles,
    ListPeers {
        is_v6_key: bool,
        idx: usize,
    },
    PeerDict {
        is_v6_key: bool,
        idx: usize,
    },
    SpeedDict {
        is_up: bool,
    },
    RatioDict,
    IdleDict,
    ProgressDict,
    MtimesList,
    TimeCheckedList,
    TcItemList,
}
#[derive(Default)]
pub(super) struct PeerBucket {
    pub(super) v4: Vec<ResumePeer4>,
    pub(super) v6: Vec<ResumePeer6>,
    pub(super) saw: bool,
}
#[derive(Default)]
pub(super) struct SpeedAcc {
    pub(super) bps: Option<u64>,
    pub(super) kbps: Option<u64>,
    pub(super) use_lim: Option<bool>,
    pub(super) use_glob: Option<bool>,
}
#[derive(Default)]
pub(super) struct TcItem {
    pub(super) idx: usize,
    pub(super) base: i64,
    pub(super) t: i64,
    pub(super) any: bool,
    pub(super) done: bool,
    pub(super) ovf: bool,
}
#[derive(Default)]
pub(super) struct ProgressAcc {
    pub(super) saw_dict: bool,
    pub(super) mtimes: Vec<i64>,
    pub(super) time_checked: Vec<i64>,
    pub(super) tc_overflow: bool,
    pub(super) pieces: Option<Option<Range<usize>>>,
    pub(super) blocks: Option<Option<Range<usize>>>,
    pub(super) bitfield: Option<Option<Range<usize>>>,
    pub(super) mtimes_done: bool,
    pub(super) tc: TcItem,
}
#[derive(Default)]
pub(super) struct Acc {
    pub(super) saw_root_dict: bool,
    pub(super) mode: Mode,
    pub(super) skip_depth: usize,
    pub(super) top_key: TopKey,
    pub(super) sub_key: SubKey,
    pub(super) r: ResumeData,
    pub(super) p2: PeerBucket,
    pub(super) p26: PeerBucket,
    pub(super) peer_sa: Option<ParsedPeer>,
    pub(super) peer_flags: u8,
    pub(super) sp: SpeedAcc,
    pub(super) ra: (Option<f64>, Option<u8>),
    pub(super) id: (Option<u16>, Option<u8>),
    pub(super) prog: ProgressAcc,
}

pub(super) fn is_open(ev: &BencEvent<'_>) -> bool {
    matches!(ev, BencEvent::StartList | BencEvent::StartDict)
}
