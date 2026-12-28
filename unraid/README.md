# Unraid templates

- `rusty-vpn-sidecar.xml`: the WireGuard sidecar; install it first.
- `rusty-transmission.xml`: the daemon, which joins the sidecar's network.

Keep `--stop-timeout=60` in the daemon template's Extra Parameters. After applying the template, verify the effective setting with [the Tower deploy check](../telemetry/tower-deploy-check.sh).

## Debugging

### More detail in the log

Set the container variable `TR_SETTING_MESSAGE_LEVEL=5` (debug) and restart the container. The default is 4 (info).
Set it back when done: level 5 is verbose.

### Read the log before restarting

The log survives a restart of the same container but is lost when Unraid recreates it (update or template edit).
Read it first:

```sh
docker logs --tail 300 rusty-transmission
```

A crash prints one block from `transmission-daemon panic report` to `end of panic report`. It holds the version,
the commit, the message, the source `file:line`, `load_base=0x...` and a backtrace of raw addresses
(`N: 0x... - <unknown>`). Copy the whole block into the bug report.

**Warning:** with `--logfile /config/daemon.log` the daemon's normal log goes only to that file and no longer to
`docker logs`. Panic reports are written to both.

### Turn backtrace addresses into source lines

The image ships a stripped binary. The matching debug symbols are uploaded by the publish workflow as the
artifact `transmission-daemon-sha-<7 chars>-<arch>.debug` of the run for the image's commit (kept 90 days).
The commit is in the report and in the image label `org.opencontainers.image.revision`.

1. Download the artifact for that commit and arch from the repository's Actions page, and unzip it to get
   `transmission-daemon.debug`.
2. For each frame, subtract `load_base` from the address and resolve the result. In bash:

   ```sh
   addr2line -f -C -i -e transmission-daemon.debug $(printf '0x%x' $((0x55d0c0a01234 - 0x55d0c09fe000)))
   ```

   Frames after `0:` are return addresses: if a line looks one call too late, subtract 1 more.
   `addr2line` ships with binutils, and in the `rust:1.100.0-trixie` image. A `.debug` file only matches the
   binary with the same GNU Build-ID (`readelf -n`); a wrong one gives `??:0` or wrong lines.
