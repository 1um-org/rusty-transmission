use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebseedKind {
    Bep17GetRight,
    Bep19GetRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebseedTicket(u64);

impl WebseedTicket {
    pub async fn fetch(
        self,
        source: &mut impl WebseedSource,
        request: WebseedRequest<'_>,
    ) -> (Self, Result<Bytes, EngineError>) {
        (self, within_timeout(source.fetch_range(request)).await)
    }
}

/// Reactor-owned admission and retry state for one webseed.
pub struct Webseed {
    pub kind: WebseedKind,
    base: AllowedUrl,
    active: BTreeSet<u64>,
    next_ticket: u64,
    failures: usize,
    /// The failure count includes a bad piece, so only a good piece may reset it.
    bad_piece: bool,
    paused_until: Option<Instant>,
    next_idle: Option<Instant>,
}

impl Webseed {
    pub fn new(kind: WebseedKind, url: &str) -> Result<Self, EngineError> {
        Ok(Self {
            kind,
            base: AllowedUrl::parse(url.trim_ascii())?,
            active: BTreeSet::new(),
            next_ticket: 0,
            failures: 0,
            bad_piece: false,
            paused_until: None,
            next_idle: None,
        })
    }

    pub fn from_url(url: String) -> Result<Self, EngineError> {
        Self::new(WebseedKind::Bep19GetRight, &url)
    }

    pub fn available(&self, now: Instant) -> usize {
        if self.paused_until.is_some_and(|end| now < end) {
            return 0;
        }
        let max = if self.failures == 0 {
            MAX_CONNECTIONS
        } else {
            1
        };
        max.saturating_sub(self.active.len())
    }

    /// Admission precedes dispatch. Reap every ticket through finish or cancel.
    pub fn try_start(&mut self, now: Instant) -> Option<WebseedTicket> {
        if self.available(now) == 0 {
            return None;
        }
        while !self.active.insert(self.next_ticket) {
            self.next_ticket = self.next_ticket.wrapping_add(1);
        }
        let ticket = WebseedTicket(self.next_ticket);
        self.next_ticket = self.next_ticket.wrapping_add(1);
        Some(ticket)
    }

    pub fn finish(&mut self, ticket: WebseedTicket, success: bool, now: Instant) -> bool {
        self.finish_outcome(ticket, success, false, now)
    }

    pub(crate) fn finish_with_error(
        &mut self,
        ticket: WebseedTicket,
        error: Option<&EngineError>,
        now: Instant,
    ) -> (bool, Option<WebseedErrorReason>) {
        match error {
            None => (self.finish_outcome(ticket, true, false, now), None),
            Some(err) => {
                let (reason, fatal) = classify_error(err);
                let ok = self.finish_outcome(ticket, false, fatal, now);
                (ok, ok.then_some(reason))
            }
        }
    }

    fn finish_outcome(
        &mut self,
        ticket: WebseedTicket,
        success: bool,
        fatal: bool,
        now: Instant,
    ) -> bool {
        if !self.cancel(ticket) {
            return false;
        }
        if !success {
            if fatal {
                self.failed_severe(now);
            } else {
                self.failed(now);
            }
        } else if !self.bad_piece && self.paused_until.is_none_or(|end| now >= end) {
            self.failures = 0;
        }
        true
    }

    fn failed(&mut self, now: Instant) {
        self.failures = self.failures.saturating_add(1);
        self.apply_backoff(now);
    }

    fn failed_severe(&mut self, now: Instant) {
        self.failures = self.failures.saturating_add(1).max(3);
        self.apply_backoff(now);
    }

    fn apply_backoff(&mut self, now: Instant) {
        let secs = BACKOFF_SECS
            .get(self.failures.saturating_sub(1))
            .copied()
            .unwrap_or(300);
        let until = now.checked_add(Duration::from_secs(secs));
        self.paused_until = self.paused_until.max(until);
    }

    /// Applies the hash result of a piece this seed supplied alone.
    pub(crate) fn piece_checked(&mut self, passed: bool, now: Instant) {
        if !passed {
            self.bad_piece = true;
            self.failed_severe(now);
        } else if self.bad_piece {
            self.bad_piece = false;
            self.failures = 0;
        }
    }

    pub fn cancel(&mut self, ticket: WebseedTicket) -> bool {
        self.active.remove(&ticket.0)
    }

    pub fn idle_due(&mut self, now: Instant) -> bool {
        if self.next_idle.is_some_and(|next| now < next) {
            return false;
        }
        self.next_idle = now.checked_add(IDLE_INTERVAL);
        true
    }

    pub fn url_for_file(&self, file: &str, multi_file: bool) -> Result<String, EngineError> {
        let base = self.base.as_url();
        let mut url = format!("{}://{}{}", base.scheme, base.authority, base.path);
        if multi_file || base.path.ends_with('/') {
            if !url.ends_with('/') {
                url.push('/');
            }
            for (index, part) in file.split('/').enumerate() {
                if matches!(part, "" | "." | "..") || part.contains(['\\', '\0']) {
                    return Err(invalid("invalid webseed file subpath"));
                }
                if index != 0 {
                    url.push('/');
                }
                url.push_str(&percent_encode(part.as_bytes(), true));
            }
        }
        if !base.query.is_empty() {
            url.push('?');
            url.push_str(&base.query);
        }
        Ok(url)
    }
}
