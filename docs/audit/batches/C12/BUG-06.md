# BUG-06 handshake (C12, D-1810)

Status: done (PW-B9 partial: see below).

## Changed
- handshake.rs: new `tr_handshake::pad_len_from_buffer_size` (saturates to u16::MAX); read_yb (PadB) and read_ya (PadA) call it before the max check (UB-handshake-101/102, DEV handshake.202/203).
- tests/handshake_test.rs: new GR test `HandshakeTest.padLenFromBufferSizeNoWrap` (65536+100 must exceed PadaMaxlen/PadbMaxlen). PW-B12: startHandshake hands the result through Arc<Mutex<Option<..>>>; the six result waits are ASSERT_TRUE; no raw res_p left. PW-B9: sendToClient re-slices a &[u8] with assert!, socketpair results are assert_eq!. UnixStream::pair not adopted (the fds feed the libevent peer io and tr_net_close_socket).

## Records
DEVIATIONS.md handshake.202/203; UPSTREAM_BUGS.md UB-handshake-101/102/handshake_test-250 fixed; DECISIONS.md D-1810.

## Evidence
- ci-logs/gr-C12-BUG-06-before.log (helper reverted to `n as u16`: FAILED, 3 failures), gr-C12-BUG-06-after.log (all 8 handshake tests ok).
- unsafe count handshake.rs 48 before, 48 after.
