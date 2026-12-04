mod alt_speeds;
mod groups;
mod limiter;

#[cfg(test)]
mod bandwidth_tests;

use std::collections::BTreeMap;

pub use alt_speeds::{AltSpeedChange, AltSpeedReason, AltSpeedSettings, AltSpeeds};
pub use groups::{BandwidthGroup, GroupBandwidth, GroupError, GroupUpdate};
pub use limiter::{BANDWIDTH_PERIOD_MS, BandwidthScope, PHASE_ONE_BYTES, PeerGrant, Rates};

use limiter::Band;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Download,
    Upload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeerKey(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TorrentKey(pub u64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
}

/// Enabled limits in bytes per second. A session limit of Some(0) means paused (0 B/s), not unlimited.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    pub download: Option<u64>,
    pub upload: Option<u64>,
}

impl Limits {
    pub const fn get(self, direction: Direction) -> Option<u64> {
        match direction {
            Direction::Download => self.download,
            Direction::Upload => self.upload,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ParentLimits {
    pub download: bool,
    pub upload: bool,
}

impl ParentLimits {
    pub const fn both(honors: bool) -> Self {
        Self {
            download: honors,
            upload: honors,
        }
    }

    pub const fn get(self, direction: Direction) -> bool {
        match direction {
            Direction::Download => self.download,
            Direction::Upload => self.upload,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TorrentBandwidth {
    pub group: Option<String>,
    pub limits: Limits,
    pub honors_session_limits: bool,
}

impl Default for TorrentBandwidth {
    fn default() -> Self {
        Self {
            group: None,
            limits: Limits::default(),
            honors_session_limits: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerBandwidth {
    pub limits: Limits,
    pub honors_parent_limits: ParentLimits,
    pub priority: Priority,
}

impl Default for PeerBandwidth {
    fn default() -> Self {
        Self {
            limits: Limits::default(),
            honors_parent_limits: ParentLimits::both(true),
            priority: Priority::Normal,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Bands {
    down: Band,
    up: Band,
}

impl Bands {
    fn get(&self, dir: Direction) -> &Band {
        match dir {
            Direction::Download => &self.down,
            Direction::Upload => &self.up,
        }
    }

    fn get_mut(&mut self, dir: Direction) -> &mut Band {
        match dir {
            Direction::Download => &mut self.down,
            Direction::Upload => &mut self.up,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct TorrentNode {
    config: TorrentBandwidth,
    priority: Priority,
    group: Option<usize>,
    bands: Bands,
}

#[derive(Clone, Debug)]
struct PeerNode {
    torrent: TorrentKey,
    config: PeerBandwidth,
    bands: Bands,
}

#[derive(Clone, Debug, Default)]
pub struct BandwidthTree {
    pub session: Limits,
    bands: Bands,
    groups: Vec<GroupBandwidth>,
    torrents: BTreeMap<TorrentKey, TorrentNode>,
    peers: BTreeMap<PeerKey, PeerNode>,
}

impl BandwidthTree {
    pub fn put_torrent(&mut self, key: TorrentKey, mut torrent: TorrentBandwidth) {
        let group = self.resolve_group(torrent.group.as_deref());
        torrent.group = group
            .and_then(|index| self.groups.get(index))
            .map(|group| group.name().to_owned());
        let node = self.torrents.entry(key).or_default();
        node.config = torrent;
        node.group = group;
    }

    pub fn torrent(&self, key: TorrentKey) -> Option<&TorrentBandwidth> {
        self.torrents.get(&key).map(|node| &node.config)
    }

    pub fn set_torrent_priority(&mut self, key: TorrentKey, priority: Priority) -> bool {
        let Some(torrent) = self.torrents.get_mut(&key) else {
            return false;
        };
        torrent.priority = priority;
        true
    }

    pub fn remove_torrent(&mut self, key: TorrentKey) -> Option<TorrentBandwidth> {
        self.peers.retain(|_, peer| peer.torrent != key);
        self.torrents.remove(&key).map(|node| node.config)
    }

    pub fn set_peer_torrent(&mut self, peer: PeerKey, torrent: TorrentKey) -> bool {
        if !self.torrents.contains_key(&torrent) {
            return false;
        }
        self.peers
            .entry(peer)
            .or_insert_with(|| PeerNode {
                torrent,
                config: PeerBandwidth::default(),
                bands: Bands::default(),
            })
            .torrent = torrent;
        true
    }

    pub fn configure_peer(&mut self, peer: PeerKey, config: PeerBandwidth) -> bool {
        let Some(node) = self.peers.get_mut(&peer) else {
            return false;
        };
        node.config = config;
        true
    }

    pub fn remove_peer(&mut self, key: PeerKey) -> Option<TorrentKey> {
        self.peers.remove(&key).map(|node| node.torrent)
    }

    pub fn peer_torrent(&self, key: PeerKey) -> Option<(TorrentKey, &TorrentBandwidth)> {
        let torrent = self.peers.get(&key)?.torrent;
        Some((torrent, self.torrent(torrent)?))
    }

    pub fn peers(&self) -> impl Iterator<Item = (PeerKey, TorrentKey)> + '_ {
        self.peers.iter().map(|(&peer, node)| (peer, node.torrent))
    }
}
