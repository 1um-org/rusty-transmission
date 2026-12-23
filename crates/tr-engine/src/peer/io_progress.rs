//! One poll step of the peer pump: drain, flush, write, then read under the bandwidth allowance.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::{Bytes, BytesMut};
use tokio::io::AsyncWrite;

use super::io_transport::{IO_CHUNK, PeerTransport};
use super::{READ_CHUNK, framed_ready_len};
use crate::peer::handshake::HandshakeCrypto;

pub(super) enum Progress {
    Read(Bytes),
    Write(usize),
    Eof,
}

pub(super) fn poll_progress(
    cx: &mut Context<'_>,
    transport: &mut PeerTransport,
    flushing: &mut bool,
    (read_buf, frame_rem, framed): (&mut BytesMut, &mut usize, bool),
    read: usize,
    output: Option<&Bytes>,
    crypto: &mut HandshakeCrypto,
) -> Poll<io::Result<Progress>> {
    if let Poll::Ready(Err(error)) = transport.poll_drained(cx) {
        return Poll::Ready(Err(error));
    }
    if *flushing && let Poll::Ready(result) = Pin::new(&mut *transport).poll_flush(cx) {
        result?;
        *flushing = false;
    }
    if !*flushing
        && let Some(output) = output.filter(|bytes| !bytes.is_empty())
        && let Poll::Ready(result) = transport.poll_write_bytes(cx, output)
    {
        let bytes = result?;
        if bytes == 0 {
            return Poll::Ready(Err(io::ErrorKind::WriteZero.into()));
        }
        *flushing = transport.tcp_stream_mut().is_none();
        return Poll::Ready(Ok(Progress::Write(bytes)));
    }
    loop {
        let chunk = if framed { READ_CHUNK } else { IO_CHUNK };
        let size = read.saturating_sub(read_buf.len()).min(chunk);
        if size == 0 {
            return Poll::Pending;
        }
        let start = read_buf.len();
        let ready = std::task::ready!(transport.poll_read_burst(cx, size, read_buf, framed))?;
        if !ready {
            return Poll::Ready(Ok(if read_buf.is_empty() {
                Progress::Eof
            } else {
                Progress::Read(std::mem::take(read_buf).freeze())
            }));
        }
        if let HandshakeCrypto::Rc4(ciphers) = crypto
            && let Some(slice) = read_buf.get_mut(start..)
        {
            ciphers.read.apply(slice);
        }
        let bytes = if !framed {
            std::mem::take(read_buf).freeze()
        } else {
            let n = framed_ready_len(read_buf, read, frame_rem);
            if n == 0 {
                continue;
            }
            let out = read_buf.split_to(n).freeze();
            release_empty_utp_buf(read_buf, transport.is_utp());
            out
        };
        return Poll::Ready(Ok(Progress::Read(bytes)));
    }
}

pub(super) fn release_empty_utp_buf(read_buf: &mut BytesMut, is_utp: bool) {
    if is_utp && read_buf.is_empty() && read_buf.capacity() != 0 {
        *read_buf = BytesMut::new();
    }
}
