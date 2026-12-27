//! Streaming Bencode visitor decoder for resume payloads.

use core::ops::Range;

use super::helpers::{
    ParsedPeer, as_bool, as_ne_str, as_prio, end_files_list, end_list, finish_progress,
};
use super::state::{Acc, Mode, SubKey, TcItem, is_open};
use super::sub::{on_tc_elem, sub_key_for};
use crate::CodecError;
use crate::bencode::{BencEvent, BencVisitor};
use crate::resume::{
    IdleLimitResume, RatioLimitResume, ResumeData, ResumePeer4, ResumePeer6, ResumeShape,
    SpeedLimitResume, fields as F,
};

pub(super) struct ResumeVisitor<'a> {
    input: &'a [u8],
    pub(super) shape: Option<ResumeShape<'a>>,
    pub(super) fields_to_load: u64,
    pub(super) a: Acc,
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
}

impl BencVisitor for ResumeVisitor<'_> {
    #[expect(
        clippy::too_many_lines,
        reason = "one event handler validates the resume stream state machine"
    )]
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
