use std::io;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tr_codec::rpc_types::RpcErrorCode;

use super::{COMPAT, Fixture, TestResult, check_code, close, request};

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
        check_code(
            request(ctx, "blocklist_update", Value::Null).await,
            RpcErrorCode::HttpError,
        )?;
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
