#![forbid(unsafe_code)]
//! X-03: a sole poisoner peer serving corrupted bytes is rejected, struck and cut off.

use std::time::Duration;

use super::common::{Fixture, TestResult, pattern};
use super::{WAIT, first_i64, next_announce, rows, start};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::Value;
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};
use tr_codec::wire::bt_msg::{BtMsg, decode_frame, encode};

const PIECE: usize = 16 * 1024;

fn frame(msg: &BtMsg<'_>) -> TestResult<Vec<u8>> {
    let mut out = Vec::new();
    encode(msg, &mut out)?;
    Ok(out)
}

/// Completes the 68-byte handshake as the remote, echoing the torrent's info hash.
async fn handshake(socket: &mut TcpStream) -> TestResult {
    let mut theirs = [0u8; 68];
    timeout(WAIT, socket.read_exact(&mut theirs)).await??;
    let mut ours = Vec::from(*b"\x13BitTorrent protocol\0\0\0\0\0\0\0\0");
    ours.extend_from_slice(theirs.get(28..48).ok_or("info hash")?);
    ours.extend_from_slice(&[9u8; 20]);
    socket.write_all(&ours).await?;
    let mut hello = frame(&BtMsg::Bitfield(&[0x80]))?;
    hello.extend(frame(&BtMsg::Unchoke)?);
    Ok(socket.write_all(&hello).await?)
}

/// Answers every block request with garbage; returns `(garbage_pieces_sent, socket_closed)`.
async fn poison(socket: &mut TcpStream) -> TestResult<(u32, bool)> {
    let (mut buf, mut chunk, mut sent) = (Vec::<u8>::new(), [0u8; 4096], 0u32);
    let bad = vec![0xEEu8; PIECE];
    loop {
        while let Some((msg, used)) = decode_frame(&buf, Some(2))? {
            if let BtMsg::Request {
                index,
                offset,
                length,
            } = msg
            {
                let len = usize::try_from(length)?.min(bad.len());
                let block = bad.get(..len).ok_or("block")?;
                socket
                    .write_all(&frame(&BtMsg::Piece {
                        index,
                        offset,
                        block,
                    })?)
                    .await?;
                sent += 1;
            }
            buf.drain(..used);
        }
        if sent >= 1 {
            let quiet = timeout(Duration::from_secs(3), socket.read(&mut chunk)).await;
            match quiet {
                Ok(Ok(n)) if n > 0 => buf.extend(chunk.iter().take(n)),
                Ok(_) => return Ok((sent, true)),
                Err(_) => return Ok((sent, false)),
            }
        } else {
            let read = timeout(WAIT, socket.read(&mut chunk)).await??;
            if read == 0 {
                return Ok((sent, true));
            }
            buf.extend(chunk.iter().take(read));
        }
    }
}

#[tokio::test(flavor = "current_thread")]
async fn sole_poisoner_is_rejected_and_cut_off() -> TestResult {
    let fx = Fixture::new("poison")?;
    let (tracker, peer) = (
        TcpListener::bind("127.0.0.1:0").await?,
        TcpListener::bind("127.0.0.1:0").await?,
    );
    let (taddr, paddr) = (tracker.local_addr()?, peer.local_addr()?);
    let data = pattern(PIECE, 11);
    let tiers = AnnounceList::from_tiers(&[vec![format!("http://{taddr}/announce")]]);
    let bytes = makemeta(&MakemetaInput {
        name: "t",
        files: &[("f.bin", PIECE as u64)],
        piece_size: PIECE as u32,
        piece_hashes: &[sha1_digest(&data)],
        announce_list: Some(&tiers),
        ..MakemetaInput::default()
    })?;
    let hash = parse_torrent(&bytes)?.info_hash.ok_or("hash")?.to_hex();
    let dir = fx.config.join("torrents");
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(format!("{hash}.torrent")), &bytes)?;
    let engine = start(
        &fx,
        r#""encryption":"allowed","preferred_transports":["tcp"]"#,
    )
    .await?;
    let handle = engine.handle();
    let mut body = b"d8:intervali1800e5:peers6:\x7f\0\0\x01".to_vec();
    body.extend_from_slice(&paddr.port().to_be_bytes());
    body.push(b'e');
    assert_eq!(handle.load_torrents(false).await?, 1);
    let accept = async {
        let (mut socket, _) = timeout(WAIT, peer.accept()).await??;
        handshake(&mut socket).await?;
        poison(&mut socket).await
    };
    let (announce, outcome) = tokio::join!(next_announce(&tracker, &body), accept);
    announce?;
    let (sent, closed) = outcome?;
    assert!(sent >= 1, "engine never requested the block");
    assert_eq!(first_i64(&handle, "have_valid").await?, 0);
    let pct = rows(&handle, &["percent_done"]).await?;
    let pct = pct
        .first()
        .and_then(|r| r.get("percent_done"))
        .and_then(Value::as_f64);
    assert_eq!(pct, Some(0.0));
    let connected = first_i64(&handle, "peers_connected").await?;
    assert!(closed || connected == 0, "poisoner still connected");
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}
