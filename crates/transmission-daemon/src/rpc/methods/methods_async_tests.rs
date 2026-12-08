use std::io;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tr_codec::rpc_types::RpcErrorCode;

use super::{COMPAT, Fixture, STRICT, TestResult, close, request};
use crate::rpc::methods::{HttpFailure, net_ops::blocklist_error};

const INLINE: &str = concat!(
    "ZDQ6aW5mb2Q2Omxlbmd0aGk0ZTQ6bmFtZTY6aW5saW5lMTI6cGllY2UgbGVuZ3RoaTE2Mzg0ZTY6",
    "cGllY2VzMjA6oXyaqmHoChv3HQ2FCvTluqmAC71lZQ==",
);

async fn respond(listener: &TcpListener, status: &str, body: &[u8]) -> io::Result<()> {
    let (connection, _) = listener.accept().await?;
    let mut connection = BufReader::new(connection);
    loop {
        let mut line = String::new();
        if connection.read_line(&mut line).await? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if line == "\r\n" {
            break;
        }
    }
    let headers = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    connection.get_mut().write_all(headers.as_bytes()).await?;
    connection.get_mut().write_all(body).await?;
    connection.get_mut().shutdown().await
}

#[tokio::test(flavor = "current_thread")]
async fn awaited_http_methods_use_the_live_backend_without_an_external_service() -> TestResult {
    let fixture = Fixture::new()?;
    let (engine, server) = fixture.engine(COMPAT).await?;
    let ctx = &server.methods;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let origin = format!("http://{}", listener.local_addr()?);
    let metainfo = std::fs::read(fixture.metainfo()?)?;
    let server = async {
        respond(&listener, "200 OK", &metainfo).await?;
        respond(&listener, "200 OK", b"fixture:192.0.2.44-192.0.2.45\n").await?;
        respond(&listener, "404 Not Found", b"missing").await
    };
    let client = async {
        let added = request(
            ctx,
            "torrent_add",
            json!({"filename":format!("{origin}/torrent"),"paused":true}),
        )
        .await?;
        assert_eq!(
            added.pointer("/torrent_added/name"),
            Some(&json!("payload"))
        );
        request(
            ctx,
            "session_set",
            json!({"blocklist_url":format!("{origin}/blocklist")}),
        )
        .await?;
        assert_eq!(
            request(ctx, "blocklist_update", Value::Null).await?,
            json!({"blocklist_size":1})
        );
        let not_found = request(ctx, "blocklist_update", Value::Null)
            .await
            .err()
            .ok_or_else(|| io::Error::other("expected blocklist HTTP 404 error"))?;
        assert_eq!(not_found.code, RpcErrorCode::HttpError);
        assert_eq!(
            not_found.detail.as_deref(),
            Some("Couldn't fetch blocklist: Not Found (404)")
        );
        Ok::<_, Box<dyn std::error::Error>>(())
    };
    let (server, client) = tokio::time::timeout(Duration::from_secs(4), async {
        tokio::join!(server, client)
    })
    .await?;
    server?;
    client?;
    close(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn inline_metainfo_and_tracker_edits_round_trip() -> TestResult {
    let fixture = Fixture::new()?;
    let (engine, server) = fixture.engine(COMPAT).await?;
    let ctx = &server.methods;
    let added = request(ctx, "torrent_add", json!({"metainfo":INLINE,"paused":true})).await?;
    assert_eq!(added.pointer("/torrent_added/name"), Some(&json!("inline")));
    request(
        ctx,
        "torrent_set",
        json!({"tracker_add":["https://first.example/announce"]}),
    )
    .await?;
    let query = json!({"fields":["trackers","tracker_list","hash_string"]});
    let view = request(ctx, "torrent_get", query.clone()).await?;
    let tracker_id = view
        .pointer("/torrents/0/trackers/0/id")
        .and_then(Value::as_u64)
        .ok_or_else(|| io::Error::other("missing tracker ID"))?;
    assert_eq!(
        view.pointer("/torrents/0/trackers/0/announce"),
        Some(&json!("https://first.example/announce"))
    );
    request(
        ctx,
        "torrent_set",
        json!({"tracker_replace":[tracker_id,"https://second.example/announce"]}),
    )
    .await?;
    let view = request(ctx, "torrent_get", query.clone()).await?;
    assert_eq!(
        view.pointer("/torrents/0/trackers/0/announce"),
        Some(&json!("https://second.example/announce"))
    );
    request(ctx, "torrent_set", json!({"tracker_remove":[tracker_id]})).await?;
    let view = request(ctx, "torrent_get", query).await?;
    assert_eq!(view.pointer("/torrents/0/trackers"), Some(&json!([])));
    assert_eq!(
        view.pointer("/torrents/0/hash_string"),
        added.pointer("/torrent_added/hash_string")
    );
    close(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn blocklist_update_maps_transport_errors_to_http_error_and_strict_to_invalid_params()
-> TestResult {
    let fixture = Fixture::new()?;
    let (engine, server) = fixture.engine(COMPAT).await?;
    let ctx = &server.methods;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/blocklist", listener.local_addr()?);
    request(ctx, "session_set", json!({"blocklist_url": url})).await?;
    let drop_peer = async {
        let (conn, _) = listener.accept().await?;
        drop(conn);
        io::Result::Ok(())
    };
    let (peer_res, rpc_res) = tokio::time::timeout(Duration::from_secs(4), async {
        tokio::join!(drop_peer, request(ctx, "blocklist_update", Value::Null))
    })
    .await?;
    peer_res?;
    let err = rpc_res
        .err()
        .ok_or_else(|| io::Error::other("expected blocklist transport error"))?;
    assert_eq!(err.code, RpcErrorCode::HttpError);
    assert_eq!(err.status(), http::StatusCode::OK);
    let obj = err.into_object();
    assert_eq!(obj.code, 8);
    assert_eq!(obj.message, "HTTP error from backend service");
    assert_eq!(
        obj.data.and_then(|d| d.error_string).as_deref(),
        Some("Couldn't fetch blocklist: No Response (0)")
    );
    close(engine).await;

    let strict_fixture = Fixture::new()?;
    let (strict_engine, strict_server) = strict_fixture.engine(STRICT).await?;
    let denied = request(&strict_server.methods, "blocklist_update", Value::Null)
        .await
        .err()
        .ok_or_else(|| io::Error::other("strict blocklist_update was accepted"))?;
    assert_eq!(denied.code, RpcErrorCode::InvalidParams);
    let denied_obj = denied.into_object();
    assert_eq!(denied_obj.code, -32602);
    assert_eq!(denied_obj.message, "Invalid params");
    assert_eq!(
        denied_obj.data.and_then(|d| d.error_string).as_deref(),
        Some("blocked by the privacy profile: blocklist downloads are disabled")
    );
    close(strict_engine).await;

    let dns = tr_engine::EngineError::Io(io::Error::other(
        "failed to lookup address information: Temporary failure in name resolution",
    ));
    let conn = tr_engine::EngineError::Io(io::Error::new(io::ErrorKind::ConnectionRefused, "ref"));
    for error in [
        dns,
        conn,
        tr_engine::EngineError::ProxyRejected("denied".into()),
        tr_engine::EngineError::TlsCpuFloor,
    ] {
        let mapped = blocklist_error(error);
        assert_eq!(mapped.code, RpcErrorCode::HttpError);
        assert_eq!(
            mapped.detail.as_deref(),
            Some("Couldn't fetch blocklist: No Response (0)")
        );
    }
    let http503 = blocklist_error(tr_engine::EngineError::Io(io::Error::other(
        "503 Service Unavailable",
    )));
    assert_eq!(http503.code, RpcErrorCode::HttpError);
    assert_eq!(
        http503.detail.as_deref(),
        Some("Couldn't fetch blocklist: Service Unavailable (503)")
    );
    let busy = blocklist_error(
        io::Error::new(
            io::ErrorKind::WouldBlock,
            tr_engine::EngineHandleError::Busy,
        )
        .into(),
    );
    assert_eq!(busy.http, Some(HttpFailure::ServiceUnavailable));
    assert_eq!(busy.code, RpcErrorCode::InternalError);
    Ok(())
}
