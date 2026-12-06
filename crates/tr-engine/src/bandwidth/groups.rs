use thiserror::Error;
use tr_codec::CodecError;
use tr_codec::json::state_files::{encode_bandwidth_groups, parse_bandwidth_groups};

pub use tr_codec::json::state_files::BandwidthGroup;

use super::{Bands, BandwidthTree, Direction, ParentLimits, TorrentKey};

pub const MAX_GROUP_NAME_BYTES: usize = 256;
pub const MAX_BANDWIDTH_GROUPS: usize = 1024;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum GroupError {
    #[error("No group name given")]
    EmptyName,
    #[error("bandwidth group name exceeds {MAX_GROUP_NAME_BYTES} bytes")]
    NameTooLong,
    #[error("bandwidth group limit of {MAX_BANDWIDTH_GROUPS} reached")]
    TooManyGroups,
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

    fn is_default(&self) -> bool {
        let mut d = BandwidthGroup::default();
        d.name.clone_from(&self.settings.name);
        self.settings == d && self.honors_session == ParentLimits::both(true)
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

    fn update(&mut self, u: GroupUpdate) {
        let s = &mut self.settings;
        s.download_limit = u.download_limit.unwrap_or(s.download_limit);
        s.upload_limit = u.upload_limit.unwrap_or(s.upload_limit);
        s.download_limited = u.download_limited.unwrap_or(s.download_limited);
        s.upload_limited = u.upload_limited.unwrap_or(s.upload_limited);
        if let Some(v) = u.honors_session_limits {
            self.honors_session = ParentLimits::both(v);
        }
    }
}

impl BandwidthTree {
    pub fn groups(&self) -> &[GroupBandwidth] {
        &self.groups
    }

    pub fn group(&self, name: &str) -> Option<&GroupBandwidth> {
        let name = name.trim();
        self.groups.iter().find(|group| group.name() == name)
    }

    /// Drop groups that no torrent references and that still hold default settings.
    /// Surviving torrents get their group index remapped.
    pub fn prune_unused_groups(&mut self) {
        let mut referenced = vec![false; self.groups.len()];
        for node in self.torrents.values() {
            if let Some(slot) = node.group.and_then(|index| referenced.get_mut(index)) {
                *slot = true;
            }
        }
        let mut remap: Vec<Option<usize>> = vec![None; self.groups.len()];
        let mut kept = Vec::with_capacity(self.groups.len());
        for (index, group) in std::mem::take(&mut self.groups).into_iter().enumerate() {
            if referenced.get(index).copied().unwrap_or(true) || !group.is_default() {
                if let Some(slot) = remap.get_mut(index) {
                    *slot = Some(kept.len());
                }
                kept.push(group);
            }
        }
        for node in self.torrents.values_mut() {
            node.group = node.group.and_then(|i| remap.get(i).copied().flatten());
        }
        self.groups = kept;
    }

    pub fn check_group_assignment(&self, name: &str) -> Result<(), GroupError> {
        let name = name.trim();
        if !name.is_empty() {
            self.check_group_add(name)?;
        }
        Ok(())
    }

    fn check_group_add(&self, name: &str) -> Result<(), GroupError> {
        if name.len() > MAX_GROUP_NAME_BYTES {
            return Err(GroupError::NameTooLong);
        }
        if self.groups.len() >= MAX_BANDWIDTH_GROUPS && self.groups.iter().all(|g| g.name() != name)
        {
            return Err(GroupError::TooManyGroups);
        }
        Ok(())
    }

    pub fn update_group(&mut self, name: &str, update: GroupUpdate) -> Result<(), GroupError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(GroupError::EmptyName);
        }
        if [update.download_limit, update.upload_limit]
            .iter()
            .flatten()
            .any(|&v| v < 0)
        {
            return Err(GroupError::NegativeLimit);
        }
        let group = self.ensure_group(name)?;
        if let Some(group) = self.groups.get_mut(group) {
            group.update(update);
        }
        Ok(())
    }

    pub fn set_group_parent_limits(&mut self, name: &str, limits: ParentLimits) -> bool {
        let name = name.trim();
        let Some(group) = self.groups.iter_mut().find(|group| group.name() == name) else {
            return false;
        };
        group.honors_session = limits;
        true
    }

    pub fn set_torrent_group(&mut self, torrent: TorrentKey, name: &str) -> bool {
        if !self.torrents.contains_key(&torrent) || self.check_group_assignment(name).is_err() {
            return false;
        }
        let group = self.resolve_group(Some(name));
        let gname = group
            .and_then(|i| self.groups.get(i))
            .map(|g| g.name().to_owned());
        if let Some(node) = self.torrents.get_mut(&torrent) {
            node.group = group;
            node.config.group = gname;
        }
        true
    }

    pub fn decode_groups(&mut self, bytes: &[u8]) -> Result<(), GroupError> {
        self.decode_groups_checked(bytes).map(|_| ())
    }

    pub fn decode_groups_checked(&mut self, bytes: &[u8]) -> Result<usize, GroupError> {
        let settings = parse_bandwidth_groups(bytes)?;
        let (mut next, mut skipped, mut logged) = (self.groups.clone(), 0usize, Vec::new());
        for (name, group) in settings {
            match self.update_group(&name, GroupUpdate::from(&group)) {
                Ok(()) => {}
                Err(error @ (GroupError::NameTooLong | GroupError::TooManyGroups)) => {
                    skipped += 1;
                    if logged.len() < 8 {
                        logged.push(format!("{} ({error})", truncate_group_name(&name)));
                    }
                }
                Err(error) => {
                    std::mem::swap(&mut self.groups, &mut next);
                    return Err(error);
                }
            }
        }
        if skipped > 0 {
            let more = skipped.saturating_sub(logged.len());
            let mut tail = String::new();
            if more > 0 {
                tail = format!(" (+{more} more)");
            }
            log::warn!(
                "Skipped {skipped} legacy bandwidth group(s) exceeding limits: [{}]{tail}",
                logged.join(", ")
            );
        }
        Ok(skipped)
    }

    pub fn encode_groups(&self) -> Result<String, GroupError> {
        let map = self
            .groups
            .iter()
            .map(|g| (g.name().to_owned(), g.settings()))
            .collect();
        Ok(encode_bandwidth_groups(&map)?)
    }

    pub(super) fn resolve_group(&mut self, name: Option<&str>) -> Option<usize> {
        let name = name.map(str::trim).filter(|n| !n.is_empty())?;
        self.ensure_group(name)
            .inspect_err(|e| log::warn!("Ignoring bandwidth group assignment: {e}"))
            .ok()
    }

    fn ensure_group(&mut self, name: &str) -> Result<usize, GroupError> {
        self.check_group_add(name)?;
        if let Some(index) = self.groups.iter().position(|group| group.name() == name) {
            return Ok(index);
        }
        let index = self.groups.len();
        self.groups.push(GroupBandwidth::new(name));
        Ok(index)
    }
}

fn truncate_group_name(name: &str) -> String {
    const LIMIT: usize = 64;
    if name.len() <= LIMIT {
        return name.to_owned();
    }
    let end = name
        .char_indices()
        .map(|(i, c)| i + c.len_utf8())
        .take_while(|&end| end <= LIMIT)
        .last()
        .unwrap_or(0);
    format!(
        "{}... ({}B)",
        name.get(..end).unwrap_or_default(),
        name.len()
    )
}

#[cfg(test)]
#[test]
fn truncate_group_name_respects_utf8_boundaries() {
    assert_eq!(truncate_group_name("short"), "short");
    let a = "a".repeat(300);
    assert_eq!(
        truncate_group_name(&a),
        format!("{}... (300B)", "a".repeat(64))
    );
    let u = "é".repeat(40);
    assert_eq!(
        truncate_group_name(&u),
        format!("{}... (80B)", "é".repeat(32))
    );
}
