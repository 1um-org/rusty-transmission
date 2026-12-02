//! Bounded file and piece ranges over the swarm fixture payload.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::net::IpAddr;
use std::ops::Range;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use bytes::Bytes;
use http::{HeaderValue, Method, StatusCode, header};
use serde::Serialize;
use serde_json::json as object;
use tokio::net::TcpListener;
use tr_codec::url::percent_decode;
use tr_engine::spawner::ReactorTasks;

use super::{HttpEvent, Reply, empty, http_channel, http_server, json, response};

const MAX_REPLY: u64 = 64 * 1024 * 1024;
const MAX_TRACKED: usize = 128;

pub async fn serve(listener: TcpListener, root: &Path) -> io::Result<()> {
    let root = root.canonicalize()?;
    let (sender, mut receiver) = http_channel();
    let requests = async {
        let mut server = Webseed::new(root)?;
        let (mut tasks, mut active) = (ReactorTasks::default(), 0usize);
        loop {
            tokio::select! {
                _ = tasks.join_next(), if active != 0 => active -= 1,
                msg = receiver.recv() => {
                    let Some(event) = msg else { break };
                    let mut delay = Duration::ZERO;
                    let reply = server.answer(&event, &mut delay);
                    if delay.is_zero() {
                        let _ = event.reply.send(reply);
                    } else if tasks.spawn(async move {
                        tokio::time::sleep(delay).await;
                        let _ = event.reply.send(reply);
                    }).is_ok() {
                        active += 1;
                    }
                }
            }
        }
        Err::<(), _>(io::Error::other("webseed listener stopped"))
    };
    tokio::try_join!(http_server(listener, sender), requests)?;
    Ok(())
}

#[derive(Default, Serialize)]
struct Counts {
    requests: u64,
    ranges: u64,
    bytes: u64,
}

struct Webseed {
    root: PathBuf,
    piece_size: u64,
    rate: u64,
    counters: Counts,
    clients: BTreeMap<IpAddr, Counts>,
    paths: BTreeMap<String, u64>,
    missing: u64,
}

impl Webseed {
    fn new(root: PathBuf) -> io::Result<Self> {
        let piece_size = match fs::read_to_string(root.join("piece-length")) {
            Ok(text) => text
                .trim()
                .parse::<u64>()
                .ok()
                .filter(|size| (1..=MAX_REPLY).contains(size))
                .ok_or_else(|| io::Error::other("invalid webseed piece-length"))?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => 16_384,
            Err(error) => return Err(error),
        };
        Ok(Self {
            root,
            piece_size,
            rate: 0,
            counters: Counts::default(),
            clients: BTreeMap::new(),
            paths: BTreeMap::new(),
            missing: 0,
        })
    }

    fn answer(&mut self, event: &HttpEvent, delay: &mut Duration) -> Reply {
        let request = &event.request;
        let path = request.uri().path();
        if path == "/_admin/set" {
            let q = request.uri().query().unwrap_or_default();
            if let Some(rate) = q
                .split('&')
                .filter_map(|p| p.split_once('='))
                .find_map(|(k, v)| (k == "rate").then(|| v.parse::<u64>().ok()).flatten())
            {
                self.rate = rate;
            }
            return json(&object!({"rate": self.rate}));
        }
        if path == "/_stats" {
            return json(
                &object!({"bytes":self.counters.bytes,"requests":self.counters.requests,"ranges":self.counters.ranges,"clients":self.clients,"paths":self.paths,"missing":self.missing}),
            );
        }
        let Some(file) = self.open(path) else {
            self.missing += 1;
            return empty(StatusCode::NOT_FOUND);
        };
        let Ok(meta) = file.metadata() else {
            return empty(StatusCode::NOT_FOUND);
        };
        let length = meta.len();
        let range = request.headers().get(header::RANGE);
        let piece = path == "/webseed";
        let ranges = if piece {
            self.piece_ranges(request.uri().query().unwrap_or_default(), length)
        } else {
            match range {
                Some(header) => header
                    .to_str()
                    .ok()
                    .and_then(|t| range_for_file(t, length))
                    .map(|s| vec![s]),
                None => Some(std::iter::once(0..length).collect()),
            }
        };
        let Some(ranges) = ranges else {
            let mut reply = empty(StatusCode::RANGE_NOT_SATISFIABLE);
            set_content_range(&mut reply, format!("bytes */{length}"));
            return reply;
        };
        let total = ranges.iter().map(|r| r.end - r.start).sum::<u64>();
        if total > MAX_REPLY {
            return empty(StatusCode::PAYLOAD_TOO_LARGE);
        }
        let Ok(bytes) = read_ranges(file, &ranges) else {
            return empty(StatusCode::INTERNAL_SERVER_ERROR);
        };
        let partial = !piece && range.is_some();
        let status = if partial {
            StatusCode::PARTIAL_CONTENT
        } else {
            StatusCode::OK
        };
        let sent = if request.method() == Method::HEAD {
            0
        } else {
            total
        };
        self.record(event.source.ip(), path, piece || partial, sent);
        if self.rate > 0 && sent > 0 {
            *delay = Duration::from_secs_f64(sent as f64 / self.rate as f64);
        }
        let mut reply = response(status, "application/octet-stream", Bytes::from(bytes));
        reply
            .headers_mut()
            .insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
        if partial && let Some(range) = ranges.first() {
            set_content_range(
                &mut reply,
                format!("bytes {}-{}/{length}", range.start, range.end - 1),
            );
        }
        reply
    }

    fn open(&self, url: &str) -> Option<File> {
        let relative = match url {
            "/webseed" => PathBuf::from("payload.bin"),
            "/blocklist" => PathBuf::from("rd-list"),
            other => {
                let decoded = percent_decode(other.strip_prefix("/seed/")?);
                let path = PathBuf::from(String::from_utf8(decoded).ok()?);
                if path.as_os_str().is_empty()
                    || !path
                        .components()
                        .all(|part| matches!(part, Component::Normal(_)))
                {
                    return None;
                }
                Path::new("payload").join(path)
            }
        };
        let path = self.root.join(relative).canonicalize().ok()?;
        if !path.starts_with(&self.root) || !path.is_file() {
            return None;
        }
        File::open(path).ok()
    }

    fn piece_ranges(&self, query: &str, length: u64) -> Option<Vec<Range<u64>>> {
        let params: BTreeMap<_, _> = query
            .split('&')
            .filter_map(|part| part.split_once('='))
            .collect();
        let piece: u64 = params.get("piece")?.parse().ok()?;
        let start = piece.checked_mul(self.piece_size)?;
        let limit = length.checked_sub(start)?.min(self.piece_size);
        if limit == 0 {
            return None;
        }
        let Some(encoded) = params.get("ranges") else {
            return Some(std::iter::once(start..start + limit).collect());
        };
        let decoded = percent_decode(encoded);
        let ranges: Vec<_> = std::str::from_utf8(&decoded)
            .ok()?
            .split(',')
            .take(17)
            .map(|text| {
                let (first, last) = text.split_once('-')?;
                let (first, last): (u64, u64) = (first.parse().ok()?, last.parse().ok()?);
                (first <= last && last < limit).then_some(start + first..start + last + 1)
            })
            .collect::<Option<_>>()?;
        (ranges.len() <= 16).then_some(ranges)
    }

    fn record(&mut self, client: IpAddr, path: &str, range: bool, bytes: u64) {
        let update = |counts: &mut Counts| {
            counts.requests += 1;
            counts.ranges += u64::from(range);
            counts.bytes += bytes;
        };
        update(&mut self.counters);
        if self.clients.len() < MAX_TRACKED || self.clients.contains_key(&client) {
            update(self.clients.entry(client).or_default());
        }
        if self.paths.len() < MAX_TRACKED || self.paths.contains_key(path) {
            *self.paths.entry(path.to_owned()).or_default() += bytes;
        }
    }
}

fn set_content_range(reply: &mut Reply, value: String) {
    if let Ok(value) = HeaderValue::from_str(&value) {
        reply.headers_mut().insert(header::CONTENT_RANGE, value);
    }
}

fn range_for_file(text: &str, length: u64) -> Option<Range<u64>> {
    let (start, end) = text.strip_prefix("bytes=")?.split_once('-')?;
    if start.is_empty() {
        let count: u64 = end.parse().ok()?;
        return (length != 0 && count != 0).then_some(length.saturating_sub(count)..length);
    }
    let start = start.parse::<u64>().ok()?;
    let end = if end.is_empty() {
        length.checked_sub(1)?
    } else {
        end.parse::<u64>().ok()?.min(length.checked_sub(1)?)
    };
    (start <= end).then_some(start..end + 1)
}

fn read_ranges(mut file: File, ranges: &[Range<u64>]) -> io::Result<Vec<u8>> {
    let mut output = Vec::new();
    for range in ranges {
        file.seek(SeekFrom::Start(range.start))?;
        let expected = range.end - range.start;
        let read = (&mut file).take(expected).read_to_end(&mut output)?;
        if read as u64 != expected {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "webseed payload changed",
            ));
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_bep19_range_headers_and_bep17_piece_offsets() -> io::Result<()> {
        assert_eq!(range_for_file("bytes=1-4", 8), Some(1..5));
        assert_eq!(range_for_file("bytes=-3", 8), Some(5..8));
        assert_eq!(range_for_file("bytes=6-", 8), Some(6..8));
        assert_eq!(range_for_file("bytes=9-10", 8), None);
        let webseed = Webseed::new(PathBuf::from("."))?;
        assert_eq!(
            webseed.piece_ranges("piece=1&ranges=1-4,6-8", 20_000),
            Some(vec![16_385..16_389, 16_390..16_393])
        );
        assert_eq!(webseed.piece_ranges("piece=3", 20_000), None);
        Ok(())
    }
}
