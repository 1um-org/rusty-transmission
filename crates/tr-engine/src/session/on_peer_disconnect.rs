//! Drop a peer and release its resources.

use super::*;

impl PeerBook {
    #[cfg(test)]
    pub fn disconnect(&mut self, control: &mut PeerControl<'_>, id: PeerConnectionId) -> bool {
        self.disconnect_with(control, id, DisconnectReason::StopOrShutdown)
    }

    pub fn disconnect_with(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        reason: DisconnectReason,
    ) -> bool {
        let Some(mut peer) = self.peers.remove(&id) else {
            return false;
        };
        if let Some(list) = self.by_torrent.get_mut(&peer.connection.torrent) {
            list.retain(|&pid| pid != id);
            if list.is_empty() {
                self.by_torrent.remove(&peer.connection.torrent);
            }
        }
        if peer.mailbox.try_send(PeerIoCommand::Close).is_err() {
            (peer.abort)();
        }
        peer.pieces.clear(control.pool);
        self.credit.release_peer(id);
        let started = self.connected_at_ms.remove(&id).unwrap_or(self.last_now_ms);
        let duration_ms = self.last_now_ms.saturating_sub(started);
        let useful_bytes = peer.bytes_to_client.saturating_add(peer.bytes_to_peer);
        control.manager.disconnect(id);
        control.manager.record_session_end(
            peer.connection.torrent,
            peer.connection.addr.socket_addr(),
            duration_ms,
            useful_bytes,
        );
        control.manager.telemetry_mut().record_disconnect(reason);
        control.bandwidth.remove_peer(PeerKey(id.0));
        true
    }
}
