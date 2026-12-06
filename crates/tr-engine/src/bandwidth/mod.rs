mod alt_speeds;
mod groups;
mod limiter;
pub(crate) use limiter::WebseedReservation;

#[cfg(test)]
mod bandwidth_tests;

use std::collections::{BTreeMap, VecDeque};

pub use alt_speeds::{AltSpeedChange, AltSpeedReason, AltSpeedSettings, AltSpeeds};
pub use groups::{
    BandwidthGroup, GroupBandwidth, GroupError, GroupUpdate, MAX_BANDWIDTH_GROUPS,
    MAX_GROUP_NAME_BYTES,
};

use limiter::Band;

pub const BANDWIDTH_PERIOD_MS: u64 = 500;
pub const PHASE_ONE_BYTES: u64 = 3000;

const HISTORY_MS: i64 = 2000;
pub(super) const HISTORY_BUCKETS: usize = 8;
const GRANULARITY_MS: i64 = HISTORY_MS / HISTORY_BUCKETS as i64;

#[derive(Clone, Debug, Default)]
pub(super) struct History(pub(super) VecDeque<(i64, u64)>);

impl History {
    pub(super) fn add(&mut self, now_ms: i64, bytes: u64) {
        // A backward clock step would otherwise merge every later sample into one bucket.
        if self.0.back().is_some_and(|&(start, _)| now_ms < start) {
            self.0.clear();
        }
        if let Some((start, count)) = self.0.back_mut()
            && now_ms <= start.saturating_add(GRANULARITY_MS)
        {
            *count = count.saturating_add(bytes);
            return;
        }
        if self.0.len() == HISTORY_BUCKETS {
            self.0.pop_front();
        }
        self.0.push_back((now_ms, bytes));
    }

    pub(super) fn speed(&self, now_ms: i64) -> u64 {
        self.0
            .iter()
            .rev()
            .take_while(|(start, _)| now_ms.saturating_sub(*start) < HISTORY_MS)
            .fold(0u64, |sum, (_, bytes)| sum.saturating_add(*bytes))
            / 2
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerGrant {
    pub peer: PeerKey,
    pub priority: Priority,
    pub round: Priority,
    /// Initial ceiling. Shared budgets may shrink as other grants consume bytes.
    pub bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BandwidthScope<'a> {
    Session,
    Group(&'a str),
    Torrent(TorrentKey),
    Peer(PeerKey),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rates {
    pub raw_bytes_per_second: u64,
    pub piece_bytes_per_second: u64,
}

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

impl Priority {
    pub(super) const fn weight(self) -> u64 {
        match self {
            Self::High => 3,
            Self::Normal => 2,
            Self::Low => 1,
        }
    }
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
    webseed: bool,
    webseed_allowance: u64,
    webseed_epoch: u64,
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
