//! Startup-state helpers: resume-preservation counters, added-hook outcomes, bandwidth saves.

use std::io;

use tokio::sync::oneshot::error::TryRecvError;
use tr_codec::InfoHash;

use super::StartupState;
use crate::disk::{ConfinedDir, lock::write_state_atomic};
use crate::error::EngineError;
use crate::seams::HookOutcome;
use crate::session::on_io::HookOutcomeRx;

const MAX_PENDING_HOOKS: usize = 64;

/// Plain counters and receivers the reactor drains into telemetry (zero atomics).
#[derive(Default)]
pub struct StartupTelemetry {
    enters: u64,
    clears: u64,
    skips: u64,
    hooks: Vec<HookOutcomeRx>,
}

impl StartupTelemetry {
    /// Counts an enter only when the hash was newly inserted into `preserve_resume`.
    pub fn entered(&mut self, newly_inserted: bool) -> bool {
        self.enters = self.enters.saturating_add(u64::from(newly_inserted));
        newly_inserted
    }

    /// Counts a clear only when the hash was actually removed from `preserve_resume`.
    pub fn cleared(&mut self, removed: bool) -> bool {
        self.clears = self.clears.saturating_add(u64::from(removed));
        removed
    }

    /// Counts a skipped resume overwrite; returns `skip` so it can sit in a condition.
    pub fn skipped(&mut self, skip: bool) -> bool {
        self.skips = self.skips.saturating_add(u64::from(skip));
        skip
    }

    /// Returns and zeroes `(enters, clears, skips)`.
    pub fn take_preserve(&mut self) -> (u64, u64, u64) {
        let out = (self.enters, self.clears, self.skips);
        (self.enters, self.clears, self.skips) = (0, 0, 0);
        out
    }

    /// Keeps the receiver of a hook started outside the reactor loop until it finishes.
    pub fn watch_hook(&mut self, rx: HookOutcomeRx) {
        if self.hooks.len() < MAX_PENDING_HOOKS {
            self.hooks.push(rx);
        }
    }

    /// Removes and returns the outcomes of hooks that have finished.
    pub fn poll_hooks(&mut self) -> Vec<HookOutcome> {
        let mut done = Vec::new();
        self.hooks.retain_mut(|rx| match rx.try_recv() {
            Ok(out) => {
                done.push(out);
                false
            }
            Err(TryRecvError::Empty) => true,
            Err(TryRecvError::Closed) => false,
        });
        done
    }
}

impl StartupState {
    /// Marks a resume file as preserved; counts one enter per new preservation.
    pub fn enter_preserve_resume(&mut self, hash: InfoHash) -> bool {
        self.tel.entered(self.preserve_resume.insert(hash))
    }

    /// Data was found for `hash`: an unreadable resume stays preserved (counted as a skip),
    /// otherwise the preservation is released. Returns whether it was released.
    pub fn data_found_clears_preserve(&mut self, hash: &InfoHash) -> bool {
        if self.unreadable_resume.contains(hash) {
            self.tel.skipped(self.preserve_resume.contains(hash));
            return false;
        }
        self.clear_preserve_resume(hash)
    }

    /// Releases a preserved resume file; counts one clear per actual release.
    pub fn clear_preserve_resume(&mut self, hash: &InfoHash) -> bool {
        self.tel.cleared(self.preserve_resume.remove(hash))
    }
}

pub(crate) fn save_bandwidth_groups(
    config: &ConfinedDir,
    bytes: &[u8],
    backup_needed: &mut bool,
) -> Result<(), EngineError> {
    if *backup_needed {
        match config.rename_within("bandwidth-groups.json", "bandwidth-groups.json.bak") {
            Ok(()) => {}
            Err(EngineError::Io(err)) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        *backup_needed = false;
    }
    write_state_atomic(config, "bandwidth-groups.json", bytes, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_count_only_real_transitions() {
        let mut t = StartupTelemetry::default();
        let mut set = std::collections::BTreeSet::new();
        let h = InfoHash::from_bytes([1; 20]);
        assert!(t.entered(set.insert(h)));
        assert!(!t.entered(set.insert(h)));
        assert!(t.cleared(set.remove(&h)));
        assert!(!t.cleared(set.remove(&h)));
        assert!(t.skipped(true) && !t.skipped(false));
        assert_eq!(t.take_preserve(), (1, 1, 1));
        assert_eq!(t.take_preserve(), (0, 0, 0));
    }

    #[test]
    fn hook_receivers_report_once_finished() {
        let mut t = StartupTelemetry::default();
        let (tx, rx) = tokio::sync::oneshot::channel();
        t.watch_hook(rx);
        assert!(t.poll_hooks().is_empty());
        let out = HookOutcome {
            ran: true,
            ..HookOutcome::default()
        };
        assert!(tx.send(out).is_ok());
        assert_eq!(t.poll_hooks(), vec![out]);
        assert!(t.poll_hooks().is_empty());
    }
}
