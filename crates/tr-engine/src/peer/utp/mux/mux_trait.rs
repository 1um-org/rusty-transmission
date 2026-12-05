//! `UtpMux` trait implementation for the synchronous demultiplexer.

use std::net::IpAddr;

use super::Mux;
use crate::peer::utp::conn::{Connection, Outcome};
use crate::peer::utp::{UtpConnectionId, UtpEvent, UtpMux};

pub(super) fn same_ip(left: IpAddr, right: IpAddr) -> bool {
    left == right
        || match (left, right) {
            (IpAddr::V4(v4), IpAddr::V6(v6)) | (IpAddr::V6(v6), IpAddr::V4(v4)) => {
                v6.to_ipv4() == Some(v4)
            }
            _ => false,
        }
}

impl UtpMux for Mux {
    fn tick(&mut self, now_ms: u64) {
        self.now = self.now.max(now_ms);
        let ids: Vec<_> = self.connections.keys().copied().collect();
        for id in ids {
            self.tick_connection(id);
        }
    }

    fn drain_events(&mut self) -> Vec<UtpEvent> {
        std::mem::take(&mut self.events)
    }

    fn utp_read_drained(&mut self, conn_id: UtpConnectionId) {
        self.apply(conn_id, |conn, _, _, _| conn.read_drained());
        self.report(conn_id, Outcome::Active);
        self.apply(conn_id, Connection::issue_ack);
    }
}
