//! Isolated default-route injection and environment-rejection helpers for privacy-netns.

use std::time::Duration;

use crate::oracle;
use crate::privacy_netns::docker::{Fixture, Result, docker, exit_code, fail, product_image};

const DEFAULT_ROUTE_SCRIPT: &str = "\
import socket, struct, sys
gw = socket.inet_aton(sys.argv[1])
attr = struct.pack('=HH4s', 8, 5, gw)
rtm = struct.pack('=BBBBBBBBI', 2, 0, 0, 0, 254, 3, 0, 1, 0)
hdr = struct.pack('=IHHII', 16 + len(rtm) + len(attr), 24, 0x0505, 1, 0)
s = socket.socket(socket.AF_NETLINK, socket.SOCK_RAW, 0)
s.bind((0, 0))
s.sendto(hdr + rtm + attr, (0, 0))
resp = s.recv(4096)
_, mtype, _, _, _ = struct.unpack_from('=IHHII', resp, 0)
err, = struct.unpack_from('=i', resp, 16)
assert mtype == 2 and err == 0, f'netlink err={err} type={mtype}'
";

/// Installs an isolated IPv4 default route pointing to the fixture stub inside `daemon`'s netns
/// so NAT-PMP/PCP gateway discovery reads a real `/proc/net/route` default entry without granting
/// `NET_ADMIN` to the daemon container itself.
pub(crate) fn add_default_route(fixture: &Fixture, daemon: &str, gateway: &str) -> Result<()> {
    let net_arg = format!("container:{daemon}");
    docker(&[
        "run",
        "--rm",
        "--pull=never",
        "--platform",
        fixture.reference_platform(),
        "--network",
        &net_arg,
        "--cap-drop",
        "ALL",
        "--cap-add",
        "NET_ADMIN",
        "--security-opt",
        "no-new-privileges",
        "--entrypoint",
        "/usr/bin/python3",
        oracle::REFERENCE_IMAGE,
        "-c",
        DEFAULT_ROUTE_SCRIPT,
        gateway,
    ])?;
    Ok(())
}

pub(crate) fn reject_environment(fixture: &mut Fixture, value: &str) -> Result<()> {
    let prod_platform = fixture.product_platform().to_owned();
    let id = fixture.create(
        &[
            "--platform",
            &prod_platform,
            "--network",
            "none",
            "--env",
            "TR_PRIVACY_PROFILE=vpn-strict",
            "--env",
            value,
        ],
        &product_image(),
        &[],
    )?;
    docker(&["start", &id])?;
    if exit_code(&id, Duration::from_secs(12))? != "1" {
        return Err(fail("invalid privacy configuration was accepted"));
    }
    Ok(())
}
