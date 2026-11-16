# V6: IPv6 (`[::1]`) RPC acceptance, Rust daemon vs C++ reference

## Question

With the same settings, does the C++ reference daemon (`rusty-transmission/reference:4.1.4`) accept RPC connections on `[::1]` while the Rust daemon (`rusty-transmission/transmission:arm64`) does not?

## Verdict

**SAME.** Neither daemon accepts RPC on `[::1]:9091` with the shared settings. Both accept on `127.0.0.1:9091`. Both listen only on IPv4 `0.0.0.0:9091` because `rpc-bind-address` is `0.0.0.0`.

## Method

Local Docker only, containers prefixed `p5-v6-`, removed afterwards. Both daemons were started from the same `settings.json`, copied from the Rust container after its first start. Only the download, incomplete and watch dirs were changed, to `/tmp/v6/{complete,incomplete,watch}`, which exist in the reference container. Nothing else in the settings was modified.

### 1. Rust daemon

```
docker run -d --name p5-v6-rs rusty-transmission/transmission:arm64
# after ~10 s: status "Up (healthy)"

docker exec p5-v6-rs transmission-remote '[::1]:9091' -l
# stdout/stderr: Unable to send request to 'http://[::1]:9091:9091/transmission/rpc/': URL using bad/illegal format or missing URL
# exit=1

docker exec p5-v6-rs transmission-remote 127.0.0.1:9091 -l
#     ID    Done       Have  ETA              Up      Down  Ratio  Status       Name
# Sum:                 None                  0.0       0.0
# exit=0

docker exec p5-v6-rs transmission-remote "[::1]" -l
# Unable to send request to 'http://[::1]:9091/transmission/rpc/': Could not connect to server
# exit=1
```

Settings and host state in the Rust container:

```
"rpc-bind-address": "0.0.0.0"
"rpc-port": 9091
"rpc-enabled": true
"rpc-whitelist": "127.0.0.1,::1"
"rpc-whitelist-enabled": false
"bind-address-ipv6": ""
"bind-address-ipv4": ""

/proc/net/if_inet6:  00000000000000000000000000000001 01 80 10 80 lo
/proc/sys/net/ipv6/conf/all/disable_ipv6: 0
/proc/net/tcp   listeners: 0.0.0.0:9091 (0x2383), 0.0.0.0:51413
/proc/net/tcp6  listeners: [::]:51413 only (no 9091)
```

IPv6 is enabled in the container (`::1` on `lo`). The Rust RPC socket is IPv4-only.

### 2. Reference daemon

Settings: the same `settings.json` as above, with only the three dirs changed to `/tmp/v6/...`.

```
docker run -d --name p5-v6-ref -v <scratch>/v6cfg:/cfg \
  --entrypoint transmission-daemon rusty-transmission/reference:4.1.4 -f -g /cfg
# log: Listening for RPC and Web requests on '0.0.0.0:9091'

docker exec p5-v6-ref transmission-remote '[::1]:9091' -l
# Unable to send request to 'http://[::1]:9091:9091/transmission/rpc/': URL using bad/illegal format or missing URL
# exit=1

docker exec p5-v6-ref transmission-remote 127.0.0.1:9091 -l
#     ID    Done       Have  ETA              Up      Down  Ratio  Status       Name
# Sum:                 None                  0.0       0.0
# exit=0

docker exec p5-v6-ref transmission-remote "[::1]" -l
# Unable to send request to 'http://[::1]:9091/transmission/rpc/': Could not connect to server
# exit=1
```

Listeners in the reference container: `/proc/net/tcp` shows `0.0.0.0:9091` and `0.0.0.0:51413`. `/proc/net/tcp6` shows `[::]:51413` only, so no IPv6 RPC socket.

## Notes

- The `'[::1]:9091'` form fails on both sides before any connection is attempted. `transmission-remote` 4.1.4 (identical version string in both images) builds the URL as `http://[::1]:9091:9091/...`. This is a client-side host:port parsing issue, the same in both images, and does not reflect daemon behaviour. The `"[::1]"` form (no port) is the one that performs a real connection attempt, and it is refused by both daemons with "Could not connect to server".
- The conditional rerun with `rpc-bind-address` `::` was not needed. The first comparison showed no difference between the two daemons.
- The reference container logged a watch-dir error on its first start because `/tmp/v6/watch` did not yet exist. Creating it and restarting resolved this. It does not affect the RPC result.
