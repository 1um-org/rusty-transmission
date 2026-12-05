use super::*;

impl Outbound {
    pub fn flush_one(
        &mut self,
        wire: &mut PeerWire,
        credit: &mut UploadCredit,
        options: WireOptions,
        mailbox: &PeerIoMailbox,
        now_ms: u64,
    ) -> FlushStatus {
        while let Some(frame) = self.queued.front() {
            if !frame.delivery.allowed(wire, options) {
                if let Some(frame) = self.pop() {
                    credit.release(self.peer, frame.credit_len());
                }
                continue;
            }
            // Pieces and control frames are already encoded into a single `Bytes`.
            let mut permits = match mailbox.try_reserve_many(1) {
                Ok(permits) => permits,
                Err(TrySendError::Full(())) => {
                    self.blocked_since.get_or_insert(now_ms);
                    return FlushStatus::Backpressure;
                }
                Err(TrySendError::Closed(())) => return FlushStatus::Closed,
            };
            self.blocked_since = None;
            let Some(frame) = self.pop() else {
                return FlushStatus::Empty;
            };
            let credit_len = frame.credit_len();
            if let Some(permit) = permits.next() {
                permit.send(PeerIoCommand::Write {
                    data: frame.data,
                    upload_credit: credit_len,
                    is_piece: frame.is_piece,
                });
            }
            match frame.delivery {
                Delivery::Choke(choking) => wire.local_choking = choking,
                Delivery::Interested(interested) => wire.local_interested = interested,
                _ => {}
            }
            wire.last_sent_ms = wire.last_sent_ms.max(now_ms);
            return FlushStatus::Sent;
        }
        FlushStatus::Empty
    }
}
