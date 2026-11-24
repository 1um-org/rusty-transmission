# HK-35 part 2: IPv4-mapped whitelist and IPv6 loopback tests with working IPv6

New = 9cfddafc (new HTTP server), old = 94740e65 (evhttp). Filter `rw31d_` (new 216 tests, old 156 + 1 ignored), debug build, --nocapture, --test-threads=1.

## Tests that skip in the standard container (only `lo`; getaddrinfo("::", AI_ADDRCONFIG) fails)
- tests::rw31d_access::a48_ip_whitelist_matches_ipv4_mapped_peer: "no IPv4-mapped connection to a listener on `::`, skipped" (new and old)
- tests::rw31d_web_listener::w18_ipv6_loopback_bind_address: "this host has no IPv6 loopback, skipped" (new and old)
(w11 skips for an unrelated reason, a system web directory; it did not skip here.) Files: skips-standard-{new,old}.txt, std-{new,old}.log.

## Container with IPv6 (docker network swb-v6, fd42:b103::/64, no cap, no sysctl needed)
Inside: /proc/net/if_inet6 lists fd42b103...0002 on eth0 and a fe80 link-local; getaddrinfo('::',0,AI_PASSIVE|AI_ADDRCONFIG) returns three AF_INET6 results.

| test | standard (old/new) | IPv6 old | IPv6 new |
|---|---|---|---|
| a48 | skip / skip | ok, no skip line | ok, no skip line |
| w18 | skip / skip | ok, no skip line | ok, no skip line |

Whole filter under IPv6: old 156 passed, 0 failed; new 216 passed, 0 failed. No skip line printed by either. No DIFFERENCE between old and new. Neither test prints response lines (they only assert), so the compared evidence is pass/no-skip. Logs: ipv6-{old,new}.log.
Side observation: suite wall time under swb-v6 was much longer (new 2580 s vs 355 s standard; old 1783 s vs 292 s); cause not investigated (likely network/bridge latency or ::1/connect retries), tests still pass.

## What G0's container needs for permanent IPv6 (record only; scripts/dev.sh unchanged)
- Create once: `docker network create --ipv6 --subnet fd42:b103::/64 <name>` (a ULA subnet; any fdXX::/64 works) and add `--network <name>` to the `docker run` in scripts/dev.sh (or `networks:` with `enable_ipv6: true` and an `ipam` subnet in compose).
- Docker Desktop's default bridge has no IPv6 address, which is why the standard container has only `lo`. No `--cap-add`, no `--privileged` and no sysctl were needed here (disable_ipv6 was already 0).
- Alternative: set `{"ipv6": true, "fixed-cidr-v6": "fd00::/80"}` in the Docker daemon config (needs a daemon restart; changes every container).
- Caveat: a user-defined network is per-name; parallel runs share the subnet (fine), and the cost seen above (slower runs) should be measured before adopting it for G0.
