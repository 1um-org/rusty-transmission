//! P0-2, P1-9, P1-10: downloads driven by a local web seed through the wire-disk path.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tr_codec::json::Value;

use super::common::{Env, TestResult, add, field, path_value, pattern, shutdown, wait_field};

/// Binds a local web seed and returns its URL.
async fn bind() -> TestResult<(String, TcpListener)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    Ok((
        format!("http://{}/blob.bin", listener.local_addr()?),
        listener,
    ))
}

/// Serves `data` with `Range` support until dropped.
async fn serve(listener: TcpListener, data: Vec<u8>) {
    {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                break;
            };
            let mut buf = vec![0u8; 8192];
            let n = stream.read(&mut buf).await.unwrap_or(0);
            let head = String::from_utf8_lossy(buf.get(..n).unwrap_or_default()).to_lowercase();
            let range = head
                .lines()
                .find_map(|l| l.strip_prefix("range: bytes="))
                .and_then(|r| r.split_once('-'))
                .and_then(|(a, b)| {
                    Some((
                        a.trim().parse::<usize>().ok()?,
                        b.trim().parse::<usize>().ok()?,
                    ))
                });
            let (status, from, to) = match range {
                Some((a, b)) => (
                    "206 Partial Content",
                    a,
                    b.min(data.len().saturating_sub(1)),
                ),
                None => ("200 OK", 0, data.len().saturating_sub(1)),
            };
            let body = data.get(from..=to).unwrap_or_default();
            let reply = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{to}/{}\r\nConnection: close\r\n\r\n",
                body.len(),
                data.len()
            );
            let _ = stream.write_all(reply.as_bytes()).await;
            let _ = stream.write_all(body).await;
        }
    }
}

/// Downloads `pieces` 32 KiB pieces from a local web seed; `mid` runs right after the add.
async fn run(
    env: &Env,
    pieces: usize,
    extra: Vec<(&str, Value)>,
    mid: impl FnOnce() -> TestResult,
) -> TestResult<Vec<u8>> {
    let data = pattern(pieces * 32 * 1024, 9);
    let (url, listener) = bind().await?;
    let torrent = env.torrent(
        "blob.bin",
        &[("blob.bin", data.clone())],
        32 * 1024,
        &[],
        &[url],
    )?;
    let engine = env.start("").await?;
    let handle = engine.handle();
    let driver = async {
        let mut args = vec![
            ("filename", path_value(&torrent)),
            ("download_dir", path_value(&env.download)),
            ("paused", false.into()),
        ];
        args.extend(extra);
        add(&handle, args).await?;
        mid()?;
        wait_field(&handle, "percent_done", 30, |v| v.as_f64() == Some(1.0)).await?;
        let err = field(&handle, "error_string").await?;
        assert_eq!(err.as_str(), Some(""), "download faulted");
        TestResult::Ok(())
    };
    let outcome = tokio::select! {
        done = driver => done,
        () = serve(listener, data.clone()) => Err("web seed stopped".into()),
    };
    shutdown(engine).await;
    outcome.map(|()| data)
}

#[tokio::test(flavor = "current_thread")]
async fn tail_pieces_below_batch_size_still_flush_and_complete() -> TestResult {
    // Five pieces: fewer than the 16-piece wire batch, so only the re-armed flush completes it.
    let env = Env::new("tail")?;
    let data = run(&env, 5, vec![], || Ok(())).await?;
    assert_eq!(fs::read(env.download.join("blob.bin"))?, data);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn transient_setup_error_keeps_pending_pieces_until_retry() -> TestResult {
    // The download dir is read-only for the first flushes: staged pieces must survive until retry.
    let env = Env::new("setup")?;
    let mode = |m: u32| -> TestResult {
        Ok(fs::set_permissions(
            &env.download,
            fs::Permissions::from_mode(m),
        )?)
    };
    mode(0o555)?;
    let relax = || -> TestResult {
        std::thread::sleep(Duration::from_millis(400));
        mode(0o755)
    };
    let data = run(&env, 3, vec![], relax).await?;
    assert_eq!(fs::read(env.download.join("blob.bin"))?, data);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn complete_move_error_still_commits_verified_pieces() -> TestResult {
    let env = Env::new("cmove")?;
    // A directory squats on the final name, so moving the finished file out of incomplete fails.
    fs::create_dir_all(env.download.join("blob.bin"))?;
    let inc = path_value(&env.root.join("inc"));
    run(&env, 4, vec![("incomplete_dir", inc)], || Ok(())).await?;
    Ok(())
}
