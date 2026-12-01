#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use tr_codec::bencode::{BencValue, decode, encode_into};
use tr_codec::json::Value;
use tr_codec::metainfo::{AnnounceList, MagnetMetainfo};
use tr_codec::url::Url;
use tr_codec::{CodecError, InfoHash};

use crate::disk::{ConfinedDir, lock::write_state_atomic};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::session::init::read_optional;
use crate::torrent::state::TorrentEntry;
use crate::torrent::{TorrentId, TorrentState};

use super::{MAX_METAINFO_BYTES, TorrentCommands, invalid};

#[derive(Default)]
pub(super) struct TrackerEdits {
    add: Vec<String>,
    remove: Vec<u32>,
    replace: Vec<(u32, String)>,
    list: Option<AnnounceList>,
    incremental: bool,
}

impl TrackerEdits {
    pub(super) fn parse(args: &Value) -> Result<Self, EngineError> {
        let array = |key| -> Result<&[Value], EngineError> {
            args.get(key).map_or(Ok(&[]), |value| {
                value
                    .as_array()
                    .map(Vec::as_slice)
                    .ok_or_else(|| invalid(format!("invalid {key}")))
            })
        };
        let add = array("tracker_add")?
            .iter()
            .map(tracker_url)
            .collect::<Result<_, _>>()?;
        let remove = array("tracker_remove")?
            .iter()
            .map(tracker_id)
            .collect::<Result<_, _>>()?;
        let mut replace = Vec::new();
        for pair in array("tracker_replace")?.chunks(2) {
            let [id, url] = pair else {
                return Err(invalid("invalid tracker_replace"));
            };
            replace.push((tracker_id(id)?, tracker_url(url)?));
        }
        let list = args
            .get("tracker_list")
            .map(|value| {
                let text = value
                    .as_str()
                    .ok_or_else(|| invalid("invalid tracker_list"))?;
                let mut list = AnnounceList::new();
                let mut tier = 0u32;
                let mut next_tier = false;
                for line in text.lines().map(str::trim) {
                    if line.is_empty() {
                        next_tier = !list.is_empty();
                        continue;
                    }
                    if next_tier {
                        tier = tier.saturating_add(1);
                        next_tier = false;
                    }
                    if !list.add(line, tier) && Url::parse_tracker(line).is_err() {
                        return Err(invalid("invalid tracker_list URL"));
                    }
                }
                Ok(list)
            })
            .transpose()?;
        let incremental = ["tracker_add", "tracker_remove", "tracker_replace"]
            .iter()
            .any(|key| args.get(*key).is_some());
        Ok(Self {
            add,
            remove,
            replace,
            list,
            incremental,
        })
    }

    fn apply(&self, original: &AnnounceList) -> AnnounceList {
        if let Some(list) = &self.list {
            return list.clone();
        }
        let mut list = original.clone();
        for url in &self.add {
            list.add(url, list.next_tier());
        }
        let mut updated = AnnounceList::new();
        for original in list.entries() {
            if self.remove.contains(&original.id) {
                continue;
            }
            let mut entry = original.clone();
            if let Some((_, url)) = self.replace.iter().rev().find(|(id, _)| *id == entry.id)
                && !list
                    .entries()
                    .iter()
                    .any(|prior| prior.id != entry.id && prior.announce == *url)
            {
                let mut replacement = AnnounceList::new();
                replacement.add(url, entry.tier);
                if let Some(replaced) = replacement.entries().first() {
                    entry.announce.clone_from(&replaced.announce);
                    entry.scrape.clone_from(&replaced.scrape);
                }
            }
            updated.push(entry);
        }
        updated
    }
}

fn tracker_id(value: &Value) -> Result<u32, EngineError> {
    value
        .as_u64()
        .and_then(|id| u32::try_from(id).ok())
        .ok_or_else(|| invalid("invalid tracker id"))
}

fn tracker_url(value: &Value) -> Result<String, EngineError> {
    let text = value
        .as_str()
        .ok_or_else(|| invalid("invalid tracker URL"))?;
    Url::parse_tracker(text).map_err(|_| invalid("invalid tracker URL"))?;
    Ok(text.to_owned())
}

pub(super) struct TrackerWrite {
    id: TorrentId,
    hash: InfoHash,
    list: AnnounceList,
    target: TrackerTarget,
}

enum TrackerTarget {
    Metainfo { offset: usize, length: usize },
    Magnet(MagnetMetainfo),
}

impl TrackerWrite {
    pub(super) fn prepare(
        edits: &TrackerEdits,
        entry: &TorrentEntry,
        magnet: Option<&MagnetMetainfo>,
    ) -> Result<Option<Self>, EngineError> {
        let (current, target) = if let Some(meta) = &entry.torrent.metainfo {
            (
                &meta.announce_list,
                TrackerTarget::Metainfo {
                    offset: meta.info_dict_offset,
                    length: meta.info_dict_size,
                },
            )
        } else {
            let Some(magnet) = magnet else {
                return Ok(None);
            };
            (&magnet.announce_list, TrackerTarget::Magnet(magnet.clone()))
        };
        let list = edits.apply(current);
        if list == *current {
            if edits.incremental && edits.list.is_none() {
                return Err(invalid("error setting announce list"));
            }
            return Ok(None);
        }
        Ok(Some(Self {
            id: entry.torrent.id,
            hash: entry.torrent.info_hash,
            list,
            target,
        }))
    }

    pub(super) fn persist(
        mut self,
        dir: &ConfinedDir,
        profile: PrivacyProfile,
    ) -> Result<Self, EngineError> {
        let hash = self.hash.to_hex();
        let (filename, payload) = match &mut self.target {
            TrackerTarget::Metainfo { offset, length } => {
                let filename = format!("{hash}.torrent");
                let original = read_optional(dir, &filename, profile, MAX_METAINFO_BYTES)?
                    .ok_or_else(|| invalid("stored metainfo is missing"))?;
                let encoded = encode_tracker_list(&original, *offset, *length, &self.list)?;
                let reparsed = tr_codec::metainfo::parse_torrent(&encoded)?;
                if reparsed.info_hash != Some(self.hash) {
                    return Err(invalid("tracker update changed the info hash"));
                }
                *offset = reparsed.info_dict_offset;
                *length = reparsed.info_dict_size;
                (filename, encoded)
            }
            TrackerTarget::Magnet(magnet) => {
                magnet.announce_list.clone_from(&self.list);
                let uri = magnet
                    .to_magnet()
                    .ok_or_else(|| invalid("missing magnet info hash"))?;
                (format!("{hash}.magnet"), uri.into_bytes())
            }
        };
        if payload.len() > MAX_METAINFO_BYTES {
            return Err(CodecError::TooLarge {
                max: MAX_METAINFO_BYTES,
            }
            .into());
        }
        write_state_atomic(dir, &filename, &payload, false)?;
        Ok(self)
    }

    pub(super) fn apply(self, commands: &mut TorrentCommands<'_>) -> Option<TorrentId> {
        let entry = commands.state.torrents.torrents.get_mut(&self.id)?;
        match self.target {
            TrackerTarget::Metainfo { offset, length } => {
                if let Some(meta) = &mut entry.torrent.metainfo {
                    meta.info_dict_offset = offset;
                    meta.info_dict_size = length;
                    meta.announce_list.clone_from(&self.list);
                }
            }
            TrackerTarget::Magnet(magnet) => {
                commands.state.magnets.insert(self.hash, magnet);
            }
        }
        let now = commands.seams.clock.now_unix();
        entry.mark_edited(now);
        let announcer = &mut commands.discovery.announcer;
        announcer.register(self.hash, &self.list, now);
        if entry.torrent.state == TorrentState::Running {
            announcer.queue_event(self.hash, super::AnnounceEvent::Started, now);
        }
        Some(self.id)
    }
}

fn encode_tracker_list(
    original: &[u8],
    offset: usize,
    length: usize,
    trackers: &AnnounceList,
) -> Result<Vec<u8>, EngineError> {
    let BencValue::Dict(mut top) = decode(original, 512)? else {
        return Err(invalid("missing metainfo dictionary"));
    };
    let info = original
        .get(offset..offset.saturating_add(length))
        .ok_or_else(|| invalid("invalid info dictionary bounds"))?;
    top.remove(b"announce".as_slice());
    top.remove(b"announce-list".as_slice());
    if let Some(first) = trackers.entries().first() {
        top.insert(b"announce".to_vec(), benc_string(&first.announce));
        let mut tiers: BTreeMap<u32, Vec<BencValue>> = BTreeMap::new();
        for tracker in trackers.entries() {
            tiers
                .entry(tracker.tier)
                .or_default()
                .push(benc_string(&tracker.announce));
        }
        top.insert(
            b"announce-list".to_vec(),
            BencValue::List(tiers.into_values().map(BencValue::List).collect()),
        );
    }
    let mut result = vec![b'd'];
    for (key, value) in top {
        let raw_info = key == b"info";
        encode_into(&BencValue::Bytes(key), &mut result);
        if raw_info {
            result.extend_from_slice(info);
        } else {
            encode_into(&value, &mut result);
        }
    }
    result.push(b'e');
    Ok(result)
}

fn benc_string(value: &str) -> BencValue {
    BencValue::Bytes(value.as_bytes().to_vec())
}
