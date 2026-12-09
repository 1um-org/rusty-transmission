#![forbid(unsafe_code)]

use tr_codec::wire::bt_msg::BtMsg;

use crate::error::EngineError;
use crate::peer::pex::PexPeerInfo;
use crate::peer::wire::WireOptions;
use crate::peer::wire::ltep_state::LtepFrame;
use crate::peer::wire::outbound::{FlushStatus, IntoPieceInput, QueueStatus};
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::stats::telemetry::DisconnectReason;
use crate::torrent::TorrentId;

use super::{PeerBook, PeerControl};

impl PeerBook {
    pub fn queue(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        msg: BtMsg<'_>,
        options: WireOptions,
        now: u64,
    ) -> Result<bool, EngineError> {
        let Some(peer) = self.peers.get_mut(&id) else {
            return Ok(false);
        };
        let piece_len = match &msg {
            BtMsg::Piece { block, .. } => Some(13 + block.len()),
            _ => None,
        };
        let status = peer
            .outbound
            .enqueue(&peer.wire, &mut self.credit, options, msg)?;
        if status == QueueStatus::Backpressure
            && piece_len.is_some_and(|len| self.credit.available() < len)
        {
            control.manager.telemetry_mut().note_upload_credit_capped();
        }
        Ok(status == QueueStatus::Queued && self.flush(control, id, options, now))
    }

    pub fn queue_extension(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        frame: &LtepFrame,
        options: WireOptions,
        now: u64,
    ) -> Result<bool, EngineError> {
        let Some(peer) = self.peers.get_mut(&id) else {
            return Ok(false);
        };
        let status =
            peer.outbound
                .enqueue_extension(&peer.wire, &mut self.credit, options, frame)?;
        Ok(status == QueueStatus::Queued && self.flush(control, id, options, now))
    }

    pub fn queue_metadata(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        msg: tr_codec::wire::ltep::UtMetadata<'_>,
        options: WireOptions,
        now: u64,
    ) -> Result<bool, EngineError> {
        let Some(peer) = self.peers.get(&id) else {
            return Ok(false);
        };
        let Some(frame) = peer.wire.encode_metadata(msg)? else {
            return Ok(true);
        };
        self.queue_extension(control, id, &frame, options, now)
    }

    pub fn queue_upload<'a>(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        request: BlockRequest,
        bytes: impl IntoPieceInput<'a>,
        options: WireOptions,
        now: u64,
    ) -> Result<bool, EngineError> {
        let Some(peer) = self.peers.get_mut(&id) else {
            return Ok(false);
        };
        let input = bytes.into_piece_input();
        let n = request.length as usize;
        let status = if !peer.uploads.contains(&request) {
            return Ok(false);
        } else if input.as_bytes().len() == 13 + n {
            peer.outbound
                .enqueue_piece_frame(&mut self.credit, input.into_bytes())?
        } else if input.as_bytes().len() == n {
            let block = input.as_bytes();
            peer.outbound
                .enqueue_piece(&mut self.credit, request.piece, request.offset, block)?
        } else {
            return Ok(false);
        };
        if status != QueueStatus::Queued {
            if status == QueueStatus::Backpressure && self.credit.available() < 13 + n {
                control.manager.telemetry_mut().note_upload_credit_capped();
            }
            return Ok(false);
        }
        peer.uploads.remove(&request);
        let flushed = self.flush(control, id, options, now);
        if self.peers.contains_key(&id) {
            control.manager.telemetry_mut().note_upload_block_served();
        }
        Ok(flushed)
    }

    pub(super) fn flush(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        options: WireOptions,
        now: u64,
    ) -> bool {
        let Some(peer) = self.peers.get_mut(&id) else {
            return false;
        };
        loop {
            match peer.outbound.flush_one(
                &mut peer.wire,
                &mut self.credit,
                options,
                &peer.mailbox,
                now,
            ) {
                FlushStatus::Sent => {}
                FlushStatus::Empty => return true,
                FlushStatus::Backpressure if !peer.outbound.stalled(now) => return false,
                FlushStatus::Backpressure => {
                    self.disconnect_with(control, id, DisconnectReason::IdleTimeout);
                    return false;
                }
                FlushStatus::Closed => {
                    self.disconnect_with(control, id, DisconnectReason::RemoteEof);
                    return false;
                }
            }
        }
    }

    pub fn broadcast_have(
        &mut self,
        control: &mut PeerControl<'_>,
        torrent: TorrentId,
        piece: u32,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        let peers = self.by_torrent.get(&torrent).map_or(&[][..], Vec::as_slice);
        let map = &self.peers;
        let ids: Vec<_> = peers
            .iter()
            .copied()
            .filter(|id| {
                map.get(id)
                    .is_some_and(|p| !p.inbound.availability().test(piece as usize))
            })
            .collect();
        for id in ids {
            self.queue(control, id, BtMsg::Have(piece), options, now)?;
        }
        Ok(())
    }

    pub fn send_pex(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        peers: &[PexPeerInfo],
        options: WireOptions,
        now_ms: i64,
    ) -> Result<bool, EngineError> {
        let Some(peer) = self.peers.get_mut(&id) else {
            return Ok(false);
        };
        if !peer.pex.is_due(now_ms)
            || !peer.wire.allows_pex()
            || peer.wire.remote_extensions.ut_pex.is_none()
        {
            return Ok(false);
        }
        let pol = control.manager.family_policy;
        let diff = peer
            .pex
            .build_diff(peers, pol, false, options.pex_enabled, now_ms);
        let frame = diff.and_then(|diff| peer.wire.encode_pex(&diff, options));
        match frame {
            Some(frame) => self.queue_extension(control, id, &frame, options, now_ms.max(0) as u64),
            None => Ok(false),
        }
    }

    pub fn request_downloads(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        requests: &[BlockRequest],
        options: WireOptions,
        now: u64,
    ) -> Result<bool, EngineError> {
        let Some(peer) = self.peers.get_mut(&id) else {
            return Ok(false);
        };
        let mut tracked = Vec::with_capacity(requests.len());
        for &req in requests {
            if peer.pieces.track(&peer.wire, req, now)? {
                tracked.push(req);
            }
        }
        if tracked.is_empty() {
            return Ok(false);
        }
        let queued = peer.outbound.enqueue_requests(&mut self.credit, &tracked);
        if matches!(queued, Ok(QueueStatus::Queued)) {
            let count = tracked.len() as u64;
            let flushed = self.flush(control, id, options, now);
            let alive = flushed || self.peers.contains_key(&id);
            if alive {
                control.manager.telemetry_mut().note_requests_sent(count);
            }
            return Ok(alive);
        }
        if let Some(peer) = self.peers.get_mut(&id) {
            for req in tracked {
                peer.pieces.cancel(req);
            }
        }
        queued.map(|_| false).map_err(Into::into)
    }

    pub fn cancel_download_block(
        &mut self,
        control: &mut PeerControl<'_>,
        torrent: TorrentId,
        block: u32,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        let mut canceled = Vec::new();
        if let Some(peers) = self.by_torrent.get(&torrent) {
            for &id in peers {
                if let Some(peer) = self.peers.get_mut(&id) {
                    peer.pieces
                        .discard_block_into(block, control.pool, |r| canceled.push((id, r)));
                }
            }
        }
        if !canceled.is_empty() {
            control
                .manager
                .telemetry_mut()
                .note_requests_cancelled(canceled.len() as u64);
        }
        for (id, r) in canceled {
            let msg = BtMsg::Cancel {
                index: r.piece,
                offset: r.offset,
                length: r.length,
            };
            self.queue(control, id, msg, options, now)?;
        }
        Ok(())
    }

    pub(super) fn reject(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        request: BlockRequest,
        options: WireOptions,
        now: u64,
    ) -> Result<bool, EngineError> {
        let msg = BtMsg::FextReject {
            index: request.piece,
            offset: request.offset,
            length: request.length,
        };
        self.queue(control, id, msg, options, now)
    }
}
