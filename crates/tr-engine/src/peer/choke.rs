//! 10s rechoke pulse, 4-pass/50s optimistic unchoke rotation, and seed choking (`peer-mgr.cc`).

use std::cmp::Ordering;
use std::time::Duration;

use tr_codec::crypto::Xoshiro256;

use crate::peer::PeerConnectionId;

pub const BANDWIDTH_TIMER_PERIOD: Duration = Duration::from_millis(500);
pub const RECHOKE_PERIOD: Duration = Duration::from_secs(10);
pub const RECHOKE_SOON_DELAY: Duration = Duration::from_millis(100);
pub const PEER_INFO_PERIOD: Duration = Duration::from_secs(60);
pub const OPTIMISTIC_UNCHOKE_MULTIPLIER: u8 = 4;
pub const DEFAULT_UPLOAD_SLOTS_PER_TORRENT: usize = 14;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChokePeerInput {
    pub id: PeerConnectionId,
    pub rate: u64,
    pub is_interested: bool,
    pub was_choked: bool,
    pub is_upload_only: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RechokeConfig {
    pub upload_slots: usize,
    pub client_can_upload: bool,
    pub is_maxed_out: bool,
}

impl Default for RechokeConfig {
    fn default() -> Self {
        Self {
            upload_slots: DEFAULT_UPLOAD_SLOTS_PER_TORRENT,
            client_can_upload: true,
            is_maxed_out: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChokeDecision {
    pub peer: PeerConnectionId,
    pub choke: bool,
    pub optimistic: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChokeData {
    id: PeerConnectionId,
    rate: u64,
    salt: u8,
    is_interested: bool,
    was_choked: bool,
    is_choked: bool,
}

impl ChokeData {
    fn compare(&self, other: &Self) -> Ordering {
        other
            .rate
            .cmp(&self.rate)
            .then_with(|| self.was_choked.cmp(&other.was_choked))
            .then_with(|| self.salt.cmp(&other.salt))
    }
}

#[derive(Debug, Clone)]
pub struct ChokeScheduler {
    optimistic: Option<PeerConnectionId>,
    scaler: u8,
    rng: Xoshiro256,
    last_rechoke_ms: Option<i64>,
    rechoke_soon_ms: Option<i64>,
}

impl ChokeScheduler {
    pub fn new(seed: u64) -> Self {
        Self {
            optimistic: None,
            scaler: 0,
            rng: Xoshiro256::from_seed(seed),
            last_rechoke_ms: None,
            rechoke_soon_ms: None,
        }
    }

    pub const fn optimistic_peer(&self) -> Option<PeerConnectionId> {
        self.optimistic
    }

    pub const fn optimistic_passes_remaining(&self) -> u8 {
        self.scaler
    }

    pub fn on_peer_disconnected(&mut self, id: PeerConnectionId) {
        if self.optimistic == Some(id) {
            self.optimistic = None;
            self.scaler = 0;
        }
    }

    pub fn schedule_soon(&mut self, now_ms: i64) {
        let soon = now_ms.saturating_add(RECHOKE_SOON_DELAY.as_millis() as i64);
        self.rechoke_soon_ms = Some(self.rechoke_soon_ms.map_or(soon, |cur| cur.min(soon)));
    }

    pub fn is_due(&self, now_ms: i64) -> bool {
        let period_due = self
            .last_rechoke_ms
            .is_none_or(|last| now_ms.saturating_sub(last) >= RECHOKE_PERIOD.as_millis() as i64);
        let soon_due = self.rechoke_soon_ms.is_some_and(|at| now_ms >= at);
        period_due || soon_due
    }

    /// Runs `rechokeUploads`: chokes seeds/upload-only peers, keeps optimistic immune for 4 passes, rotates on pass 5 (~50s).
    pub fn rechoke_uploads(
        &mut self,
        peers: &[ChokePeerInput],
        cfg: RechokeConfig,
        now_ms: i64,
    ) -> Vec<ChokeDecision> {
        self.last_rechoke_ms = Some(now_ms);
        self.rechoke_soon_ms = None;

        if self.scaler > 0 {
            self.scaler -= 1;
        } else {
            self.optimistic = None;
        }
        if let Some(opt) = self.optimistic
            && !peers
                .iter()
                .any(|p| p.id == opt && !p.is_upload_only && cfg.client_can_upload)
        {
            self.optimistic = None;
            self.scaler = 0;
        }

        let mut decisions = Vec::with_capacity(peers.len());
        let mut choked = Vec::with_capacity(peers.len());

        for peer in peers {
            if peer.is_upload_only || !cfg.client_can_upload {
                decisions.push(ChokeDecision {
                    peer: peer.id,
                    choke: true,
                    optimistic: false,
                });
            } else if Some(peer.id) == self.optimistic {
                decisions.push(ChokeDecision {
                    peer: peer.id,
                    choke: false,
                    optimistic: true,
                });
            } else {
                choked.push(ChokeData {
                    id: peer.id,
                    rate: peer.rate,
                    salt: self.rng.next_u64() as u8,
                    is_interested: peer.is_interested,
                    was_choked: peer.was_choked,
                    is_choked: true,
                });
            }
        }

        choked.sort_unstable_by(ChokeData::compare);

        let mut checked = 0usize;
        let mut unchoked_interested = 0usize;
        for item in &mut choked {
            if unchoked_interested >= cfg.upload_slots {
                break;
            }
            item.is_choked = if cfg.is_maxed_out {
                item.was_choked
            } else {
                false
            };
            checked += 1;
            if item.is_interested {
                unchoked_interested += 1;
            }
        }

        if self.optimistic.is_none() && !cfg.is_maxed_out && checked < choked.len() {
            let pool: Vec<usize> = choked
                .iter()
                .enumerate()
                .skip(checked)
                .filter_map(|(idx, c)| c.is_interested.then_some(idx))
                .collect();
            if !pool.is_empty() {
                let pick_pos = (self.rng.next_u64() as usize) % pool.len();
                if let Some(&idx) = pool.get(pick_pos)
                    && let Some(chosen) = choked.get_mut(idx)
                {
                    chosen.is_choked = false;
                    self.optimistic = Some(chosen.id);
                    self.scaler = OPTIMISTIC_UNCHOKE_MULTIPLIER;
                }
            }
        }

        for item in choked {
            decisions.push(ChokeDecision {
                peer: item.id,
                choke: item.is_choked,
                optimistic: Some(item.id) == self.optimistic,
            });
        }
        decisions
    }
}

/// Computes peer rechoke rate (`peer-mgr.cc:get_rate`).
pub const fn choke_rate(is_done: bool, is_private: bool, down_bps: u64, up_bps: u64) -> u64 {
    if is_done {
        up_bps
    } else if is_private {
        down_bps.saturating_add(up_bps)
    } else {
        down_bps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peer(id: u64) -> ChokePeerInput {
        ChokePeerInput {
            id: PeerConnectionId(id),
            rate: id,
            is_interested: true,
            was_choked: true,
            is_upload_only: false,
        }
    }

    #[test]
    fn per_torrent_schedulers_are_independent() {
        let cfg = RechokeConfig {
            upload_slots: 1,
            ..RechokeConfig::default()
        };
        let peers = [peer(1), peer(2), peer(3)];
        let mut a = ChokeScheduler::new(1);
        let mut b = ChokeScheduler::new(2);
        let da = a.rechoke_uploads(&peers, cfg, 0);
        assert_eq!(da.iter().filter(|d| !d.choke).count(), 2);
        assert!(b.optimistic_peer().is_none());
        let opt = a.optimistic_peer();
        if let Some(id) = opt {
            a.on_peer_disconnected(id);
        }
        assert!(a.optimistic_peer().is_none());
        assert!(b.is_due(0));
        let _ = b.rechoke_uploads(&peers, cfg, 0);
        assert!(!b.is_due(1));
    }
}
