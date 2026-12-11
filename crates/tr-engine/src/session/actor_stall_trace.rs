//! DEBUG ONLY (branch debug/stall-trace, never merged): a 5 s INFO summary of the download pipeline.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

use super::SessionActor;

pub(crate) const SKIP_NAMES: [&str; 12] = [
    "pool", "entry", "active", "choked", "nometa", "done", "havenone", "pendfull", "take0",
    "nocand", "noreq", "sent",
];
pub(crate) static SKIPS: [AtomicU64; 12] = [const { AtomicU64::new(0) }; 12];
pub(crate) static SENT_REQS: AtomicU64 = AtomicU64::new(0);
static UPLOAD_SUBMITS: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
static UPLOAD_MAX_MS: AtomicU64 = AtomicU64::new(0);
static UPLOAD_DONE: AtomicU64 = AtomicU64::new(0);
static LAST: AtomicU64 = AtomicU64::new(0);
/// Upload read-queue depth when the latest batch was submitted.
pub(crate) static UPQ_AT_SUBMIT: AtomicU64 = AtomicU64::new(0);

pub(crate) fn skip(i: usize) {
    if let Some(c) = SKIPS.get(i) {
        c.fetch_add(1, Relaxed);
    }
}

pub(crate) fn upload_submitted() {
    if let Ok(mut v) = UPLOAD_SUBMITS.lock() {
        v.push(Instant::now());
    }
}

pub(crate) fn upload_finished() {
    if let Ok(mut v) = UPLOAD_SUBMITS.lock()
        && !v.is_empty()
    {
        let ms = v.remove(0).elapsed().as_millis() as u64;
        UPLOAD_MAX_MS.fetch_max(ms, Relaxed);
        UPLOAD_DONE.fetch_add(1, Relaxed);
    }
}

fn oldest_upload_ms() -> u64 {
    UPLOAD_SUBMITS
        .lock()
        .ok()
        .and_then(|v| v.first().map(|t| t.elapsed().as_millis() as u64))
        .unwrap_or(0)
}

impl SessionActor {
    pub(in crate::session::actor) fn stall_trace(&mut self, ms: u64) {
        let last = LAST.load(Relaxed);
        if ms.saturating_sub(last) < 5_000 {
            return;
        }
        LAST.store(ms, Relaxed);
        let skips: Vec<String> = SKIPS
            .iter()
            .zip(SKIP_NAMES)
            .map(|(c, n)| (c.swap(0, Relaxed), n))
            .filter(|(v, _)| *v != 0)
            .map(|(v, n)| format!("{n}={v}"))
            .collect();
        let w = &self.work;
        log::info!(
            "STALLTRACE global pool={}/{} throttled={} cache_blocks={} upq={} up_active={} up_oldest_ms={} up_done={} up_max_ms={} wire_disk_active={} pending_pieces={} sent_reqs={} refill[{}]",
            self.inbox.state.blocks.used_bytes(),
            self.wire_pool_ceiling(),
            w.pool_throttled,
            self.inbox.state.cache.cached_blocks(),
            w.upload_queue.len(),
            w.upload_active,
            oldest_upload_ms(),
            UPLOAD_DONE.swap(0, Relaxed),
            UPLOAD_MAX_MS.swap(0, Relaxed),
            w.wire_disk_active,
            w.pending_pieces.values().map(Vec::len).sum::<usize>(),
            SENT_REQS.swap(0, Relaxed),
            skips.join(" "),
        );
        let book = &self.network.book;
        for (&id, entry) in &self.inbox.state.torrents.torrents {
            let peers = book.torrent_peers(id);
            let done = entry.torrent.completed_blocks.count()
                >= entry.torrent.blocks.block_count() as usize;
            if peers.is_empty() || done {
                continue;
            }
            let (mut choked, mut interested, mut fext, mut pend, mut pend_choked) = (0, 0, 0, 0, 0);
            let (mut zero_pend_unchoked, mut bytes) = (0, 0u64);
            let mut top: Vec<(usize, bool, bool, usize)> = Vec::new();
            for &p in peers {
                let Some(a) = book.get(p) else { continue };
                let n = a.pieces.pending();
                pend += n;
                bytes += a.bytes_to_client;
                choked += usize::from(a.wire.remote_choking);
                interested += usize::from(a.wire.local_interested);
                fext += usize::from(a.wire.remote_flags.fext);
                if a.wire.remote_choking && n > 0 {
                    pend_choked += 1;
                }
                if !a.wire.remote_choking && n == 0 {
                    zero_pend_unchoked += 1;
                }
                top.push((n, a.wire.remote_choking, a.wire.remote_flags.fext, a.wire.remote_request_limit));
            }
            top.sort_by(|a, b| b.0.cmp(&a.0));
            top.truncate(6);
            log::info!(
                "STALLTRACE torrent={} peers={} choked_us={} interested={} fext={} pending={} pend_while_choked={} unchoked_zero_pend={} bytes_in_total={} completed_blocks={} checked_pieces={} top(pend,choked,fext,limit)={:?}",
                id.0,
                peers.len(),
                choked,
                interested,
                fext,
                pend,
                pend_choked,
                zero_pend_unchoked,
                bytes,
                entry.torrent.completed_blocks.count(),
                entry.torrent.checked_pieces.count(),
                top,
            );
        }
    }
}
