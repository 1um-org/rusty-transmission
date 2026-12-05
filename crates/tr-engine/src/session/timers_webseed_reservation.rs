use std::time::Instant as StdInstant;

use crate::bandwidth::{BandwidthTree, WebseedReservation};
use crate::session::mediators::WebseedTask;
use crate::torrent::TorrentId;

use super::WebseedState;

impl WebseedState {
    pub(crate) fn finish_reserved_task(
        &mut self,
        task: &WebseedTask,
        success: bool,
        used: Option<u64>,
        bandwidth: &mut BandwidthTree,
        now_ms: i64,
        now: StdInstant,
    ) {
        self.release_task(
            task.torrent,
            task.ticket,
            true,
            success,
            Some(bandwidth),
            used,
            now_ms,
            now,
        );
    }

    pub(crate) fn cancel_task(
        &mut self,
        task: &WebseedTask,
        bandwidth: &mut BandwidthTree,
        now_ms: i64,
        now: StdInstant,
    ) {
        self.release_task(
            task.torrent,
            task.ticket,
            false,
            false,
            Some(bandwidth),
            Some(0),
            now_ms,
            now,
        );
    }

    pub(crate) fn abort_ticket(
        &mut self,
        torrent: TorrentId,
        ticket: crate::peer::webseed::WebseedTicket,
        bandwidth: &mut BandwidthTree,
        now_ms: i64,
        now: StdInstant,
    ) {
        self.release_task(
            torrent,
            ticket,
            false,
            false,
            Some(bandwidth),
            Some(0),
            now_ms,
            now,
        );
    }

    fn release_task(
        &mut self,
        torrent: TorrentId,
        ticket: crate::peer::webseed::WebseedTicket,
        completed: bool,
        success: bool,
        bandwidth: Option<&mut BandwidthTree>,
        used: Option<u64>,
        now_ms: i64,
        now: StdInstant,
    ) {
        let pending = self
            .pending
            .iter()
            .position(|p| p.torrent == torrent && p.ticket == ticket)
            .map(|idx| self.pending.remove(idx));
        let Some(pending) = pending else { return };
        if let Some(count) = self.active.get_mut(&torrent) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.active.remove(&torrent);
            }
        }
        for block in pending.blocks {
            self.in_flight.remove(&(torrent, block));
        }
        if let Some((_, seeds, _)) = self.entries.get_mut(&torrent)
            && let Some(seed) = seeds.get_mut(pending.url_idx)
        {
            if completed {
                seed.finish(ticket, success, now);
            } else {
                seed.cancel(ticket);
            }
        }
        if let (Some(reservation), Some(bandwidth)) = (pending.reservation, bandwidth) {
            let charged = used.unwrap_or(reservation.bytes());
            bandwidth.finish_webseed(reservation, charged, now_ms);
        }
    }

    pub(crate) fn reserve_task(&mut self, task: &WebseedTask, reservation: WebseedReservation) {
        if let Some(pending) = self
            .pending
            .iter_mut()
            .find(|p| p.torrent == task.torrent && p.ticket == task.ticket)
        {
            pending.reservation = Some(reservation);
        }
    }

    pub(crate) fn trim_task(&mut self, task: &mut WebseedTask, budget: u64) -> u64 {
        let (mut kept, mut used) = (Vec::new(), 0u64);
        for item in std::mem::take(&mut task.blocks) {
            let size = u64::from(item.1.length);
            if used.saturating_add(size) <= budget {
                used = used.saturating_add(size);
                kept.push(item);
            } else {
                self.in_flight.remove(&(task.torrent, item.0));
            }
        }
        task.blocks = kept;
        if let Some(pending) = self
            .pending
            .iter_mut()
            .find(|p| p.torrent == task.torrent && p.ticket == task.ticket)
        {
            pending.blocks = task.blocks.iter().map(|(id, _)| *id).collect();
        }
        used
    }
}
