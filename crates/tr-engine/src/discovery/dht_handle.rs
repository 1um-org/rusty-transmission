//! Fire-and-forget command surface of `DhtHandle`.

use std::{io, net::SocketAddr};

use tokio::sync::oneshot;
use tr_codec::{InfoHash, Port};

use super::{DhtCmd, DhtHandle, MAX_DATAGRAM, dht_persist};
use crate::disk::ConfinedDir;
use crate::error::EngineError;

impl DhtHandle {
    pub fn handle_packet(&self, src: SocketAddr, buf: &[u8]) {
        if buf.len() <= MAX_DATAGRAM
            && let Ok(permit) = self.0.try_reserve()
        {
            permit.send(DhtCmd::Packet(src, buf.to_vec()));
        }
    }

    /// Announce a torrent whose metadata has already established that it is public.
    pub fn announce(&self, ih: InfoHash, port: Port) {
        self.announce_torrent(ih, port, false);
    }
    pub fn announce_torrent(&self, ih: InfoHash, port: Port, private: bool) {
        if !private {
            let _ = self.0.try_send(DhtCmd::Announce(ih, port));
        }
    }
    pub fn add_node(&self, addr: SocketAddr) {
        self.add_peer_node(addr, false);
    }
    pub fn add_peer_node(&self, addr: SocketAddr, private: bool) {
        if !private {
            let _ = self.0.try_send(DhtCmd::AddNode(addr));
        }
    }

    pub async fn shutdown_save(
        &self,
        dir: &ConfinedDir,
        write_dat: bool,
    ) -> Result<bool, EngineError> {
        let (tx, rx) = oneshot::channel();
        let pipe = || io::Error::new(io::ErrorKind::BrokenPipe, "DHT actor stopped");
        let sent = self.0.send(DhtCmd::ShutdownSave(tx)).await;
        sent.map_err(|_| pipe())?;
        let snapshot = rx.await.map_err(|_| pipe())?;
        if let Some(bytes) = snapshot.filter(|_| write_dat) {
            dht_persist::save(dir, &bytes)?;
            return Ok(true);
        }
        Ok(false)
    }
}
