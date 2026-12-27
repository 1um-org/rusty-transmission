#![forbid(unsafe_code)]

//! Upload queue admission, rejection, and completion handling.

use bytes::Bytes;

use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::actor::{SessionActor, accepts_wire};
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_peer::{PeerControl, UPLOAD_QUEUE_CAP};
use crate::stats::telemetry::DisconnectReason;
use crate::torrent::TorrentId;

const UPLOAD_GLOBAL_CAP: usize = 16384;

impl SessionActor {
    pub(in crate::session) fn reject_upload_request(
        &mut self,
        peer: PeerConnectionId,
        req: BlockRequest,
    ) {
        let (options, now) = (self.wire_options(), self.now_utp());
        let state = &mut self.inbox.state;
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        self.network
            .book
            .reject_upload(&mut control, peer, req, options, now);
        self.prune_utp_orphans();
    }

    pub(in crate::session) fn read_upload(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        request: BlockRequest,
    ) {
        if self.work.upload_queue.len() >= UPLOAD_GLOBAL_CAP
            || self.work.peer_upload_queued(peer)
                >= self
                    .network
                    .book
                    .get(peer)
                    .map_or(UPLOAD_QUEUE_CAP, |p| p.reqq)
        {
            self.reject_upload_request(peer, request);
            return;
        }
        self.work.push_upload_back((peer, torrent, request));
        self.pump_uploads();
    }

    #[cfg(test)]
    pub(in crate::session) fn finish_upload(
        &mut self,
        peer: PeerConnectionId,
        req: BlockRequest,
        res: Result<Bytes, EngineError>,
    ) {
        let _ = self.finish_upload_counted(peer, req, res, true);
    }

    /// Settles one upload read; returns `true` only when it hit an I/O fault.
    #[inline(never)]
    pub(in crate::session) fn finish_upload_counted(
        &mut self,
        peer: PeerConnectionId,
        req: BlockRequest,
        res: Result<Bytes, EngineError>,
        count_fault: bool,
    ) -> bool {
        self.work
            .sub_upload_inflight(peer, 13 + req.length as usize);
        let Some(&id) = self.network.peers_by_id.get(&peer) else {
            return false;
        };
        let torrents = &self.inbox.state.torrents.torrents;
        if !torrents.get(&id).is_some_and(accepts_wire) {
            self.disconnect_with(peer, DisconnectReason::StopOrShutdown);
            return false;
        }
        let bytes = match res {
            Ok(bytes) => bytes,
            Err(EngineError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
                // Layout moved or is relocating: release slot, notify BEP 6 peer, refresh layout.
                self.reject_upload_request(peer, req);
                self.invalidate_layout(id);
                self.pump_uploads();
                return false;
            }
            Err(error) => {
                let now = self.inbox.seams.clock.now_unix();
                if count_fault {
                    self.count_fault(IoFault::Read);
                }
                if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
                    record_io_fault(entry, IoFault::Read, &error.to_string(), now);
                }
                self.work.close_torrent_files(id);
                self.touch_view();
                self.disconnect_with(peer, DisconnectReason::IoError);
                return true;
            }
        };
        let (o, now, state) = (self.wire_options(), self.now_utp(), &mut self.inbox.state);
        let mut c = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let book = &mut self.network.book;
        let queued = book.queue_upload(&mut c, peer, req, bytes, o, now);
        let held = book.get(peer).is_some_and(|a| a.uploads.contains(&req));
        let gone = book.get(peer).is_none();
        if queued.is_ok() {
            let mono = self.now_utp();
            if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id) {
                e.flags.touch_activity_mono(mono);
            }
        }
        if queued.is_err() || gone {
            self.disconnect_with(peer, DisconnectReason::ProtocolError);
        } else if held && self.work.upload_queue.len() < UPLOAD_GLOBAL_CAP {
            self.work.push_upload_front((peer, id, req));
        } else if held {
            self.reject_upload_request(peer, req);
        }
        self.prune_utp_orphans();
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::peer::wire::{WireEvent, WireOptions};
    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::{
        attach_fext_seed_peer, make_actor,
    };
    use crate::session::on_peer::WireInput;
    use std::io;
    use tokio::io::AsyncReadExt as _;
    use tokio::net::TcpStream;
    use tr_codec::wire::bt_msg::{BtMsg, decode_frame};

    type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

    async fn read_msg(stream: &mut TcpStream) -> Res<Vec<u8>> {
        let mut len_buf = [0u8; 4];
        stream.read_exact(&mut len_buf).await?;
        let mut frame = vec![0u8; 4 + u32::from_be_bytes(len_buf) as usize];
        if let Some(dst) = frame.get_mut(..4) {
            dst.copy_from_slice(&len_buf);
        }
        if let Some(dst) = frame.get_mut(4..) {
            stream.read_exact(dst).await?;
        }
        Ok(frame)
    }

    async fn expect_reject(srv: &mut TcpStream, piece: u32) -> Res {
        let f = read_msg(srv).await?;
        let got = decode_frame(&f, Some(4))?;
        assert!(matches!(
            got,
            Some((BtMsg::FextReject { index, offset: 0, length: 16_384 }, _)) if index == piece
        ));
        Ok(())
    }

    fn req_at(piece: u32) -> BlockRequest {
        BlockRequest {
            piece,
            offset: 0,
            length: 16_384,
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn not_found_global_cap_per_peer_cap_and_choke_emit_fext_reject() -> Res {
        let clock = ManualClock::new(100_000);
        let (mut actor, tmp) = make_actor(&clock, "up-done")?;
        let dl_dir = tmp.0.join("downloads").to_string_lossy().into_owned();
        let (tid, pid, mut srv) = attach_fext_seed_peer(&mut actor, dl_dir).await?;
        let opts = WireOptions::default();
        {
            let st = &mut actor.inbox.state;
            let mut ctrl = PeerControl {
                manager: &mut actor.network.manager,
                bandwidth: &mut st.bandwidth,
                pool: &mut st.blocks,
            };
            actor.network.book.set_choke(&mut ctrl, pid, false, opts, 1);
            let entry = st.torrents.torrents.get_mut(&tid).ok_or("missing")?;
            for piece in 0..4u32 {
                let input = WireInput {
                    entry: &mut *entry,
                    storage: None,
                    blocklist: &st.blocklist,
                    torrent_dir: &st.dirs.torrents,
                    now_unix: 100,
                };
                actor.network.book.apply_wire(
                    &mut ctrl,
                    pid,
                    WireEvent::Request(req_at(piece)),
                    input,
                    opts,
                    2,
                )?;
            }
        }
        let f = read_msg(&mut srv).await?;
        assert!(matches!(
            decode_frame(&f, Some(4))?,
            Some((BtMsg::Unchoke, _))
        ));

        // 1. C15-07 NotFound removes req from uploads and sends FextReject without disconnecting.
        let nf = Err(EngineError::Io(io::Error::new(
            io::ErrorKind::NotFound,
            "moved",
        )));
        actor.finish_upload(pid, req_at(0), nf);
        assert!(
            actor
                .network
                .book
                .get(pid)
                .is_some_and(|p| !p.uploads.contains(&req_at(0)))
        );
        expect_reject(&mut srv, 0).await?;

        // 2. Global upload cap sends FextReject without disconnecting healthy peer.
        let other = PeerConnectionId(999);
        for i in 0..UPLOAD_GLOBAL_CAP {
            actor
                .work
                .push_upload_back((other, tid, req_at((i % 4) as u32)));
        }
        assert_eq!(actor.work.peer_upload_queued(other), UPLOAD_GLOBAL_CAP);
        actor.read_upload(pid, tid, req_at(1));
        assert!(
            actor
                .network
                .book
                .get(pid)
                .is_some_and(|p| !p.uploads.contains(&req_at(1)))
        );
        expect_reject(&mut srv, 1).await?;

        // 3. Per-peer upload queue cap sends FextReject without disconnecting peer.
        actor.work.clear_peer_upload_queue(other);
        assert_eq!(actor.work.peer_upload_queued(other), 0);
        for _ in 0..UPLOAD_QUEUE_CAP {
            actor.work.push_upload_back((pid, tid, req_at(3)));
        }
        assert_eq!(actor.work.peer_upload_queued(pid), UPLOAD_QUEUE_CAP);
        actor.read_upload(pid, tid, req_at(2));
        assert!(
            actor
                .network
                .book
                .get(pid)
                .is_some_and(|p| !p.uploads.contains(&req_at(2)))
        );
        expect_reject(&mut srv, 2).await?;

        // 4. set_choke(true) emits Choke followed by FextReject for remaining queued req_at(3).
        {
            let st = &mut actor.inbox.state;
            let mut ctrl = PeerControl {
                manager: &mut actor.network.manager,
                bandwidth: &mut st.bandwidth,
                pool: &mut st.blocks,
            };
            actor.network.book.set_choke(&mut ctrl, pid, true, opts, 5);
        }
        assert!(
            actor
                .network
                .book
                .get(pid)
                .is_some_and(|p| p.uploads.is_empty())
        );
        let f = read_msg(&mut srv).await?;
        assert!(matches!(
            decode_frame(&f, Some(4))?,
            Some((BtMsg::Choke, _))
        ));
        expect_reject(&mut srv, 3).await?;
        actor.disconnect(pid);
        assert_eq!(actor.work.peer_upload_queued(pid), 0);
        assert!(actor.work.upload_queued.is_empty());
        actor.work.tasks.shutdown().await;
        actor.network.sockets.shutdown().await;
        actor.network.tasks.shutdown().await;
        Ok(())
    }
}
