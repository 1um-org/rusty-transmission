//! Log-safe tracker identifiers and hourly suppression of tracker failure warnings.

use tr_codec::url::{Url, tracker_log_name};

use super::Announcer;

const WARN_SUPPRESS_WINDOW: i64 = 3600;
const MAX_WARN_GROUPS: usize = 1024;
const MAX_WARN_REASON_BYTES: usize = 160;

#[derive(Default)]
pub(super) struct WarnGroupState {
    window_start: i64,
    suppressed: u64,
}

fn tracker_group_key(url: &str) -> u32 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let canonical = match Url::parse_endpoint(url) {
        Ok(p) if !p.host.is_empty() && !p.authority.contains('@') => {
            format!("{}://{}:{}", p.scheme, p.host.to_ascii_lowercase(), p.port)
        }
        _ => tracker_log_name(url).to_ascii_lowercase(),
    };
    let mut hash = OFFSET_BASIS;
    for byte in canonical.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    ((hash >> 32) ^ hash) as u32
}

/// Deterministic log-safe identifier for a tracker endpoint (`tracker-<hex8>`), hashing only
/// canonical `scheme+host+port` so raw hostnames and passkeys never appear in WARN logs.
pub fn tracker_group_id(url: &str) -> String {
    format!("tracker-{:08x}", tracker_group_key(url))
}

fn bound_warn_reason(reason: &str) -> String {
    if reason.contains("://") {
        return "tracker request failed".into();
    }
    let clean: String = reason.chars().filter(|ch| !ch.is_control()).collect();
    let trimmed = clean.trim();
    if trimmed.is_empty() {
        return "unknown".into();
    }
    if trimmed.len() <= MAX_WARN_REASON_BYTES {
        return trimmed.to_owned();
    }
    let end = trimmed
        .char_indices()
        .take_while(|(idx, ch)| idx.saturating_add(ch.len_utf8()) <= MAX_WARN_REASON_BYTES)
        .last()
        .map_or(0, |(idx, ch)| idx.saturating_add(ch.len_utf8()));
    trimmed.get(..end).unwrap_or("unknown").to_owned()
}

impl Announcer {
    pub fn warn_suppressed_count(&self, url: &str) -> u64 {
        self.warn_groups
            .get(&tracker_group_key(url))
            .map_or(0, |s| s.suppressed)
    }

    pub(in crate::discovery) fn record_tracker_warn(
        &mut self,
        url: &str,
        phase: &str,
        reason: &str,
        now_mono: i64,
    ) -> Option<String> {
        let key = tracker_group_key(url);
        let group = format!("tracker-{key:08x}");
        let safe_reason = bound_warn_reason(reason);
        if let Some(state) = self.warn_groups.get_mut(&key) {
            if now_mono < state.window_start.saturating_add(WARN_SUPPRESS_WINDOW) {
                state.suppressed = state.suppressed.saturating_add(1);
                return None;
            }
            let prev_suppressed = state.suppressed;
            state.window_start = now_mono;
            state.suppressed = 0;
            return Some(if prev_suppressed > 0 {
                format!(
                    "Tracker {phase} failed [{group}]: {safe_reason} (suppressed={prev_suppressed})"
                )
            } else {
                format!("Tracker {phase} failed [{group}]: {safe_reason}")
            });
        }
        if self.warn_groups.len() >= MAX_WARN_GROUPS {
            self.warn_groups.retain(|_, s| {
                now_mono < s.window_start.saturating_add(WARN_SUPPRESS_WINDOW) || s.suppressed > 0
            });
            if self.warn_groups.len() >= MAX_WARN_GROUPS
                && let Some(oldest) = self
                    .warn_groups
                    .iter()
                    .min_by_key(|(_, s)| s.window_start)
                    .map(|(&k, _)| k)
            {
                self.warn_groups.remove(&oldest);
            }
        }
        self.warn_groups.insert(
            key,
            WarnGroupState {
                window_start: now_mono,
                suppressed: 0,
            },
        );
        Some(format!("Tracker {phase} failed [{group}]: {safe_reason}"))
    }
}
