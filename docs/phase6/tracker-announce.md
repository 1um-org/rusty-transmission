# D-603 tracker announce analysis

Source: `ci-logs/real-torrent-20261116-091545.log` (182 lines). Torrent: Sintel, infohash `08ada5a7a6183aae1e09d831df6748d566095a10`. Read-only analysis; no download, no network.

## 1. Tracker URLs in the torrent

The log shows only the primary `announce` (line 5):

- `announce=udp://tracker.leechers-paradise.org:6969` (line 5; also line 9 `tracker=udp://tracker.leechers-paradise.org:6969`)

The full tier list is not logged. Decoding the committed `tools/realtorrent/sintel.torrent` locally (bencode, no network) gives:

| Tier | URL | Scheme / host / port |
|---|---|---|
| 1 | `udp://tracker.leechers-paradise.org:6969` | udp / tracker.leechers-paradise.org / 6969 |
| 2 | `udp://tracker.coppersurfer.tk:6969` | udp / tracker.coppersurfer.tk / 6969 |
| 3 | `udp://tracker.opentrackr.org:1337` | udp / tracker.opentrackr.org / 1337 |
| 4 | `udp://explodie.org:6969` | udp / explodie.org / 6969 |
| 5 | `udp://tracker.empire-js.us:1337` | udp / tracker.empire-js.us / 1337 |
| 6 | `wss://tracker.btorrent.xyz` | wss / tracker.btorrent.xyz / 443 (default) |
| 7 | `wss://tracker.openwebtorrent.com` | wss / tracker.openwebtorrent.com / 443 (default) |
| 8 | `wss://tracker.fastcast.nz` | wss / tracker.fastcast.nz / 443 (default) |

Web seed (`url-list`): `https://webtorrent.io/torrents/` (https, host webtorrent.io, port 443). The script comment (`scripts/real-torrent.sh` line 15) describes it as HTTP; the decoded torrent says https.

No http:// or https:// tracker exists in the torrent. All UDP trackers are IPv4/IPv6 udp; no wss tracker appears in either daemon's log.

## 2. Rust daemon (`=== rust`, log lines 90-179)

Tracker lines, all from the daemon log (lines 162-173):

- L162: `WRN tracker.leechers-paradise.org:6969 Couldn't look up 'tracker.leechers-paradise.org:6969' in IPv6: No address associated with hostname (-5) (announcer_udp.rs:1857)`
- L163: `WRN tracker.opentrackr.org:1337 Couldn't look up 'tracker.opentrackr.org:1337' in IPv6: No address associated with hostname (-5) (announcer_udp.rs:1857)`
- L164: `WRN tracker.coppersurfer.tk:6969 Couldn't look up 'tracker.coppersurfer.tk:6969' in IPv6: No address associated with hostname (-5) (announcer_udp.rs:1857)`
- L166: `WRN Sintel at tracker.leechers-paradise.org:6969 Announce error: IPv4 connection failed (Retrying in 307 seconds) (udp://tracker.leechers-paradise.org:6969) (announcer.rs:2117)`
- L167: `WRN Sintel at tracker.coppersurfer.tk:6969 Announce error: IPv4 connection failed (Retrying in 353 seconds) (udp://tracker.coppersurfer.tk:6969) (announcer.rs:2117)`
- L168: `WRN Sintel at explodie.org:6969 Announce error: IPv4 connection failed (Retrying in 332 seconds) (udp://explodie.org:6969) (announcer.rs:2117)`
- L169: `WRN Sintel at tracker.empire-js.us:1337 Announce error: IPv4 connection failed (Retrying in 354 seconds) (udp://tracker.empire-js.us:1337) (announcer.rs:2117)`
- L170: `WRN Sintel at tracker.leechers-paradise.org:6969 Announce error: IPv4 connection failed (Retrying in 1809 seconds) (udp://tracker.leechers-paradise.org:6969) (announcer.rs:2117)`
- L171: `WRN Sintel at tracker.coppersurfer.tk:6969 Announce error: IPv4 connection failed (Retrying in 1815 seconds) (udp://tracker.coppersurfer.tk:6969) (announcer.rs:2117)`
- L172: `WRN Sintel at explodie.org:6969 Announce error: IPv6 connection failed (Retrying in 20 seconds) (udp://explodie.org:6969) (announcer.rs:2117)`
- L173: `WRN Sintel at tracker.empire-js.us:1337 Announce error: IPv4 connection failed (Retrying in 1830 seconds) (udp://tracker.empire-js.us:1337) (announcer.rs:2117)`

Per tracker (Rust):

- tracker.leechers-paradise.org:6969: 3 announce errors (IPv6 lookup fail L162; IPv4 connection failed L166, L170).
- tracker.coppersurfer.tk:6969: IPv6 lookup fail L164; IPv4 connection failed L167, L171.
- explodie.org:6969: IPv4 connection failed L168; IPv6 connection failed L172. Rust-only tracker in the log.
- tracker.empire-js.us:1337: IPv4 connection failed L169, L173.
- tracker.opentrackr.org:1337: IPv6 lookup fail L163 only; no announce error line.
- wss trackers: no log lines.

No announce success line exists in the Rust log. Transmission logs errors at WRN level; successes are not logged at this level, so no success line is not proof of no success. The RPC tracker stats (`lastAnnounceSucceeded`, seeder/leecher counts) are not captured by the script (no `trackerStats` field is requested in `tools/realtorrent/rt_driver.py` lines 322-324), so they are not in the log.

Peer sources: the log does not name the source. The script enables DHT=1, PEX=1, UTP=1, LPD=0 (`scripts/real-torrent.sh` lines 16, 44, 76). Every tracker announce failed, so tracker is not a source of peers in this run. Peers counted in the progress lines (`peers=` is `peers_connected`, separate from `webseeds_sending=`) came from DHT and/or PEX, which the log does not confirm. The web seed (`webseeds_sending=1` on several samples) supplied data separately.

## 3. C++ reference daemon (`=== ref`, log lines 7-89)

Tracker lines, all from the daemon log (lines 74-83):

- L74: `WRN tracker.leechers-paradise.org:6969 Couldn't look up 'tracker.leechers-paradise.org:6969' in IPv6: No address associated with hostname (-5) (announcer-udp.cc:883)`
- L75: `WRN tracker.coppersurfer.tk:6969 Couldn't look up 'tracker.coppersurfer.tk:6969' in IPv6: No address associated with hostname (-5) (announcer-udp.cc:883)`
- L76: `WRN tracker.opentrackr.org:1337 Couldn't look up 'tracker.opentrackr.org:1337' in IPv6: No address associated with hostname (-5) (announcer-udp.cc:883)`
- L78: `WRN Sintel at tracker.leechers-paradise.org:6969 Announce error: IPv4 connection failed (Retrying in 359 seconds) (udp://tracker.leechers-paradise.org:6969) (announcer.cc:909)`
- L79: `WRN Sintel at tracker.coppersurfer.tk:6969 Announce error: IPv4 connection failed (Retrying in 309 seconds) (udp://tracker.coppersurfer.tk:6969) (announcer.cc:909)`
- L80: `WRN Sintel at tracker.empire-js.us:1337 Announce error: IPv4 connection failed (Retrying in 316 seconds) (udp://tracker.empire-js.us:1337) (announcer.cc:909)`
- L81: `WRN Sintel at tracker.leechers-paradise.org:6969 Announce error: IPv4 connection failed (Retrying in 1814 seconds) (udp://tracker.leechers-paradise.org:6969) (announcer.cc:909)`
- L82: `WRN Sintel at tracker.coppersurfer.tk:6969 Announce error: IPv4 connection failed (Retrying in 1813 seconds) (udp://tracker.coppersurfer.tk:6969) (announcer.cc:909)`
- L83: `WRN Sintel at tracker.empire-js.us:1337 Announce error: IPv4 connection failed (Retrying in 1826 seconds) (udp://tracker.empire-js.us:1337) (announcer.cc:909)`

Per tracker (ref):

- tracker.leechers-paradise.org:6969: IPv6 lookup fail L74; IPv4 connection failed L78, L81.
- tracker.coppersurfer.tk:6969: IPv6 lookup fail L75; IPv4 connection failed L79, L82.
- tracker.empire-js.us:1337: IPv4 connection failed L80, L83.
- tracker.opentrackr.org:1337: IPv6 lookup fail L76 only; no announce error line.
- explodie.org:6969: no line in the ref log.
- wss trackers: no log lines.

No announce success line. Same caveat as Rust: success is not logged at this level, and RPC tracker stats were not captured.

Peer sources for ref: same as Rust, not named in the log. Peers came from DHT and/or PEX (script settings, not log evidence). Web seed supplied `webseeds_sending=1` on several samples.

## 4. Verdict

**(a) Both daemons fail identically at the tracker level.** Every UDP tracker that either daemon logs shows `IPv4 connection failed` (plus IPv6 lookup failures). Both daemons used the same set of UDP trackers: leechers-paradise, coppersurfer, empire-js. The only tracker that appears in Rust but not in ref is explodie.org:6969, and it is also an announce failure (IPv4 and IPv6). Those two differences do not change the verdict. There is no Rust-only failure.

Download outcome: both daemons completed. Both reached 100 percent and both passed SHA-256 comparison of all 11 files (lines 46-56 for ref, 134-144 for rust, and line 181: `compared 11 files: SHA-256 identical between ref and rust`). The tracker failure did not block the download on either side.

Schemes affected: `udp` only (all failing trackers are udp://). The three `wss://` trackers are never logged by either daemon, so their status is undeterminable from this log. The `https://` web seed was not affected.

Undeterminable from the log: whether any tracker ever answered (no success lines; no RPC `trackerStats`); whether DHT/PEX/LPD produced the peers (no source logged); and whether the wss trackers were attempted at all.

## 5. Progress samples and completion

Ref (lines 12-33):
- last sample L32: `12:17:33 progress  99.6% downloading t= 105.9s peers=50 (sending 39) webseeds_sending=0 down=33 kB/s have=128515959 err=0`
- L33: `12:17:35 CHECK ok   reached-100-percent: in 108.5s (deadline 1800s)`

Rust (lines 95-120):
- last sample L120: `12:20:04 progress  99.7% downloading t= 131.3s peers=49 (sending 41) webseeds_sending=0 down=8 kB/s have=128515959 err=0`
- L121: `12:20:09 CHECK ok   reached-100-percent: in 135.8s (deadline 1800s)`

Note: the printed percent (99.6 / 99.7) does not equal have/total. `have_valid=128515959` over `total=129302391` is 99.39 percent. The driver prints `percent_done` (`tools/realtorrent/rt_driver.py` line 355), which counts downloaded bytes including partial pieces, while `have` is verified bytes. The percent is therefore not the verified-bytes figure. Completion is decided by `haveValid=total` and SHA-256, not by the percent column.

haveValid/total:
- ref L38: `12:17:36 CHECK ok   haveValid=total: 129302391 of 129302391`
- rust L126: `12:20:09 CHECK ok   haveValid=total: 129302391 of 129302391`

Other completion checks (both): `percentDone=1: 1.0`, `error=0: 0`, `corruptEver=0`, `verify-finished: seeding`.

## Appendix: key lines

- L5: `# torrent: infohash=08ada5a7a6183aae1e09d831df6748d566095a10 name='Sintel' files=11 total=129302391 bytes piece=131072 announce=udp://tracker.leechers-paradise.org:6969 webseeds=1`
- L58: `RESULT impl=ref ok=True`
- L146: `RESULT impl=rust ok=True`
- L182: `REAL-TORRENT PASS`
