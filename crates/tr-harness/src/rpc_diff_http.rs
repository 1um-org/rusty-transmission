//! Bounded loopback HTTP with one RPC session challenge retry.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use http::{Method, Request, StatusCode};
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::client::conn::http1::SendRequest;
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

use crate::HarnessError;

use super::error;

const SESSION: &str = "x-transmission-session-id";
const AUTHORIZATION: &str = "Basic cnBjZGlmZjpmaXh0dXJl";
const MAX_REPLY: usize = 32 * 1024 * 1024;

pub(super) struct Client {
    address: SocketAddr,
    session: Option<String>,
    sender: Option<SendRequest<Full<Bytes>>>,
}

impl Client {
    pub(super) fn new(address: SocketAddr) -> Self {
        Self {
            address,
            session: None,
            sender: None,
        }
    }

    pub(super) async fn ready(&mut self) -> Result<(), HarnessError> {
        let method = Method::POST;
        let bytes = Bytes::from_static(br#"{"jsonrpc":"2.0","method":"session_get","params":{"fields":["rpc_version"]},"id":0}"#);
        let result = tokio::time::timeout(Duration::from_secs(60), async {
            loop {
                match self
                    .request(&method, "/transmission/rpc", bytes.clone(), None, None)
                    .await
                {
                    Ok(response) if response.get("status").and_then(Value::as_u64) == Some(200) => {
                        return Ok(());
                    }
                    Ok(response) => return Err(error(format!("RPC startup failed: {response}"))),
                    Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
                }
            }
        })
        .await;
        result.map_err(|_| error(format!("RPC startup timeout at {}", self.address)))?
    }

    pub(super) async fn request(
        &mut self,
        method: &Method,
        path: &str,
        bytes: Bytes,
        extra_header: Option<(&str, &str)>,
        timeout_ms: Option<u64>,
    ) -> Result<Value, HarnessError> {
        for attempt in 0..2 {
            let Some(reply) = self
                .exchange(method, path, bytes.clone(), extra_header, timeout_ms)
                .await?
            else {
                return Ok(json!({"status": 0, "headers": {}, "body": "timeout"}));
            };
            if attempt == 0
                && reply.status == StatusCode::CONFLICT
                && let Some(session) = reply.headers.get(SESSION).filter(|t| !t.is_empty())
            {
                self.session = Some(session.clone());
                continue;
            }
            return reply.value();
        }
        Err(error("RPC challenge retry exhausted"))
    }

    #[allow(clippy::disallowed_methods)]
    async fn exchange(
        &mut self,
        method: &Method,
        path: &str,
        bytes: Bytes,
        extra_header: Option<(&str, &str)>,
        timeout_ms: Option<u64>,
    ) -> Result<Option<WireReply>, HarnessError> {
        let timeout = Duration::from_millis(timeout_ms.unwrap_or(8_000));
        if bytes.len() > MAX_REPLY {
            self.sender = None;
            return self.raw_large_post(path, &bytes, timeout).await.map(Some);
        }
        let isolated = extra_header.is_some() || timeout_ms.is_some();
        if isolated {
            self.sender = None;
        }
        let Ok(result) = tokio::time::timeout(timeout, async {
            let mut sender = if let Some(mut existing) = self.sender.take()
                && existing.ready().await.is_ok()
            {
                existing
            } else {
                let socket = TcpStream::connect(self.address).await?;
                let (mut s, conn) = hyper::client::conn::http1::handshake(TokioIo::new(socket))
                    .await
                    .map_err(error)?;
                tokio::spawn(async move {
                    let _ = conn.await;
                });
                s.ready().await.map_err(error)?;
                s
            };
            let mut builder = Request::builder()
                .method(method)
                .uri(path)
                .header("host", "localhost")
                .header("authorization", AUTHORIZATION)
                .header("content-type", "application/json")
                .header("accept-encoding", "gzip");
            if let Some(session) = &self.session {
                builder = builder.header(SESSION, session);
            }
            if let Some((name, value)) = extra_header {
                builder = builder.header(name, value);
            }
            let request = builder.body(Full::new(bytes)).map_err(error)?;
            let response = sender.send_request(request).await.map_err(error)?;
            let (parts, body) = response.into_parts();
            let headers: BTreeMap<String, String> = parts
                .headers
                .iter()
                .map(|(n, v)| {
                    (
                        n.as_str().to_owned(),
                        String::from_utf8_lossy(v.as_bytes()).into_owned(),
                    )
                })
                .collect();
            let bytes = Limited::new(body, MAX_REPLY)
                .collect()
                .await
                .map_err(error)?
                .to_bytes();
            let closed = headers
                .get("connection")
                .is_some_and(|v| v.eq_ignore_ascii_case("close"));
            if !isolated && !closed && sender.ready().await.is_ok() {
                self.sender = Some(sender);
            }
            Ok::<_, HarnessError>(WireReply {
                status: parts.status,
                headers,
                bytes,
            })
        })
        .await
        else {
            return if timeout_ms.is_some() {
                Ok(None)
            } else {
                Err(error("RPC response timeout"))
            };
        };
        result.map(Some)
    }

    async fn raw_large_post(
        &self,
        path: &str,
        bytes: &[u8],
        timeout: Duration,
    ) -> Result<WireReply, HarnessError> {
        tokio::time::timeout(timeout, async {
            let (mut rd, mut wr) = TcpStream::connect(self.address).await?.into_split();
            let sid = self.session.as_deref().map(|s| format!("{SESSION}: {s}\r\n")).unwrap_or_default();
            let head = format!(
                "POST {path} HTTP/1.1\r\nHost: localhost\r\nAuthorization: {AUTHORIZATION}\r\nContent-Type: application/json\r\nConnection: close\r\n{sid}Content-Length: {}\r\n\r\n",
                bytes.len()
            );
            let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();
            let write_fut = async move {
                wr.write_all(head.as_bytes()).await?;
                let _ = wr.flush().await;
                if tokio::time::timeout(Duration::from_millis(100), done_rx).await.is_ok() {
                    return Ok(());
                }
                for chunk in bytes.chunks(65_536) {
                    if wr.write_all(chunk).await.is_err() { break; }
                }
                let _ = wr.flush().await;
                Ok::<_, HarnessError>(())
            };
            let read_fut = async move {
                let (mut raw, mut buf) = (Vec::new(), [0u8; 8192]);
                while raw.len() < 1024 * 1024 {
                    match rd.read(&mut buf).await {
                        Ok(0) | Err(_) => break,
                        Ok(n) => raw.extend_from_slice(buf.get(..n).unwrap_or_default()),
                    }
                }
                let _ = done_tx.send(());
                raw
            };
            let (write_res, raw) = tokio::join!(write_fut, read_fut);
            write_res?;
            parse_raw_http(&raw)
        })
        .await
        .map_err(|_| error("RPC response timeout"))?
    }
}

fn parse_raw_http(raw: &[u8]) -> Result<WireReply, HarnessError> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| error("incomplete raw HTTP response"))?;
    let head = std::str::from_utf8(raw.get(..split).unwrap_or_default()).map_err(error)?;
    let body = raw.get(split + 4..).unwrap_or_default();
    let mut lines = head.lines();
    let code: u16 = lines
        .next()
        .and_then(|s| s.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| error("invalid HTTP status"))?;
    let status = StatusCode::from_u16(code).map_err(error)?;
    let headers = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_owned()))
        .collect();
    Ok(WireReply {
        status,
        headers,
        bytes: Bytes::copy_from_slice(body),
    })
}

struct WireReply {
    status: StatusCode,
    headers: BTreeMap<String, String>,
    bytes: Bytes,
}

impl WireReply {
    fn value(self) -> Result<Value, HarnessError> {
        let decoded = if !self.bytes.is_empty()
            && self
                .headers
                .get("content-encoding")
                .is_some_and(|encoding| encoding.eq_ignore_ascii_case("gzip"))
        {
            tr_codec::gzip::decode_capped(&self.bytes, MAX_REPLY).map_err(error)?
        } else {
            self.bytes.to_vec()
        };
        let body = if decoded.is_empty() {
            Value::Null
        } else {
            match serde_json::from_slice(&decoded) {
                Ok(json) => json,
                Err(_) => Value::String(String::from_utf8(decoded).map_err(error)?),
            }
        };
        Ok(json!({"status": self.status.as_u16(), "headers": self.headers, "body": body}))
    }
}

#[cfg(test)]
mod rpc_diff_tests {
    use super::*;

    #[test]
    fn compares_decoded_gzip_and_rejects_an_invalid_stream() -> Result<(), HarnessError> {
        let plain = br#"{"result":{"b":2,"a":1}}"#;
        let reply = |bytes, headers| {
            WireReply {
                status: StatusCode::OK,
                headers,
                bytes,
            }
            .value()
        };
        let gzip = || BTreeMap::from([("content-encoding".into(), "gzip".into())]);
        let uncompressed = reply(Bytes::from_static(plain), BTreeMap::new())?;
        let compressed = reply(Bytes::from(tr_codec::gzip::encode(plain)), gzip())?;
        assert_eq!(uncompressed.get("body"), compressed.get("body"));
        assert_eq!(compressed.pointer("/body/result/a"), Some(&json!(1)));
        assert!(reply(Bytes::from_static(plain), gzip()).is_err());
        Ok(())
    }
}
