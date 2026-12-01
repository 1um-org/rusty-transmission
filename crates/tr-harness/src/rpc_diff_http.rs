//! Bounded loopback HTTP with one RPC session challenge retry.

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use http::{Method, Request, StatusCode};
use http_body_util::{BodyExt as _, Full, Limited};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use tokio::net::TcpStream;

use crate::HarnessError;

use super::error;

const SESSION: &str = "x-transmission-session-id";
const AUTHORIZATION: &str = "Basic cnBjZGlmZjpmaXh0dXJl";
const MAX_REPLY: usize = 32 * 1024 * 1024;

pub(super) struct Client {
    address: SocketAddr,
    session: Option<String>,
}

impl Client {
    pub(super) fn new(address: SocketAddr) -> Self {
        Self {
            address,
            session: None,
        }
    }

    pub(super) async fn ready(&mut self) -> Result<(), HarnessError> {
        let method = Method::POST;
        let bytes = Bytes::from_static(br#"{"jsonrpc":"2.0","method":"session_get","params":{"fields":["rpc_version"]},"id":0}"#);
        let result = tokio::time::timeout(Duration::from_secs(30), async {
            loop {
                match self
                    .request(&method, "/transmission/rpc", bytes.clone())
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
    ) -> Result<Value, HarnessError> {
        let first = self.exchange(method, path, bytes.clone()).await?;
        if first.status == StatusCode::CONFLICT
            && let Some(session) = first.headers.get(SESSION).filter(|token| !token.is_empty())
        {
            self.session = Some(session.clone());
            return self.exchange(method, path, bytes).await?.value();
        }
        first.value()
    }

    async fn exchange(
        &self,
        method: &Method,
        path: &str,
        bytes: Bytes,
    ) -> Result<WireReply, HarnessError> {
        tokio::time::timeout(Duration::from_secs(8), async {
            let socket = TcpStream::connect(self.address).await?;
            let (mut sender, connection) =
                hyper::client::conn::http1::handshake(TokioIo::new(socket))
                    .await
                    .map_err(error)?;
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
            let request = builder.body(Full::new(bytes)).map_err(error)?;
            let read = async {
                let response = sender.send_request(request).await.map_err(error)?;
                let (parts, body) = response.into_parts();
                let headers = parts
                    .headers
                    .iter()
                    .map(|(name, value)| {
                        (
                            name.as_str().to_owned(),
                            String::from_utf8_lossy(value.as_bytes()).into_owned(),
                        )
                    })
                    .collect();
                let bytes = Limited::new(body, MAX_REPLY)
                    .collect()
                    .await
                    .map_err(error)?
                    .to_bytes();
                Ok(WireReply {
                    status: parts.status,
                    headers,
                    bytes,
                })
            };
            tokio::pin!(read);
            tokio::select! {
                biased;
                response = &mut read => response,
                result = connection => {
                    result.map_err(error)?;
                    read.await
                }
            }
        })
        .await
        .map_err(|_| error("RPC response timeout"))?
    }
}

struct WireReply {
    status: StatusCode,
    headers: BTreeMap<String, String>,
    bytes: Bytes,
}

impl WireReply {
    fn value(self) -> Result<Value, HarnessError> {
        let decoded = if self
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
