use super::helpers::{as_bool, as_i64, as_ne_str, as_ne_trimmed, as_prio, as_u, put_opt};
use super::state::{Mode, PeerBucket, ProgressAcc, SpeedAcc, SubKey, TopKey, is_open};
use super::stream::ResumeVisitor;
use crate::bencode::BencEvent;
use crate::resume::fields as F;

impl ResumeVisitor<'_> {
    pub(super) fn on_root_key(&mut self, k: &[u8]) {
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
            b"queue_stalled" => (F::QUEUE_STALLED, TopKey::QueueStalled),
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

    pub(super) fn on_root_val(&mut self, ev: BencEvent<'_>) {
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
            TopKey::QueueStalled => {
                put_opt(&mut a.r.queue_stalled, ld, F::QUEUE_STALLED, as_bool(&ev))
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
}
