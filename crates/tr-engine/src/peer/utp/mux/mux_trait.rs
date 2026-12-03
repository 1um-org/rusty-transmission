//! `UtpMux` trait implementation for the synchronous demultiplexer.

use super::Mux;
use crate::peer::utp::conn::{Connection, Outcome};
use crate::peer::utp::{UtpConnectionId, UtpEvent, UtpMux};

impl UtpMux for Mux {
    fn tick(&mut self, now_ms: u64) {
        self.now = self.now.max(now_ms);
        let ids: Vec<_> = self.connections.keys().copied().collect();
        for id in ids {
            self.tick_connection(id);
        }
    }

    fn drain_events(&mut self) -> Vec<UtpEvent> {
        let mut events = std::mem::take(&mut self.events);
        events.extend(
            std::mem::take(&mut self.readable)
                .into_iter()
                .map(UtpEvent::Readable),
        );
        events
    }

    fn utp_read_drained(&mut self, conn_id: UtpConnectionId) {
        self.apply(conn_id, |conn, _, _, _| conn.read_drained());
        self.report(conn_id, Outcome::Active);
        self.apply(conn_id, Connection::issue_ack);
    }
}
