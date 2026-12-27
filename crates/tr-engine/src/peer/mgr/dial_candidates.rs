use super::*;

impl PeerManager {
    pub fn next_dial_candidates(
        &mut self,
        now_sec: i64,
        max_dials: usize,
        min_retry_sec: i64,
        bl: &Blocklist,
    ) -> Vec<(TorrentId, PeerAddr, u32)> {
        self.next_dial_candidates_excluding(now_sec, max_dials, min_retry_sec, bl, |_, _| false)
    }

    pub fn next_dial_candidates_excluding(
        &mut self,
        now_sec: i64,
        max_dials: usize,
        min_retry_sec: i64,
        bl: &Blocklist,
        mut exclude: impl FnMut(TorrentId, SocketAddr) -> bool,
    ) -> Vec<(TorrentId, PeerAddr, u32)> {
        self.last_now_sec = Some(now_sec);
        let cap = (self.global_limit * INBOUND_RESERVE_PCT) / 100;
        let budget = max_dials.min(cap.saturating_sub(self.by_conn.len()));
        if budget == 0 || self.need_peers.is_empty() {
            return Vec::new();
        }
        let (scan, policy, mut scored) = (
            budget.saturating_mul(8).max(16),
            self.family_policy,
            Vec::new(),
        );
        let sw_start = self.swarm_cursor;
        let mut sw_last = sw_start;
        for &tor in rotated_set(&self.need_peers, sw_start).take(MAX_SWARMS_PER_PULSE) {
            sw_last = Some(tor);
            let Some(s) = self.swarms.get_mut(&tor) else {
                continue;
            };
            if !s.is_running || s.connected.len() >= s.peer_limit {
                continue;
            }
            s.short_session_backoff
                .retain(|_, &mut (hits, ref mut until)| {
                    let target = *until.get_or_insert_with(|| {
                        now_sec.saturating_add(short_session_backoff_sec(hits))
                    });
                    now_sec.saturating_sub(target) <= SHORT_SESSION_BACKOFF_STALE_SEC
                });
            let (mut last, mut found) = (None, 0usize);
            for (&a, c) in rotated(&s.candidates, s.dial_cursor) {
                last = Some(a);
                let retry = dial_retry_sec(min_retry_sec, c.fail_count, c.timed_out);
                let cooled = s
                    .seed_cooldowns
                    .get(&a)
                    .is_some_and(|cd| now_sec < cd.until);
                let short_cooled = s
                    .short_session_backoff
                    .get(&a)
                    .and_then(|&(_, u)| u)
                    .is_some_and(|u| now_sec < u);
                let due =
                    c.last_attempt_sec == 0 || now_sec.saturating_sub(c.last_attempt_sec) >= retry;
                let ok = !c.banned
                    && !cooled
                    && !short_cooled
                    && due
                    && !exclude(tor, a)
                    && addr_ok(c.addr, policy, bl);
                if ok && !has_ip(s, a.ip()) {
                    scored.push((c.last_attempt_sec, Reverse(c.priority), tor, c.addr));
                    found += 1;
                    if found >= scan {
                        break;
                    }
                }
            }
            s.dial_cursor = last;
        }
        self.swarm_cursor = sw_last;
        scored.sort_unstable();
        let (mut picked, mut used, mut per_ip) =
            (Vec::with_capacity(budget), BTreeMap::new(), BTreeMap::new());
        for (_, Reverse(pri), tor, addr) in scored {
            if picked.len() >= budget {
                break;
            }
            let (sock, ip) = (addr.socket_addr(), addr.socket_addr().ip());
            if per_ip.get(&ip).copied().unwrap_or(0) >= MAX_DIALS_PER_IP {
                continue;
            }
            let count = used.entry(tor).or_insert(0usize);
            if let Some(s) = self.swarms.get_mut(&tor)
                && s.connected.len() + *count < s.peer_limit
            {
                let seed_active = s
                    .seed_cooldowns
                    .get(&sock)
                    .is_some_and(|cd| !cd.stale(now_sec));
                let short_active = s.short_session_backoff.contains_key(&sock);
                if let Some(c) = s.candidates.get_mut(&sock) {
                    let reason = if seed_active {
                        RedialReason::RedundantSeedRetry
                    } else if short_active {
                        RedialReason::ShortSessionBackoff
                    } else if c.last_attempt_sec != 0 || c.fail_count > 0 || c.timed_out {
                        RedialReason::DialRetry
                    } else {
                        RedialReason::Fresh
                    };
                    self.tele.record_redial(reason);
                    c.prev_attempt_sec = c.last_attempt_sec;
                    c.last_attempt_sec = now_sec;
                    c.last_redial = Some((now_sec, reason));
                }
                if s.seed_cooldowns
                    .get(&sock)
                    .is_some_and(|cd| cd.stale(now_sec))
                {
                    s.seed_cooldowns.remove(&sock);
                } else if let Some(cd) = s.seed_cooldowns.get_mut(&sock) {
                    self.tele.note_retry_after_redundant_seed(cd.retry(now_sec));
                }
                *count += 1;
                *per_ip.entry(ip).or_insert(0usize) += 1;
                picked.push((tor, addr, pri));
            }
        }
        picked
    }
}
