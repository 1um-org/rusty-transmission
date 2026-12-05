#![allow(clippy::disallowed_types)]

use std::collections::{BTreeMap, VecDeque};
use std::io::{self, Write};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use log::{Level, LevelFilter, Log, Metadata, Record, SetLoggerError};
use tr_codec::tzif::LocalZone;
use tr_codec::url::tracker_log_name;

pub const LOG_CAPACITY: usize = 10_000;
const MAX_REPEAT: u8 = 30;
const REPEAT_NOTICE: &str =
    "Too many messages like this! I won't log this message anymore this session.";
const FULL_REDACT: &str =
    "authorization|cookie|rpc_password|rpc-password|rpc password|password:|password=";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: Level,
    pub target: String,
    pub message: String,
}

struct Queue {
    level: LevelFilter,
    enabled: bool,
    entries: VecDeque<LogEntry>,
    repeat_counts: BTreeMap<(String, u32), u8>,
}

struct Shared {
    zone: LocalZone,
    time_override: Option<SystemTime>,
    queue: Mutex<Queue>,
}

#[derive(Clone)]
pub struct LogRing(Arc<Shared>);

impl LogRing {
    pub fn new(zone: LocalZone, time_override: Option<SystemTime>) -> Self {
        Self(Arc::new(Shared {
            zone,
            time_override,
            queue: Mutex::new(Queue {
                level: LevelFilter::Error,
                enabled: false,
                entries: VecDeque::new(),
                repeat_counts: BTreeMap::new(),
            }),
        }))
    }

    pub fn register(&self) -> Result<(), SetLoggerError> {
        log::set_boxed_logger(Box::new(self.clone()))?;
        log::set_max_level(LevelFilter::Trace);
        Ok(())
    }

    pub fn set_level(&self, level: LevelFilter) {
        self.queue().level = level;
    }

    pub fn set_queue_enabled(&self, enabled: bool) {
        self.queue().enabled = enabled;
    }

    pub fn snapshot(&self) -> Vec<LogEntry> {
        self.queue().entries.iter().cloned().collect()
    }

    pub fn drain(&self) -> Vec<LogEntry> {
        self.queue().entries.drain(..).collect()
    }

    fn queue(&self) -> MutexGuard<'_, Queue> {
        self.0
            .queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn timestamp(&self) -> String {
        let now = self.0.time_override.unwrap_or_else(SystemTime::now);
        let elapsed = now.duration_since(UNIX_EPOCH).map_or_else(
            |e| -(e.duration().as_millis() as i128),
            |d| d.as_millis() as i128,
        );
        let secs = i64::try_from(elapsed.div_euclid(1000)).unwrap_or(if elapsed.is_negative() {
            i64::MIN
        } else {
            i64::MAX
        });
        let subsec = u16::try_from(elapsed.rem_euclid(1000)).unwrap_or(0);
        self.0.zone.format_log_ts(secs, subsec)
    }
}

impl Default for LogRing {
    fn default() -> Self {
        Self::new(LocalZone::utc(), None)
    }
}

impl Log for LogRing {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= self.queue().level
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let entry = LogEntry {
            timestamp: self.timestamp(),
            level: record.level(),
            target: sanitize(record.target()),
            message: sanitize(&record.args().to_string()),
        };
        let mut queue = self.queue();
        if entry.level > queue.level {
            return;
        }
        let mut last_repeat = false;
        if entry.level <= Level::Warn
            && let (Some(file), Some(line)) = (record.file(), record.line())
        {
            let repeats = queue
                .repeat_counts
                .entry((file.to_owned(), line))
                .or_default();
            if *repeats >= MAX_REPEAT {
                return;
            }
            *repeats += 1;
            last_repeat = *repeats == MAX_REPEAT;
        }
        let notice = last_repeat.then(|| LogEntry {
            message: REPEAT_NOTICE.into(),
            ..entry.clone()
        });
        let entries = std::iter::once(entry).chain(notice);
        if queue.enabled {
            for entry in entries {
                if queue.entries.len() == LOG_CAPACITY {
                    queue.entries.pop_front();
                }
                queue.entries.push_back(entry);
            }
        } else {
            drop(queue);
            let mut err = io::stderr().lock();
            for e in entries {
                let _ = writeln!(
                    err,
                    "{} {} {}: {}",
                    e.timestamp, e.level, e.target, e.message
                );
            }
        }
    }

    fn flush(&self) {
        let _ = io::stderr().lock().flush();
    }
}

fn sanitize(input: &str) -> String {
    let mut text = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' => match chars.next() {
                Some('[') => _ = chars.find(|c| matches!(c, '\x40'..='\x7e')),
                Some(']' | 'P' | 'X' | '^' | '_') => skip_control_string(&mut chars),
                Some('\x20'..='\x2f') => _ = chars.find(|c| !matches!(c, '\x20'..='\x2f')),
                _ => {}
            },
            '\u{009b}' => _ = chars.find(|c| matches!(c, '\x40'..='\x7e')),
            '\u{0090}' | '\u{0098}' | '\u{009d}'..='\u{009f}' => skip_control_string(&mut chars),
            ch if !ch.is_control() => text.push(ch),
            _ => {}
        }
    }

    let lower = text.to_ascii_lowercase();
    let hex40 = |t: &str| {
        t.as_bytes()
            .get(..40)
            .is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit))
    };
    if FULL_REDACT.split('|').any(|n| lower.contains(n)) || text.split('{').skip(1).any(hex40) {
        return "[redacted]".into();
    }

    let mut safe = String::with_capacity(text.len());
    let wrap = |c: char| matches!(c, '\'' | '"' | '(' | ')' | ',' | ';' | '[' | ']' | '.');
    let (mut expect_sep, mut redact_next) = (false, false);
    for token in text.split_inclusive(char::is_whitespace) {
        let trimmed = token.trim_end_matches(char::is_whitespace);
        let space = token.strip_prefix(trimmed).unwrap_or("");
        if !trimmed.is_empty() && redact_next {
            safe.push_str("[redacted]");
            safe.push_str(space);
            redact_next = false;
            continue;
        }
        if !trimmed.is_empty() && expect_sep {
            expect_sep = false;
            if trimmed.starts_with(['=', ':']) {
                safe.push_str(trimmed.get(..1).unwrap_or(""));
                if trimmed.len() == 1 {
                    redact_next = true;
                } else {
                    safe.push_str("[redacted]");
                }
                safe.push_str(space);
                continue;
            }
        }
        if let Some((before_scheme, _)) = trimmed.split_once("://") {
            if has_token_secret(before_scheme) {
                safe.push_str("[redacted]");
            } else {
                let core = trimmed.trim_start_matches(wrap);
                let url = core.trim_end_matches(wrap);
                safe.push_str(trimmed.strip_suffix(core).unwrap_or(""));
                safe.push_str(&tracker_log_name(url));
                safe.push_str(core.strip_prefix(url).unwrap_or(""));
            }
            safe.push_str(space);
        } else if has_token_secret(trimmed) {
            if trimmed.ends_with([':', '=']) {
                safe.push_str(trimmed);
                redact_next = true;
            } else {
                safe.push_str("[redacted]");
                expect_sep = true;
            }
            safe.push_str(space);
        } else {
            safe.push_str(token);
        }
    }
    safe
}

fn has_token_secret(token: &str) -> bool {
    let l = token.to_ascii_lowercase();
    ["passkey", "secret", "proxy_url", "proxy-url"]
        .iter()
        .any(|k| l.contains(k))
}

fn skip_control_string(chars: &mut std::str::Chars<'_>) {
    let mut escape = false;
    for ch in chars.by_ref() {
        if matches!(ch, '\x07' | '\u{009c}') || (escape && ch == '\\') {
            break;
        }
        escape = ch == '\x1b';
    }
}

#[cfg(test)]
mod tests {
    use crate::log::sanitize;
    #[test]
    fn redacts_passkey_secret_proxy_url_and_trims_wrapped_urls() {
        for (msg, want) in [
            ("'https://t.test/secretpasskey/a'", "'https://t.test:443'"),
            ("proxy_url=socks5h://u:p@127.0.0.1:9050", "[redacted]"),
            ("PROXY-URL: http://u:p@1.1:80", "PROXY-URL: [redacted]"),
            ("a passkey=1 secret: 2", "a [redacted] secret: [redacted]"),
            ("t ('https://u:p@t.test:80/p').", "t ('https://t.test:80')."),
            ("passkey = abc", "[redacted] = [redacted]"),
            ("secret = xyz", "[redacted] = [redacted]"),
            ("proxy_url = http://u:p@1.1:80", "[redacted] = [redacted]"),
            ("proxy-url = socks5://u:p@1.1:9", "[redacted] = [redacted]"),
            ("passkey =abc", "[redacted] =[redacted]"),
            ("passkey : xyz", "[redacted] : [redacted]"),
        ] {
            assert_eq!(sanitize(msg), want, "{msg}");
        }
    }
}
