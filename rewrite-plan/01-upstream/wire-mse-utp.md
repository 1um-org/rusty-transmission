# Upstream Wire Spec: MSE/PE and uTP (`4.1.4`)

> Parent: [01-upstream.md](../01-upstream.md) | Sibling: [protocols.md](protocols.md)
> Sources: `upstream/libtransmission/` and `upstream/third-party/libutp/`.

---

## 1. MSE/PE (`upstream/libtransmission/peer-mse.{h,cc}`, `handshake.{h,cc}`)

### 1.1 Diffie-Hellman Parameters & Key Pool

- **Field & Keys (`upstream/libtransmission/peer-mse.h:37-46`, `peer-mse.cc:75-114`):** `PrivateKeySize = 20`B
  (`160`-bit random), `KeySize = 96`B (`768`-bit) big-endian `Ya`, `Yb`, `S`. Generator `g = 2` (`peer-mse.cc:75`);
  `Ya = g^Xa mod P`, `S = Y_peer^X_self mod P`.
- **768-bit Oakley Prime `P` (`upstream/libtransmission/peer-mse.cc:77-79`, big-endian hex):**
  ```text
  0xFFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74
    020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F1437
    4FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563
  ```
- **Pool & Timeout (`upstream/libtransmission/handshake.h:262-320`, `handshake.cc:865`):** `DhPoolMaxSize = 32`
  (`maybe_recycle_dh()` recycles DH state to pool only when `!have_read_anything_from_peer_`);
  `HandshakeTimeoutSec = 30s` single-shot timer.

### 1.2 Step Sequence & Wire Byte Layout

Plain BT handshake (`HandshakeName = 19 || "BitTorrent protocol"`, `20`B; `HandshakeSize = 68`B,
`upstream/libtransmission/handshake.h:103-122`) is auto-detected in `read_yb` (`handshake.cc:56-61`) and `read_ya`
(`:362-367`), jumping straight to `State::AwaitingHandshake`. Otherwise MSE runs 4 steps
(`handshake.cc:41-235,354-573`):

- **Step 1 (A->B, `handshake.cc:41-46`, `handshake.h:241-253`):** `Ya` (`96`B) `|| PadA` (`0..=511`B random).
- **Step 2 (B->A, `handshake.cc:393-399`):** `Yb` (`96`B) `|| PadB` (`0..=511`B random).
- **Step 3 (A->B, `handshake.cc:87-138`):**
  `HASH('req1' || S)` (`20`B SHA-1) `|| (HASH('req2' || info_hash) XOR HASH('req3' || S))` (`20`B) `||`
  `ENCRYPT(VC || crypto_provide || len(PadC) || PadC || len(IA) || IA)`.
  - `VC = 8 * 0x00` (`handshake.h:154-155`), `crypto_provide` is `u32` BE (`:118`), `len(PadC)` is `u16` BE `0`
    (`:119`), `len(IA)` is `u16` BE `68` (`HandshakeSize`, `:122-123`), `IA` is the `68`B BT handshake
    (`build_handshake_message`, `:707-733`).
- **Step 4 (B->A, `handshake.cc:525-573`):**
  `ENCRYPT(VC || crypto_select || len(PadD) || PadD)` followed by `ENCRYPT2` payload stream (B's `68`B BT handshake
  sent on transition to `AwaitingHandshake`, `:314-321`). `crypto_select` is `u32` BE (`:542`), `len(PadD)` is `u16` BE
  `0` (`:555`).
- **Obfuscated Hash Lookup (`handshake.cc:445-467`, `peer-mgr.cc:103-107`, `torrents.cc:59-70`, `torrent.cc:861`):**
  Each torrent precomputes `obfuscated_hash_ = SHA1("req2" || info_hash)` (`torrent.cc:861`). Responder reads `20`B
  `x_or`, computes `obfuscated_hash = x_or XOR SHA1("req3" || S)`, and scans known torrents via
  `mediator_->torrent_from_obfuscated()` (`torrents.cc:59-70`), requiring `info && info->is_running` (`:458`).

### 1.3 Padding, Resync Scan Bounds & `UB-handshake-101/102`

- **Padding Caps (`handshake.h:145-148,241-252`, `peer-mgr.cc:121-126`):** `PadaMaxlen = PadbMaxlen = PadcMaxlen =`
  `PaddMaxlen = 512`. `send_public_key_and_pad` calls `mediator_->pad(walk, PadMax)` -> `tr_rand_int(512)` (`0..=511`B
  for `PadA`/`PadB`). `PadC` (`handshake.cc:119`) and `PadD` (`:555`) are sent as `0`B (`uint16 = 0`); receivers accept
  `<= 512` (`:487`, `:206`).
- **Resync Scans (`handshake.cc:78-85,143-186,384-431`):**
  - After `96`B `Yb`, `read_yb` sets `pad_b_len_ = read_buffer_size()`, rejects `> 512`, and discards `pad_b_len_`
    (`:80-85`). `read_vc` caches `ENCRYPT(VC)` via responder's `"keyB"` cipher and scans 1 byte at a time while
    `pad_b_len_ <= 512` (`:150-185`); exceeding `512` returns `done(false)`.
  - After `96`B `Ya`, `read_ya` sets `pad_a_len_ = read_buffer_size()`, rejects `> 512`, and discards `pad_a_len_`
    (`:386-391`). `read_pad_a` scans 1 byte at a time for `20`B `SHA1("req1" || S)` while `pad_a_len_ <= 512`
    (`:405-430`); exceeding `512` returns `done(false)`.
  - `read_crypto_provide` (`:474-480`) decrypts `VC` and checks `vc_in == 8 * 0x00`.
- **`UB-handshake-101/102` Truncation (`handshake.h:343-344`, `handshake.cc:80-84,386-390`):** `pad_a_len_` and
  `pad_b_len_` are `uint16_t`. Upstream narrows `size_t read_buffer_size()` into `uint16_t` before checking `> 512`,
  wrapping multiples of `65536`. Rewrite compares `usize <= 512` before any `u16` narrowing.

### 1.4 RC4 Keys, `crypto_provide`/`crypto_select` & Modes

- **Key Derivation & `drop1024` (`upstream/libtransmission/peer-mse.cc:118-134`, `tr-arc4.h:36-64`):**
  `keyA = SHA1("keyA" || S || info_hash)` (`20`B), `keyB = SHA1("keyB" || S || info_hash)` (`20`B). Both initialize
  `tr_arc4` and call `discard(1024)` (`drop1024`). Initiator (`!is_incoming`) encrypts with `keyA` and decrypts with
  `keyB`; responder (`is_incoming`) encrypts with `keyB` and decrypts with `keyA`.
- **Plaintext `IA` Transition (`handshake.cc:227-231,561-568`, `peer-io.h:287-304`, `peer-io.cc:625-645`):** When
  `crypto_select == CryptoProvidePlaintext` (`0x01`), initiator (`read_pad_d`) disables both ciphers right after
  `PadD`; responder (`read_ia`) calls `encrypt_disable()` and `decrypt_disable(ia_len_)` so `IA` (`n_decrypt_remain_`)
  is decrypted before RC4 stops.
- **Bitfields & Modes (`transmission.h:74-79`, `handshake.h:138-139`, `handshake.cc:198-202,252-269,661-700,748-798`):**
  `CryptoProvidePlaintext = 0x01`, `CryptoProvideRC4 = 0x02`.

| Mode (`encryption`) | `provide` | `select` Order | Plain Inbound / Fallback |
|---|---|---|---|
| `0` `TR_CLEAR_PREFERRED` (`allowed`) | `0x01\|0x02` | `[0x01, 0x02]` | Accept plain; plain out |
| `1` `TR_ENCRYPTION_PREFERRED` (`preferred`) | `0x02` | `[0x02, 0x01]` | Accept plain; TCP plain retry |
| `2` `TR_ENCRYPTION_REQUIRED` (`required`) | `0x02` | `[0x02]` | Reject plain; no fallback |

- Outgoing start: `TR_CLEAR_PREFERRED` sends plain 68B BT (`handshake.cc:878-881`), while `PREFERRED`/`REQUIRED`
  send MSE `Ya` (`:873-876`). Mode rules: `crypto_provide()` (`:748-765`), `get_crypto_select()` (`:767-798`), plain
  reject (`:254-258`), plain fallback (`:695-700`). Initiator rejects `(crypto_select & crypto_provide) == 0`
  (`:198-202`); responder rejects `crypto_select == 0` (`:539-548`). Outgoing uTP `AwaitingYb` errors call
  `set_utp_failed` only on `ETIMEDOUT` or `ECONNREFUSED` (`:669-672`); however, `ST_RESET` sets `conn->state = CS_RESET`
  (or `CS_DESTROY` if `CS_FIN_SENT`) **before** the `conn->state == CS_SYN_SENT` check (`utp_internal.cpp:2872-2878`),
  so reset always reports `UTP_ECONNRESET` (`ECONNRESET`, never `ECONNREFUSED`), meaning `set_utp_failed` fires on
  timeout (`ETIMEDOUT`) only. On uTP->TCP retry after `io->reconnect()`, outgoing handshake sends `Ya` again when
  `encryption_mode_ != TR_CLEAR_PREFERRED`, or plain 68B handshake (`retry_plain()`) in `TR_CLEAR_PREFERRED`
  (`handshake.cc:676-685`).

---

## 2. uTP (`upstream/libtransmission/tr-utp.cc`, `upstream/third-party/libutp/`, `peer-io.cc`)

### 2.1 20-Byte v1 Header, Packet Types & Connection IDs

`PacketFormatV1` (`upstream/third-party/libutp/utp_internal.cpp:113-135`, `assert(sizeof == 20)` at `:2743`),
big-endian multi-byte fields:

| Offset | Size | Field | Semantics & Source |
|---|---|---|---|
| `0` | `1`B | `ver_type` | High 4b `type = ver_type >> 4`; low 4b `version = ver_type & 0x0f` (`1`, `:2848-2857`) |
| `1` | `1`B | `ext` | First extension type (`0` = none, `1` = SACK, `2` = ext bits; `:124,1851-1874`) |
| `2..4` | `2`B | `connid` | Connection ID (`uint16_big`, `:126`) |
| `4..8` | `4`B | `tv_usec` | Sender microsecond timestamp (`uint32_big`, `:127`) |
| `8..12` | `4`B | `reply_micro` | Measured one-way delay in microseconds (`uint32_big`, `:128`) |
| `12..16` | `4`B | `windowsize` | Receive window in bytes (`uint32_big`, `:130`) |
| `16..18` | `2`B | `seq_nr` | Packet sequence number (`uint16_big`, `:132`) |
| `18..20` | `2`B | `ack_nr` | Acknowledgment number (`uint16_big`, `:134`) |

- **Packet Types (`utp_internal.cpp:150-157,1787`):** `ST_DATA = 0`, `ST_FIN = 1`, `ST_STATE = 2`, `ST_RESET = 3`,
  `ST_SYN = 4`, `ST_NUM_STATES = 5` (packets with `type >= 5` are dropped).
- **Connection IDs & `ST_SYN` Caps (`utp_internal.cpp:2528-2548,2739,2764-2777,2809-2823,2951-2980`):**
  - Dialer (`utp_connect`): sets random `seq_nr` via `utp_call_get_random` (`:2764`), picks unique 16-bit `conn_seed`,
    sets `conn_id_recv = conn_seed`, `conn_id_send = conn_seed + 1`. `ST_SYN` puts `conn_id_recv` in `connid`
    (`:2777`); other outbound packets place `conn_id_send` (`:780`).
  - Acceptor (`utp_process_udp`): on `ST_SYN` with `id = pf1->connid`, rejects duplicate `(addr, id + 1)` (`:2951`),
    drops incoming `ST_SYN` if `utp_sockets.size() > 3000` (`:2960`), and sets `conn_id_recv = id + 1`,
    `conn_id_send = id` (`:2980`).
  - `ST_RESET` (`LookupAdjacent`, `:2809-2823,2866-2880`): matches `(addr, id)`, `(addr, id + 1)` with `conn_id_send`,
    or `(addr, id - 1)` with `conn_id_send`.

### 2.2 Timers, RTO, Retransmit Caps & Keepalive

- **`25..75ms` Random Single-Shot Timer (`upstream/libtransmission/tr-utp.cc:76,143-177`):** `UtpInterval = 50ms`
  (`:76`). `restart_timer()` (`:143-169`) schedules a single-shot timer with `UtpInterval * 0.5` (`25ms`) to
  `UtpInterval * 1.5` (`75ms`) when `session->allowsUTP()`, or `2s..3s` (`MinInterval = 2s`, `MaxInterval = 3s`,
  `:162-166`) when disabled so closing sockets finish gracefully. `timer_callback` runs `utp_check_timeouts()` and
  calls `restart_timer()`.
- **RTO & Retransmit Caps (`utp_internal.cpp:75,1176-1201,1268-1271,1369-1396,2605-2606,2758-2759`):**
  - Initial `rto = 3000ms`, `rtt_var = 800ms` (`:2605-2606`); `utp_connect` sets `retransmit_timeout = 3000ms`
    (`:2758`).
  - On first-transmission ACK (`ack_packet`, `:1369-1396`): `rtt_var` / `rtt` EWMA (`1/4` var, `1/8` rtt),
    `rto = max(rtt + rtt_var * 4, 1000)` (`1000ms` floor, `:1387`).
  - Timeout (`check_timeouts`, `:1176-1201`): doubles `retransmit_timeout *= 2` (unless MTU probe `ignore_loss`).
    `CS_SYN_RECV` destroys on 1st timeout (`UTP_ETIMEDOUT`, `:1181-1185`); `CS_SYN_SENT` aborts at
    `retransmit_count >= 2` (`:1188-1198`); connected/`CS_FIN_SENT` aborts at `retransmit_count >= 4` (`:1188-1198`).
  - Keepalive: `KEEPALIVE_INTERVAL = 29000ms` (`29s`, `:75,1269-1271`).

### 2.3 MTU Bisection, Variable Peer SACK & LEDBAT

- **MTU Constants (`utp_internal.cpp:58`, `upstream/third-party/libutp/utp_utils.cpp:211-236`):**
  `PACKET_SIZE = 1435` (`utp_internal.cpp:58`), `UDP_IPV4_MTU = 1402` (`1500 - 20 - 8 - 24 - 8 - 2 - 36`,
  `utp_utils.cpp:228`), `UDP_TEREDO_MTU = 1232` (`1280 - 40 - 8`, `:230`). `utp_default_get_udp_mtu()` (`:232-236`)
  returns `UDP_TEREDO_MTU` for `AF_INET6` and `UDP_IPV4_MTU` otherwise. Payload cap is
  `(mtu_last ? mtu_last : mtu_ceiling) - 20` (`utp_internal.cpp:1764-1769`).
- **Binary MTU Probe (`utp_internal.cpp:904-926,1149-1164,1296-1330,1934-1981`):** `mtu_reset()` sets
  `[mtu_floor = 576, mtu_ceiling = get_udp_mtu()]` (`:1323-1325`). Eligible new packets (`mtu_floor < len <=`
  `mtu_ceiling`, `seq_nr != 1`, `mtu_probe_seq == 0`) use `UTP_UDP_DONTFRAG`. ACK of `mtu_probe_seq` sets
  `mtu_floor = mtu_probe_size` (`:1977`); single-probe timeout (`:1149-1161`) or 3 dup-acks of `mtu_probe_seq - 1`
  (`:1934-1942`) sets `mtu_ceiling = mtu_probe_size - 1`. `mtu_search_update()` sets
  `mtu_last = (mtu_floor + mtu_ceiling) / 2` and stops once `mtu_ceiling - mtu_floor <= 16`
  (`mtu_last = mtu_ceiling = mtu_floor`, re-probe in `30 min`, `:1310-1318`).
- **SACK & `MAX_EACK = 128` (`utp_internal.cpp:137-142,788-823,1446-1620,1836-1875,1991-1994,2293-2295`):**
  - Outbound (`send_ack`, `:788-823`): sent only when `reorder_count != 0 && state < CS_GOT_FIN` (never on `synack`);
    emits `ext = 1`, `ext_next = 0`, `ext_len = 4`, `acks[0..3]` (32-bit mask up to `min(30, inbuf.size())` bits) where
    bit `i` in `acks[i/8]` LSB-first (`1 << (i & 7)`) marks `ack_nr + 2 + i`.
  - Inbound extension loop (`:1836-1875`): parses `ext_next = data[-2]`, `ext_len = data[-1]`, bounds-checked against
    `packet_end - data`. `case 1` records `selack_ptr = data` for **any** valid `ext_len` (never assume `4`B); `case 2`
    requires `ext_len == 8`. Passes `selack_ptr` and `selack_ptr[-1]` to `selective_ack_bytes` (`:1991-1994`) and
    `selective_ack` (`:1448-1565,2293-2295`), scanning reverse `len*8 - 1 ..= 0`, using `MAX_EACK = 128`, and resending
    `<= 4` pkts (`:1613`).
- **LEDBAT (`utp_internal.h:42`, `utp_internal.cpp:44-65,1622-1717`):** `CCONTROL_TARGET = 100 * 1000` us (`100ms`),
  `MAX_CWND_INCREASE_BYTES_PER_RTT = 3000`, `CUR_DELAY_SIZE = 3`, `DELAY_BASE_HISTORY = 13` min,
  `MAX_WINDOW_DECAY = 100`ms, `MIN_WINDOW_SIZE = 10`, `DUPLICATE_ACKS_BEFORE_RESEND = 3`. Slow start exits at
  `ssthresh` or `our_delay > 0.9 * target` (`:1698-1710`); clock drift `< -200000` adds
  `(-clock_drift - 200000) / 7` penalty (`:1654-1657`). Gain (`:1670-1690`):
  `scaled_gain = 3000 * (min(bytes_acked, max_window) / max(max_window, bytes_acked)) * (off_target / target)`,
  clamped to `0` if `scaled_gain > 0` and `> 1000ms` since `last_maxed_out_window`.

### 2.4 `utp_read_drained()` & `UB-peer_io-001` (`peer-io.cc:455-458,731-770`, `peer-socket.cc:113-130`)

- `tr_peerIo::utp_init` sets `UTP_RCVBUF = RcvBuf` (`256 KiB`, `peer-io.h:313`, `peer-io.cc:731`). `UTP_ON_READ` appends
  to `inbuf_`, runs `can_read_wrapper(args->len)`, and calls `utp_read_drained(args->socket)` (`peer-io.cc:748-755`)
  so libutp re-opens the receive window via `UTP_GET_READ_BUFFER_SIZE` (`:760-770`).
- **`UB-peer_io-001`:** When `can_read_wrapper` stops under bandwidth limits (`peer-io.cc:385-386`), buffered bytes stay
  in `inbuf_`. On the next `500ms` bandwidth pulse, `try_read` calls `can_read_wrapper(n_read)` (`:455-458`, with
  `n_read == 0` from `peer-socket.cc:113-130`) and drains `inbuf_` **without** calling `utp_read_drained()`. The remote
  sender stalls with `windowsize == 0` until libutp's `15s` `zerowindow_time` reset (`utp_internal.cpp:2156-2158`). The
  rewrite calls `utp_read_drained()` after bandwidth-pulse drains too.

---

## 3. Peer Wire Framing, Message IDs & Length Rules (`peer-msgs.cc:70-96,760-797`)

- **BT Handshake Reserved Bits (`handshake.h:111-118`, `handshake.cc:718-724`):** `8`B (`64`-bit) `tr_bitfield` flags
  after `HandshakeName`: sets `LtepFlag = 43` and `FextFlag = 61`, plus `DhtFlag = 63` when `mediator_->allows_dht()`.
- **Framing & Length Validation (`peer-msgs.cc:70-96,760-797`):** `<4B BE len><1B id><payload>` (`len == 0` = keepalive;
  `len` includes `1`B `id`). `is_message_length_correct()` accepts only:

| Message IDs | Length Rule (`uint32_t len`) | Notes |
|---|---|---|
| `0` `Choke`, `1` `Unchoke`, `2` `Interested`, `3` `NotInterested` | `len == 1` | Header byte only |
| `14` `FextHaveAll`, `15` `FextHaveNone` | `len == 1` | Fast-ext empty payload |
| `4` `Have`, `13` `FextSuggest`, `17` `FextAllowedFast` | `len == 5` | `1`B ID + `u32` BE piece index |
| `5` `Bitfield` | `!tor.has_metainfo() \|\| len == 1 + ((piece_count + 7) / 8)` | Exact byte-padded bitfield |
| `6` `Request`, `8` `Cancel`, `16` `FextReject` | `len == 13` | `1`B ID + `3 x u32` (`idx,off,len`) |
| `7` `Piece` | `(len - 9) <= BlockSize` (`16384`B) | `uint32` wrap rejects `len < 9` |
| `9` `DhtPort` | `len == 3` | `1`B ID + `u16` BE UDP port |
| `20` `Ltep` | `len >= 2` | `1`B ID + `1`B LTEP ext ID + payload |
| Any other ID | Rejected (`false`) | Unrecognized message ID |
