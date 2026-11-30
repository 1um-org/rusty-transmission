use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Download,
    Upload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeerKey(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TorrentKey(pub u64);

/// An enabled direction's bytes-per-second limit. A zero limit pauses that direction.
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupBandwidth {
    pub name: String,
    pub limits: Limits,
    pub honors_session_limits: bool,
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

#[derive(Clone, Debug, Default)]
pub struct BandwidthTree {
    pub session: Limits,
    groups: Vec<GroupBandwidth>,
    torrents: BTreeMap<TorrentKey, TorrentBandwidth>,
    peers: BTreeMap<PeerKey, TorrentKey>,
}

impl BandwidthTree {
    pub fn groups(&self) -> &[GroupBandwidth] {
        &self.groups
    }

    pub fn group(&self, name: &str) -> Option<&GroupBandwidth> {
        self.groups.iter().find(|group| group.name == name)
    }

    /// Replace a named group in place to preserve creation order.
    pub fn put_group(&mut self, group: GroupBandwidth) {
        if let Some(current) = self
            .groups
            .iter_mut()
            .find(|current| current.name == group.name)
        {
            *current = group;
        } else {
            self.groups.push(group);
        }
    }

    pub fn put_torrent(&mut self, key: TorrentKey, torrent: TorrentBandwidth) {
        self.torrents.insert(key, torrent);
    }

    pub fn torrent(&self, key: TorrentKey) -> Option<&TorrentBandwidth> {
        self.torrents.get(&key)
    }

    pub fn remove_torrent(&mut self, key: TorrentKey) -> Option<TorrentBandwidth> {
        self.peers.retain(|_, torrent| *torrent != key);
        self.torrents.remove(&key)
    }

    pub fn set_peer_torrent(&mut self, peer: PeerKey, torrent: TorrentKey) -> bool {
        if !self.torrents.contains_key(&torrent) {
            return false;
        }
        self.peers.insert(peer, torrent);
        true
    }

    pub fn remove_peer(&mut self, key: PeerKey) -> Option<TorrentKey> {
        self.peers.remove(&key)
    }

    pub fn peer_torrent(&self, key: PeerKey) -> Option<(TorrentKey, &TorrentBandwidth)> {
        let &torrent = self.peers.get(&key)?;
        Some((torrent, self.torrents.get(&torrent)?))
    }

    pub fn peers(&self) -> impl Iterator<Item = (PeerKey, TorrentKey)> + '_ {
        self.peers.iter().map(|(&peer, &torrent)| (peer, torrent))
    }
}
