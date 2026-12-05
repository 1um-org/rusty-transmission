use core::ops::Range;

use super::helpers::{as_bool, as_f64, as_u, bytes_range, parse_peer_addr};
use super::state::{Mode, SubKey, TcItem, is_open};
use super::stream::ResumeVisitor;
use crate::bencode::BencEvent;
use crate::resume::ResumeShape;

impl ResumeVisitor<'_> {
    pub(super) fn on_sub_val(&mut self, ev: BencEvent<'_>, span: Range<usize>) {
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

pub(super) fn on_tc_elem(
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

pub(super) fn sub_key_for(mode: Mode, k: &[u8]) -> SubKey {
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
