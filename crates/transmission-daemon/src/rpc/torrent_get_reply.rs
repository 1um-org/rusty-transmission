//! Encodes each torrent chunk into the RPC's response buffer before requesting another.

use serde_json::{Map, Value};
use tr_codec::compat::Style;
use tr_engine::{EngineError, EngineHandle, TorrentGetChunk, TorrentGetFormat, TorrentGetReq};

use super::dispatch::success_envelope;

pub(super) enum ChunkSource {
    Engine(EngineHandle),
    #[cfg(test)]
    Fixture(Vec<Result<TorrentGetChunk, EngineError>>),
}

impl ChunkSource {
    async fn visit(
        self,
        req: TorrentGetReq,
        visit: impl FnMut(TorrentGetChunk) -> Result<(), EncodeError>,
    ) -> Result<(), EncodeError> {
        match self {
            Self::Engine(engine) => engine.torrent_get_chunks(req, visit).await,
            #[cfg(test)]
            Self::Fixture(chunks) => {
                let mut visit = visit;
                for chunk in chunks {
                    visit(chunk?)?;
                }
                Ok(())
            }
        }
    }
}

pub(super) enum EncodeError {
    Engine(EngineError),
    Json(serde_json::Error),
}

impl From<EngineError> for EncodeError {
    fn from(error: EngineError) -> Self {
        Self::Engine(error)
    }
}

impl From<serde_json::Error> for EncodeError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

pub(super) async fn encode(
    out: &mut Vec<u8>,
    source: ChunkSource,
    req: TorrentGetReq,
    style: Style,
    id: &Value,
) -> Result<(), EncodeError> {
    // Match the sorted keys emitted by serde_json's Value maps.
    let legacy = style == Style::Tr4;
    if legacy {
        out.extend_from_slice(br#"{"arguments":{"#);
    } else {
        out.extend_from_slice(br#"{"id":"#);
        serde_json::to_writer(&mut *out, id)?;
        out.extend_from_slice(br#","jsonrpc":"2.0","result":{"#);
    }

    let table = req.format == TorrentGetFormat::Table;
    let mut first = true;
    let mut has_rows = false;
    let mut legacy_header = None;
    source
        .visit(req, |chunk| {
            if first {
                if let Some(removed) = chunk.removed {
                    out.extend_from_slice(br#""removed":"#);
                    serde_json::to_writer(&mut *out, &removed)?;
                    out.push(b',');
                }
                out.extend_from_slice(br#""torrents":["#);
            }

            let mut rows = chunk.rows;
            let repeated_header = legacy_header.is_some();
            if legacy {
                if let Some(header) = &legacy_header {
                    rows.insert(0, Value::clone(header));
                } else if table {
                    legacy_header = rows.first().cloned();
                }
                rows = legacy_rows(rows)?;
            }
            for row in rows.into_iter().skip(usize::from(repeated_header)) {
                if has_rows {
                    out.push(b',');
                }
                serde_json::to_writer(&mut *out, &row)?;
                has_rows = true;
            }
            first = false;
            Ok::<(), EncodeError>(())
        })
        .await?;

    if legacy {
        out.extend_from_slice(br#"]},"result":"success""#);
        if let Some(tag) = id.as_i64() {
            out.extend_from_slice(br#","tag":"#);
            serde_json::to_writer(&mut *out, &tag)?;
        }
        out.push(b'}');
    } else {
        out.extend_from_slice(b"]}}");
    }
    Ok(())
}

fn legacy_rows(rows: Vec<Value>) -> serde_json::Result<Vec<Value>> {
    // The existing conversion knows which strings are table columns and where wanted needs
    // integer values. Give it the canonical header with each page and emit it only once.
    let result = Value::Object(Map::from_iter([("torrents".into(), Value::Array(rows))]));
    let mut envelope = success_envelope(Style::Tr4, Value::Null, result);
    match envelope.pointer_mut("/arguments/torrents").map(Value::take) {
        Some(Value::Array(rows)) => Ok(rows),
        _ => Err(serde_json::Error::io(std::io::Error::other(
            "legacy conversion lost the torrent rows",
        ))),
    }
}
