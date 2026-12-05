//! Streaming Bencode visitor decoder for resume payloads.

use core::ops::Range;

use super::{
    ParsedPeer, as_bool, as_f64, as_i64, as_ne_str, as_ne_trimmed, as_prio, as_u, bytes_range,
    end_files_list, end_list, finish_progress, parse_peer_addr, put_opt,
};
use crate::CodecError;
use crate::bencode::{BencEvent, BencVisitor};
use crate::resume::{
    IdleLimitResume, RatioLimitResume, ResumeData, ResumePeer4, ResumePeer6, ResumeShape,
    SpeedLimitResume, fields as F,
};

#[derive(Clone, Copy, Default)]
enum TopKey {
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
enum SubKey {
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
enum Mode {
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
struct PeerBucket {
    v4: Vec<ResumePeer4>,
    v6: Vec<ResumePeer6>,
    saw: bool,
}
#[derive(Default)]
struct SpeedAcc {
    bps: Option<u64>,
    kbps: Option<u64>,
    use_lim: Option<bool>,
    use_glob: Option<bool>,
}
#[derive(Default)]
struct TcItem {
    idx: usize,
    base: i64,
    t: i64,
    any: bool,
    done: bool,
    ovf: bool,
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
    mtimes_done: bool,
    tc: TcItem,
}
#[derive(Default)]
struct Acc {
    saw_root_dict: bool,
    mode: Mode,
    skip_depth: usize,
    top_key: TopKey,
    sub_key: SubKey,
    r: ResumeData,
    p2: PeerBucket,
    p26: PeerBucket,
    peer_sa: Option<ParsedPeer>,
    peer_flags: u8,
    sp: SpeedAcc,
    ra: (Option<f64>, Option<u8>),
    id: (Option<u16>, Option<u8>),
    prog: ProgressAcc,
}

pub(super) struct ResumeVisitor<'a> {
    input: &'a [u8],
    shape: Option<ResumeShape<'a>>,
    fields_to_load: u64,
    a: Acc,
}

impl<'a> ResumeVisitor<'a> {
    pub(super) fn new(
        input: &'a [u8],
        shape: Option<ResumeShape<'a>>,
        fields_to_load: u64,
    ) -> Self {
        Self {
            input,
            shape,
            fields_to_load,
            a: Acc::default(),
        }
    }
    pub(super) fn finish(mut self) -> Result<ResumeData, CodecError> {
        if !self.a.saw_root_dict {
            return Err(CodecError::Invalid("resume root must be a dict".into()));
        }
        if self.a.r.speed_limit_up.is_some() || self.a.r.speed_limit_down.is_some() {
            self.a.r.fields_loaded |= F::SPEEDLIMIT;
        }
        if self.a.p2.saw || self.a.p26.saw {
            self.a.r.fields_loaded |= F::PEERS;
        }
        self.a.r.peers_v4 = self.a.p2.v4;
        self.a.r.peers_v4.extend(self.a.p26.v4);
        self.a.r.peers_v6 = self.a.p2.v6;
        self.a.r.peers_v6.extend(self.a.p26.v6);
        if self.a.prog.saw_dict {
            finish_progress(self.input, self.a.prog, self.shape, &mut self.a.r)?;
        }
        Ok(self.a.r)
    }
    fn on_root_key(&mut self, k: &[u8]) {
        let (flag, key) = match k {
            b"corrupt" => (F::CORRUPT, TopKey::Corrupt),
            b"downloaded" => (F::DOWNLOADED, TopKey::Downloaded),
            b"uploaded" => (F::UPLOADED, TopKey::Uploaded),
            b"done_date" | b"done-date" | b"doneDate" => (F::DONE_DATE, TopKey::DoneDate),
            b"added_date" | b"added-date" | b"addedDate" => (F::ADDED_DATE, TopKey::AddedDate),
            b"name" => (F::NAME, TopKey::Name),
            b"max_peers" | b"max-peers" => (F::MAX_PEERS, TopKey::MaxPeers),
            b"paused" => (F::RUN, TopKey::Paused),
            b"activity_date" | b"activity-date" | b"activityDate" => {
                (F::ACTIVITY_DATE, TopKey::ActivityDate)
            }
            b"group" => (F::GROUP, TopKey::Group),
            b"destination" => (F::DOWNLOAD_DIR, TopKey::Destination),
            b"incomplete_dir" | b"incomplete-dir" => (F::INCOMPLETE_DIR, TopKey::IncompleteDir),
            b"seeding_time_seconds" | b"seeding-time-seconds" => {
                (F::TIME_SEEDING, TopKey::TimeSeeding)
            }
            b"downloading_time_seconds" | b"downloading-time-seconds" => {
                (F::TIME_DOWNLOADING, TopKey::TimeDownloading)
            }
            b"sequential_download" => (F::SEQUENTIAL_DOWNLOAD, TopKey::SequentialDownload),
            b"bandwidth_priority" | b"bandwidth-priority" | b"bandwidthPriority" => {
                (F::BANDWIDTH_PRIORITY, TopKey::BandwidthPriority)
            }
            b"sequential_download_from_piece" => (
                F::SEQUENTIAL_DOWNLOAD_FROM_PIECE,
                TopKey::SequentialDownloadFromPiece,
            ),
            b"priority" => (F::FILE_PRIORITIES, TopKey::Priority),
            b"dnd" => (F::DND, TopKey::Dnd),
            b"labels" => (F::LABELS, TopKey::Labels),
            b"files" => (F::FILENAMES, TopKey::Files),
            b"peers2" => (F::PEERS, TopKey::Peers2),
            b"peers2_6" | b"peers2-6" => (F::PEERS, TopKey::Peers26),
            b"progress" => (F::PROGRESS, TopKey::Progress),
            b"speed_limit_up" | b"speed-limit-up" => (F::SPEEDLIMIT, TopKey::SpeedLimitUp),
            b"speed_limit_down" | b"speed-limit-down" => (F::SPEEDLIMIT, TopKey::SpeedLimitDown),
            b"ratio_limit" | b"ratio-limit" => (F::RATIOLIMIT, TopKey::RatioLimit),
            b"idle_limit" | b"idle-limit" => (F::IDLELIMIT, TopKey::IdleLimit),
            _ => (0, TopKey::Skip),
        };
        self.a.top_key = if (self.fields_to_load & flag) != 0 {
            key
        } else {
            TopKey::Skip
        };
    }
    fn on_root_val(&mut self, ev: BencEvent<'_>) {
        let a = &mut self.a;
        let key = core::mem::replace(&mut a.top_key, TopKey::Skip);
        let ld = &mut a.r.fields_loaded;
        match key {
            TopKey::Skip => {}
            TopKey::Corrupt => put_opt(&mut a.r.corrupt, ld, F::CORRUPT, as_u(&ev)),
            TopKey::Downloaded => put_opt(&mut a.r.downloaded, ld, F::DOWNLOADED, as_u(&ev)),
            TopKey::Uploaded => put_opt(&mut a.r.uploaded, ld, F::UPLOADED, as_u(&ev)),
            TopKey::DoneDate => put_opt(&mut a.r.done_date, ld, F::DONE_DATE, as_i64(&ev)),
            TopKey::AddedDate => put_opt(&mut a.r.added_date, ld, F::ADDED_DATE, as_i64(&ev)),
            TopKey::Name => put_opt(&mut a.r.name, ld, F::NAME, as_ne_trimmed(&ev)),
            TopKey::MaxPeers => put_opt(&mut a.r.max_peers, ld, F::MAX_PEERS, as_u(&ev)),
            TopKey::Paused => put_opt(&mut a.r.paused, ld, F::RUN, as_bool(&ev)),
            TopKey::ActivityDate => {
                put_opt(&mut a.r.activity_date, ld, F::ACTIVITY_DATE, as_i64(&ev))
            }
            TopKey::Group => put_opt(&mut a.r.group, ld, F::GROUP, as_ne_str(&ev)),
            TopKey::Destination => {
                put_opt(&mut a.r.download_dir, ld, F::DOWNLOAD_DIR, as_ne_str(&ev))
            }
            TopKey::IncompleteDir => put_opt(
                &mut a.r.incomplete_dir,
                ld,
                F::INCOMPLETE_DIR,
                as_ne_str(&ev),
            ),
            TopKey::TimeSeeding => {
                put_opt(&mut a.r.seconds_seeding, ld, F::TIME_SEEDING, as_u(&ev))
            }
            TopKey::TimeDownloading => put_opt(
                &mut a.r.seconds_downloading,
                ld,
                F::TIME_DOWNLOADING,
                as_u(&ev),
            ),
            TopKey::SequentialDownload => put_opt(
                &mut a.r.sequential_download,
                ld,
                F::SEQUENTIAL_DOWNLOAD,
                as_bool(&ev),
            ),
            TopKey::BandwidthPriority => put_opt(
                &mut a.r.bandwidth_priority,
                ld,
                F::BANDWIDTH_PRIORITY,
                as_prio(&ev),
            ),
            TopKey::SequentialDownloadFromPiece => put_opt(
                &mut a.r.sequential_download_from_piece,
                ld,
                F::SEQUENTIAL_DOWNLOAD_FROM_PIECE,
                as_u(&ev),
            ),
            TopKey::Priority => {
                a.r.file_priorities.clear();
                *ld &= !F::FILE_PRIORITIES;
                if matches!(ev, BencEvent::StartList) {
                    a.mode = Mode::ListPri;
                    return;
                }
            }
            TopKey::Dnd => {
                a.r.dnd.clear();
                *ld &= !F::DND;
                if matches!(ev, BencEvent::StartList) {
                    a.mode = Mode::ListDnd;
                    return;
                }
            }
            TopKey::Labels => {
                a.r.labels.clear();
                *ld &= !F::LABELS;
                if matches!(ev, BencEvent::StartList) {
                    *ld |= F::LABELS;
                    a.mode = Mode::ListLabels;
                    return;
                }
            }
            TopKey::Files => {
                a.r.filenames.clear();
                *ld &= !F::FILENAMES;
                if matches!(ev, BencEvent::StartList) {
                    a.mode = Mode::ListFiles;
                    return;
                }
            }
            TopKey::Peers2 | TopKey::Peers26 => {
                let is_v6_key = matches!(key, TopKey::Peers26);
                let b = if is_v6_key { &mut a.p26 } else { &mut a.p2 };
                *b = PeerBucket::default();
                if matches!(ev, BencEvent::StartList) {
                    b.saw = true;
                    a.mode = Mode::ListPeers { is_v6_key, idx: 0 };
                    return;
                }
            }
            TopKey::Progress => {
                a.prog = ProgressAcc::default();
                if matches!(ev, BencEvent::StartDict) {
                    a.prog.saw_dict = true;
                    a.mode = Mode::ProgressDict;
                    return;
                }
            }
            TopKey::SpeedLimitUp | TopKey::SpeedLimitDown => {
                let is_up = matches!(key, TopKey::SpeedLimitUp);
                if is_up {
                    a.r.speed_limit_up = None;
                } else {
                    a.r.speed_limit_down = None;
                }
                if matches!(ev, BencEvent::StartDict) {
                    a.sp = SpeedAcc::default();
                    a.sub_key = SubKey::Other;
                    a.mode = Mode::SpeedDict { is_up };
                    return;
                }
            }
            TopKey::RatioLimit => {
                a.r.ratio_limit = None;
                if matches!(ev, BencEvent::StartDict) {
                    (a.ra, a.sub_key) = ((None, None), SubKey::Other);
                    a.mode = Mode::RatioDict;
                    return;
                }
            }
            TopKey::IdleLimit => {
                a.r.idle_limit = None;
                if matches!(ev, BencEvent::StartDict) {
                    (a.id, a.sub_key) = ((None, None), SubKey::Other);
                    a.mode = Mode::IdleDict;
                    return;
                }
            }
        }
        if is_open(&ev) {
            a.skip_depth = 1;
        }
    }
    fn on_sub_val(&mut self, ev: BencEvent<'_>, span: Range<usize>) {
        let a = &mut self.a;
        match (
            a.mode,
            core::mem::replace(&mut a.sub_key, SubKey::Other),
            &ev,
        ) {
            (Mode::PeerDict { .. }, SubKey::SocketAddr, BencEvent::Bytes(sa)) => {
                a.peer_sa = parse_peer_addr(sa)
            }
            (Mode::PeerDict { .. }, SubKey::SocketAddr, _) => a.peer_sa = None,
            (Mode::PeerDict { .. }, SubKey::Flags, _) => a.peer_flags = as_u(&ev).unwrap_or(0),
            (Mode::SpeedDict { .. }, SubKey::Bps, _) => a.sp.bps = as_u(&ev),
            (Mode::SpeedDict { .. }, SubKey::Kbps, _) => {
                a.sp.kbps = as_u::<u64>(&ev).and_then(|v| v.checked_mul(1000))
            }
            (Mode::SpeedDict { .. }, SubKey::UseLim, _) => a.sp.use_lim = as_bool(&ev),
            (Mode::SpeedDict { .. }, SubKey::UseGlob, _) => a.sp.use_glob = as_bool(&ev),
            (Mode::RatioDict, SubKey::RatioLimit, _) => a.ra.0 = as_f64(&ev),
            (Mode::RatioDict, SubKey::RatioMode, _) => a.ra.1 = as_u::<u8>(&ev).filter(|&m| m <= 2),
            (Mode::IdleDict, SubKey::IdleLimit, _) => a.id.0 = as_u(&ev),
            (Mode::IdleDict, SubKey::IdleMode, _) => a.id.1 = as_u::<u8>(&ev).filter(|&m| m <= 2),
            (Mode::ProgressDict, SubKey::Mtimes, BencEvent::StartList) => {
                a.prog.mtimes.clear();
                a.prog.mtimes_done = false;
                a.mode = Mode::MtimesList;
                return;
            }
            (Mode::ProgressDict, SubKey::Mtimes, _) => a.prog.mtimes.clear(),
            (Mode::ProgressDict, SubKey::TimeChecked, BencEvent::StartList) => {
                a.prog.time_checked.clear();
                a.prog.tc_overflow = false;
                a.mode = Mode::TimeCheckedList;
                return;
            }
            (Mode::ProgressDict, SubKey::TimeChecked, _) => {
                a.prog.time_checked.clear();
                a.prog.tc_overflow = false;
            }
            (Mode::ProgressDict, SubKey::Pieces, _) => a.prog.pieces = Some(bytes_range(&ev, span)),
            (Mode::ProgressDict, SubKey::Blocks, _) => a.prog.blocks = Some(bytes_range(&ev, span)),
            (Mode::ProgressDict, SubKey::Bitfield, _) => {
                a.prog.bitfield = Some(bytes_range(&ev, span))
            }
            _ => {}
        }
        if is_open(&ev) {
            a.skip_depth = 1;
        }
    }
}

impl BencVisitor for ResumeVisitor<'_> {
    fn on_event(&mut self, ev: BencEvent<'_>, span: Range<usize>) -> Result<(), CodecError> {
        if self.a.skip_depth > 0 {
            if is_open(&ev) {
                self.a.skip_depth += 1;
            } else if matches!(ev, BencEvent::EndList | BencEvent::EndDict) {
                self.a.skip_depth -= 1;
            }
            return Ok(());
        }
        match (self.a.mode, ev) {
            (Mode::BeforeRoot, BencEvent::StartDict) => {
                self.a.saw_root_dict = true;
                self.a.mode = Mode::Root;
            }
            (Mode::Root, BencEvent::DictKey(k)) => self.on_root_key(k),
            (Mode::Root, BencEvent::EndDict) => self.a.mode = Mode::BeforeRoot,
            (Mode::Root, ev) => self.on_root_val(ev),
            (Mode::ListPri, BencEvent::EndList) => {
                end_list(
                    &mut self.a.r.file_priorities,
                    self.shape,
                    0,
                    &mut self.a.r.fields_loaded,
                    F::FILE_PRIORITIES,
                );
                self.a.mode = Mode::Root;
            }
            (Mode::ListPri, ev) => {
                self.a.r.file_priorities.push(as_prio(&ev).unwrap_or(0));
                if is_open(&ev) {
                    self.a.skip_depth = 1;
                }
            }
            (Mode::ListDnd, BencEvent::EndList) => {
                end_list(
                    &mut self.a.r.dnd,
                    self.shape,
                    false,
                    &mut self.a.r.fields_loaded,
                    F::DND,
                );
                self.a.mode = Mode::Root;
            }
            (Mode::ListDnd, ev) => {
                self.a.r.dnd.push(as_bool(&ev).unwrap_or(false));
                if is_open(&ev) {
                    self.a.skip_depth = 1;
                }
            }
            (Mode::ListLabels, BencEvent::EndList) => self.a.mode = Mode::Root,
            (Mode::ListLabels, ev) => {
                if let Some(s) = as_ne_str(&ev) {
                    self.a.r.labels.push(s);
                } else if is_open(&ev) {
                    self.a.skip_depth = 1;
                }
            }
            (Mode::ListFiles, BencEvent::EndList) => {
                end_files_list(
                    &mut self.a.r.filenames,
                    self.shape,
                    &mut self.a.r.fields_loaded,
                );
                self.a.mode = Mode::Root;
            }
            (Mode::ListFiles, ev) => {
                self.a.r.filenames.push(as_ne_str(&ev).unwrap_or_default());
                if is_open(&ev) {
                    self.a.skip_depth = 1;
                }
            }
            (Mode::ListPeers { .. }, BencEvent::EndList) => self.a.mode = Mode::Root,
            (Mode::ListPeers { is_v6_key, idx }, ev) if idx < 200 => {
                let next = idx + 1;
                match ev {
                    BencEvent::StartDict => {
                        (self.a.peer_sa, self.a.peer_flags, self.a.sub_key) =
                            (None, 0, SubKey::Other);
                        self.a.mode = Mode::PeerDict {
                            is_v6_key,
                            idx: next,
                        };
                    }
                    ev => {
                        self.a.mode = Mode::ListPeers {
                            is_v6_key,
                            idx: next,
                        };
                        if is_open(&ev) {
                            self.a.skip_depth = 1;
                        }
                    }
                }
            }
            (Mode::PeerDict { is_v6_key, idx }, BencEvent::EndDict) => {
                let b = if is_v6_key {
                    &mut self.a.p26
                } else {
                    &mut self.a.p2
                };
                match self.a.peer_sa.take() {
                    Some(ParsedPeer::V4(addr)) => b.v4.push(ResumePeer4 {
                        addr,
                        flags: self.a.peer_flags,
                    }),
                    Some(ParsedPeer::V6(addr)) => b.v6.push(ResumePeer6 {
                        addr,
                        flags: self.a.peer_flags,
                    }),
                    None => {}
                }
                self.a.mode = Mode::ListPeers { is_v6_key, idx };
            }
            (Mode::SpeedDict { is_up }, BencEvent::EndDict) => {
                let v = SpeedLimitResume {
                    speed_bps: self.a.sp.bps.or(self.a.sp.kbps),
                    use_speed_limit: self.a.sp.use_lim,
                    use_global_speed_limit: self.a.sp.use_glob,
                };
                if is_up {
                    self.a.r.speed_limit_up = Some(v);
                } else {
                    self.a.r.speed_limit_down = Some(v);
                }
                self.a.mode = Mode::Root;
            }
            (Mode::RatioDict, BencEvent::EndDict) => {
                self.a.r.ratio_limit = Some(RatioLimitResume {
                    ratio_limit: self.a.ra.0,
                    ratio_mode: self.a.ra.1,
                });
                self.a.mode = Mode::Root;
            }
            (Mode::IdleDict, BencEvent::EndDict) => {
                self.a.r.idle_limit = Some(IdleLimitResume {
                    idle_limit: self.a.id.0,
                    idle_mode: self.a.id.1,
                });
                self.a.mode = Mode::Root;
            }
            (Mode::ProgressDict, BencEvent::EndDict) => self.a.mode = Mode::Root,
            (
                m @ (Mode::PeerDict { .. }
                | Mode::SpeedDict { .. }
                | Mode::RatioDict
                | Mode::IdleDict
                | Mode::ProgressDict),
                BencEvent::DictKey(k),
            ) => self.a.sub_key = sub_key_for(m, k),
            (
                Mode::PeerDict { .. }
                | Mode::SpeedDict { .. }
                | Mode::RatioDict
                | Mode::IdleDict
                | Mode::ProgressDict,
                ev,
            ) => self.on_sub_val(ev, span),
            (Mode::MtimesList, BencEvent::EndList) => self.a.mode = Mode::ProgressDict,
            (Mode::MtimesList, BencEvent::Int(n)) if !self.a.prog.mtimes_done => {
                self.a.prog.mtimes.push(n)
            }
            (Mode::MtimesList, ev) => {
                self.a.prog.mtimes_done = true;
                if is_open(&ev) {
                    self.a.skip_depth = 1;
                }
            }
            (Mode::TimeCheckedList, BencEvent::EndList) => self.a.mode = Mode::ProgressDict,
            (Mode::TimeCheckedList, ev)
                if self.a.prog.time_checked.len()
                    < self.shape.map_or(usize::MAX, |s| s.file_sizes.len()) =>
            {
                match ev {
                    BencEvent::StartList => {
                        self.a.prog.tc = TcItem {
                            t: i64::MAX,
                            ..TcItem::default()
                        };
                        self.a.mode = Mode::TcItemList;
                    }
                    BencEvent::StartDict => {
                        self.a.prog.time_checked.push(0);
                        self.a.skip_depth = 1;
                    }
                    BencEvent::Int(n) => self.a.prog.time_checked.push(n),
                    _ => self.a.prog.time_checked.push(0),
                }
            }
            (Mode::TcItemList, BencEvent::EndList) => {
                let tc = &self.a.prog.tc;
                if tc.ovf {
                    self.a.prog.tc_overflow = true;
                } else {
                    self.a.prog.time_checked.push(if tc.any { tc.t } else { 0 });
                }
                self.a.mode = Mode::TimeCheckedList;
            }
            (Mode::TcItemList, ev) => {
                on_tc_elem(&mut self.a.prog.tc, &mut self.a.skip_depth, self.shape, ev)
            }
            (_, ev) => {
                if is_open(&ev) {
                    self.a.skip_depth = 1;
                }
            }
        }
        Ok(())
    }
}

fn on_tc_elem(
    tc: &mut TcItem,
    skip_depth: &mut usize,
    sh: Option<ResumeShape<'_>>,
    ev: BencEvent<'_>,
) {
    let pc_cap = sh.map_or(usize::MAX, |s| s.piece_count as usize);
    let val = if is_open(&ev) {
        *skip_depth = 1;
        0
    } else if let BencEvent::Int(n) = ev {
        n
    } else {
        0
    };
    if tc.idx == 0 {
        tc.base = val;
        tc.idx = 1;
        return;
    }
    let off_idx = tc.idx - 1;
    tc.idx += 1;
    if tc.done || tc.ovf || off_idx >= pc_cap {
        return;
    }
    tc.any = true;
    if val == 0 {
        tc.t = 0;
        tc.done = true;
    } else if let Some(sum) = tc.base.checked_add(val) {
        tc.t = tc.t.min(sum);
        if tc.t <= 0 {
            tc.done = true;
        }
    } else {
        tc.ovf = true;
    }
}
fn sub_key_for(mode: Mode, k: &[u8]) -> SubKey {
    match (mode, k) {
        (Mode::PeerDict { .. }, b"socket_address") => SubKey::SocketAddr,
        (Mode::PeerDict { .. }, b"flags") => SubKey::Flags,
        (Mode::SpeedDict { .. }, b"speed_Bps" | b"speed-Bps") => SubKey::Bps,
        (Mode::SpeedDict { .. }, b"speed") => SubKey::Kbps,
        (Mode::SpeedDict { .. }, b"use_speed_limit" | b"use-speed-limit") => SubKey::UseLim,
        (Mode::SpeedDict { .. }, b"use_global_speed_limit" | b"use-global-speed-limit") => {
            SubKey::UseGlob
        }
        (Mode::RatioDict, b"ratio_limit" | b"ratio-limit") => SubKey::RatioLimit,
        (Mode::RatioDict, b"ratio_mode" | b"ratio-mode") => SubKey::RatioMode,
        (Mode::IdleDict, b"idle_limit" | b"idle-limit") => SubKey::IdleLimit,
        (Mode::IdleDict, b"idle_mode" | b"idle-mode") => SubKey::IdleMode,
        (Mode::ProgressDict, b"mtimes") => SubKey::Mtimes,
        (Mode::ProgressDict, b"time_checked" | b"time-checked") => SubKey::TimeChecked,
        (Mode::ProgressDict, b"pieces") => SubKey::Pieces,
        (Mode::ProgressDict, b"blocks") => SubKey::Blocks,
        (Mode::ProgressDict, b"bitfield") => SubKey::Bitfield,
        _ => SubKey::Other,
    }
}
fn is_open(ev: &BencEvent<'_>) -> bool {
    matches!(ev, BencEvent::StartList | BencEvent::StartDict)
}
