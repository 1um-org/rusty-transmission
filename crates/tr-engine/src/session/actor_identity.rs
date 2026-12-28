//! The `peer_id` and tracker `key` that private torrents keep across restarts.

use tr_codec::crypto::sha1_digest;
use tr_codec::{InfoHash, PeerId};

use crate::disk::{ConfinedDir, read_or_create_secret};
use crate::error::EngineError;
use crate::peer::handshake::HandshakeTorrent;
use crate::seams::RngMode;
use crate::session::actor::SessionActor;
use crate::torrent::state::TorrentEntry;

#[cfg(test)]
#[path = "actor_test_boot.rs"]
pub(in crate::session::actor) mod test_boot;
#[cfg(test)]
#[path = "actor_identity_tests.rs"]
mod tests;

const SECRET_FILE: &str = "peer-identity";

/// A private tracker keys its peer row on `peer_id`, so a stable one updates that row after a
/// restart instead of leaving a ghost beside it. Public torrents never use this: a stable id
/// would link the user across addresses.
pub(in crate::session::actor) struct PeerIdentity {
    secret: [u8; 32],
}

impl PeerIdentity {
    /// The caller holds the config lock. An unusable secret file never fails the boot.
    pub(in crate::session::actor) fn load(config: &ConfinedDir) -> Result<Self, EngineError> {
        // Always the OS source: the seeded session RNG also feeds `peer_id` and uTP.
        let mut rng = RngMode::Os;
        let secret = match read_or_create_secret(config, SECRET_FILE, |out| rng.fill_bytes(out)) {
            Ok(secret) => secret,
            Err(error) => {
                log::warn!(
                    "{SECRET_FILE} is unusable ({error}); private torrents get a new peer id each run"
                );
                let mut secret = [0; 32];
                rng.fill_bytes(&mut secret)?;
                secret
            }
        };
        Ok(Self { secret })
    }

    pub(in crate::session::actor) fn of(&self, hash: InfoHash) -> (PeerId, u32) {
        let mut input = [0; 52];
        let (secret, info_hash) = input.split_at_mut(self.secret.len());
        secret.copy_from_slice(&self.secret);
        info_hash.copy_from_slice(hash.as_bytes());
        let digest = sha1_digest(&input);
        let (mut id, mut key) = ([0; 12], [0; 4]);
        id.iter_mut().zip(digest).for_each(|(dst, src)| *dst = src);
        key.iter_mut()
            .zip(digest.into_iter().skip(12))
            .for_each(|(dst, src)| *dst = src);
        (
            PeerId::from_random_bytes(PeerId::TR4140_PREFIX, id),
            u32::from_be_bytes(key),
        )
    }
}

fn is_private(entry: &TorrentEntry) -> bool {
    entry
        .torrent
        .metainfo
        .as_ref()
        .is_some_and(|m| m.is_private)
}

impl SessionActor {
    /// `(peer_id, tracker key)` the torrent announces with.
    pub(in crate::session::actor) fn identity_of(&mut self, hash: InfoHash) -> (PeerId, u32) {
        let torrents = &self.inbox.state.torrents;
        let entry = torrents
            .id_by_hash(&hash)
            .and_then(|id| torrents.torrents.get(&id));
        if entry.is_some_and(is_private) {
            self.identity.of(hash)
        } else {
            (self.network.peer_id, self.network.tracker_key)
        }
    }

    /// The torrents that accept a handshake, each with the `peer_id` it announces.
    pub(in crate::session::actor) fn handshake_torrents(&mut self) -> Vec<HandshakeTorrent> {
        let torrents = self.inbox.state.torrents.torrents.values();
        let accepted: Vec<_> = torrents
            .filter(|e| self.accepts_handshake(e))
            .map(|e| (e.torrent.id, e.torrent.info_hash, is_private(e)))
            .collect();
        accepted
            .into_iter()
            .map(|(torrent, info_hash, private)| HandshakeTorrent {
                torrent,
                info_hash,
                peer_id: self.identity_of(info_hash).0,
                private,
            })
            .collect()
    }
}
