#!/usr/bin/env python3
"""Add an IPv4 default route via the address of HOST (default: tracker) inside this container. Needs CAP_NET_ADMIN.
Python 3 standard library only (rtnetlink by hand: the images have no `ip`).

Why: libtransmission decides whether it may send UDP (UDP trackers, uTP, DHT) by connect()ing a UDP socket to a public
address (91.121.74.28:6969) to learn its source address (ip-cache.cc get_global_source_address). On a Docker network
with internal: true there is no default route, connect() fails, the daemon logs "Couldn't obtain source address in any IP
protocol, no network connections possible" and tr_udp_core::sendto() silently drops every UDP datagram to a non-loopback
destination (tr-udp.cc:300). Nothing is sent by connect(); the gateway chosen here is the tracker container, which does
not forward, so no packet can leave the swarm network even if a daemon tried.
"""
import os
import socket
import struct
import sys
import time

host = sys.argv[1] if len(sys.argv) > 1 else "tracker"
# HK-26: at stack start the container may run before the stack's DNS knows the peer name (gaierror "Temporary failure in
# name resolution"). Poll getaddrinfo until it resolves or the deadline passes (ADDROUTE_DNS_DEADLINE seconds, default 60),
# then fail with a clear message. No fixed sleep: the first successful lookup proceeds at once.
deadline = time.monotonic() + float(os.environ.get("ADDROUTE_DNS_DEADLINE", "60"))
while True:
    try:
        addr = socket.getaddrinfo(host, None, socket.AF_INET, socket.SOCK_STREAM)[0][4][0]
        break
    except socket.gaierror as e:
        if time.monotonic() >= deadline:
            print("addroute: cannot resolve %r before the deadline: %s" % (host, e), file=sys.stderr)
            sys.exit(1)
        time.sleep(0.2)
gw = socket.inet_aton(addr)
RTM_NEWROUTE, NLM_F_REQUEST, NLM_F_ACK, NLM_F_EXCL, NLM_F_CREATE = 24, 1, 4, 0x200, 0x400
rtmsg = struct.pack("BBBBBBBBI", socket.AF_INET, 0, 0, 0, 254, 3, 0, 1, 0)  # family dst_len src_len tos table proto scope type flags
attr = struct.pack("HH", 8, 5) + gw                                       # RTA_GATEWAY
body = rtmsg + attr
hdr = struct.pack("IHHII", 16 + len(body), RTM_NEWROUTE, NLM_F_REQUEST | NLM_F_ACK | NLM_F_CREATE | NLM_F_EXCL, 1, 0)
s = socket.socket(socket.AF_NETLINK, socket.SOCK_RAW, 0)
s.bind((0, 0))
s.send(hdr + body)
resp = s.recv(4096)
err = struct.unpack("i", resp[16:20])[0]
if err not in (0, -17):  # -17 EEXIST: already there
    print("addroute: failed, errno %d" % -err)
    sys.exit(1)
print("default route via %s (%s) installed" % (host, socket.inet_ntoa(gw)))
