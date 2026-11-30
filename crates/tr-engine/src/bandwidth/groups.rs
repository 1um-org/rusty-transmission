use std::collections::BTreeMap;

use thiserror::Error;
use tr_codec::CodecError;
use tr_codec::json::state_files::{encode_bandwidth_groups, parse_bandwidth_groups};

pub use tr_codec::json::state_files::BandwidthGroup;

use super::{Bands, BandwidthTree, Direction, ParentLimits, TorrentKey};

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum GroupError {
    #[error("No group name given")]
    EmptyName,
    #[error("bandwidth group limits must be nonnegative")]
    NegativeLimit,
    #[error(transparent)]
    Codec(#[from] CodecError),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupUpdate {
    pub download_limit: Option<i64>,
    pub upload_limit: Option<i64>,
    pub download_limited: Option<bool>,
    pub upload_limited: Option<bool>,
    pub honors_session_limits: Option<bool>,
}

impl From<&BandwidthGroup> for GroupUpdate {
    fn from(settings: &BandwidthGroup) -> Self {
        Self {
            download_limit: Some(settings.download_limit),
            upload_limit: Some(settings.upload_limit),
            download_limited: Some(settings.download_limited),
            upload_limited: Some(settings.upload_limited),
            honors_session_limits: Some(settings.honors_session_limits),
        }
    }
}

#[derive(Clone, Debug)]
pub struct GroupBandwidth {
    settings: BandwidthGroup,
    pub(super) bands: Bands,
    pub(super) honors_session: ParentLimits,
}

impl GroupBandwidth {
    fn new(name: &str) -> Self {
        Self {
            settings: BandwidthGroup {
                name: name.to_owned(),
                ..BandwidthGroup::default()
            },
            bands: Bands::default(),
            honors_session: ParentLimits::both(true),
        }
    }

    pub fn name(&self) -> &str {
        &self.settings.name
    }

    pub fn settings(&self) -> BandwidthGroup {
        BandwidthGroup {
            honors_session_limits: self.honors_session.upload,
            ..self.settings.clone()
        }
    }

    pub fn honors_session_limits(&self, dir: Direction) -> bool {
        self.honors_session.get(dir)
    }

    pub fn limit(&self, dir: Direction) -> Option<u64> {
        let (limited, kbps) = match dir {
            Direction::Download => (self.settings.download_limited, self.settings.download_limit),
            Direction::Upload => (self.settings.upload_limited, self.settings.upload_limit),
        };
        limited.then(|| (kbps as u64).saturating_mul(1000))
    }

    fn update(&mut self, update: GroupUpdate) {
        if let Some(value) = update.download_limit {
            self.settings.download_limit = value;
        }
        if let Some(value) = update.upload_limit {
            self.settings.upload_limit = value;
        }
        if let Some(value) = update.download_limited {
            self.settings.download_limited = value;
        }
        if let Some(value) = update.upload_limited {
            self.settings.upload_limited = value;
        }
        if let Some(value) = update.honors_session_limits {
            self.honors_session = ParentLimits::both(value);
        }
    }
}

impl BandwidthTree {
    pub fn groups(&self) -> &[GroupBandwidth] {
        &self.groups
    }

    pub fn group(&self, name: &str) -> Option<&GroupBandwidth> {
        self.groups.iter().find(|group| group.name() == name)
    }

    pub fn update_group(&mut self, name: &str, update: GroupUpdate) -> Result<(), GroupError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(GroupError::EmptyName);
        }
        if [update.download_limit, update.upload_limit]
            .into_iter()
            .flatten()
            .any(|limit| limit < 0)
        {
            return Err(GroupError::NegativeLimit);
        }
        let group = self.ensure_group(name);
        if let Some(group) = self.groups.get_mut(group) {
            group.update(update);
        }
        Ok(())
    }

    pub fn set_group_parent_limits(&mut self, name: &str, limits: ParentLimits) -> bool {
        let Some(group) = self.groups.iter_mut().find(|group| group.name() == name) else {
            return false;
        };
        group.honors_session = limits;
        true
    }

    pub fn set_torrent_group(&mut self, torrent: TorrentKey, name: &str) -> bool {
        if !self.torrents.contains_key(&torrent) {
            return false;
        }
        let group = self.resolve_group(Some(name));
        let name = group
            .and_then(|index| self.groups.get(index))
            .map(|group| group.name().to_owned());
        if let Some(node) = self.torrents.get_mut(&torrent) {
            node.group = group;
            node.config.group = name;
        }
        true
    }

    pub fn decode_groups(&mut self, bytes: &[u8]) -> Result<(), GroupError> {
        let settings = parse_bandwidth_groups(bytes)?;
        let mut next = self.groups.clone();
        for (name, group) in settings {
            if let Err(error) = self.update_group(&name, GroupUpdate::from(&group)) {
                std::mem::swap(&mut self.groups, &mut next);
                return Err(error);
            }
        }
        Ok(())
    }

    pub fn encode_groups(&self) -> Result<String, GroupError> {
        let groups: BTreeMap<_, _> = self
            .groups
            .iter()
            .map(|group| (group.name().to_owned(), group.settings()))
            .collect();
        Ok(encode_bandwidth_groups(&groups)?)
    }

    pub(super) fn resolve_group(&mut self, name: Option<&str>) -> Option<usize> {
        name.map(str::trim)
            .filter(|name| !name.is_empty())
            .map(|name| self.ensure_group(name))
    }

    fn ensure_group(&mut self, name: &str) -> usize {
        if let Some(index) = self.groups.iter().position(|group| group.name() == name) {
            return index;
        }
        let index = self.groups.len();
        self.groups.push(GroupBandwidth::new(name));
        index
    }
}
