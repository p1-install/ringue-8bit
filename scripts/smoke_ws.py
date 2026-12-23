#!/usr/bin/env python3
"""RFC6455 WebSocket smoke test for ringue-server v3 (52-byte packets, roles, FX events, ping/pong)."""
import base64
import json
import os
import socket
import struct
import time


def ws_connect(port: int):
    s = socket.create_connection(("127.0.0.1", port), timeout=5)
    key = base64.b64encode(os.urandom(16)).decode()
    req = (
        f"GET / HTTP/1.1\r\n"
        f"Host: 127.0.0.1:{port}\r\n"
        f"Upgrade: websocket\r\n"
        f"Connection: Upgrade\r\n"
        f"Sec-WebSocket-Key: {key}\r\n"
        f"Sec-WebSocket-Version: 13\r\n\r\n"
    )
    s.sendall(req.encode())
    buf = b""
    while b"\r\n\r\n" not in buf:
        buf += s.recv(1024)
    assert b"101 Switching Protocols" in buf, buf
    return s


def ws_send_text(s, text: str):
    data = text.encode()
    mask = os.urandom(4)
    head = bytearray([0x81])
    if len(data) < 126:
        head.append(0x80 | len(data))
    else:
        head.append(0x80 | 126)
        head.extend(struct.pack("!H", len(data)))
    head.extend(mask)
    masked = bytes(b ^ mask[i % 4] for i, b in enumerate(data))
    s.sendall(head + masked)


def ws_recv(s):
    head = s.recv(2)
    if len(head) < 2:
        return None
    op = head[0] & 0x0F
    ln = head[1] & 0x7F
    if ln == 126:
        ln = struct.unpack("!H", s.recv(2))[0]
    data = b""
    while len(data) < ln:
        data += s.recv(ln - len(data))
    return op, data


def main():
    port = int(os.environ.get("PORT", "8089"))
    c1 = ws_connect(port)
    c2 = ws_connect(port)
    c3 = ws_connect(port)

    ws_send_text(c1, json.dumps({"t": "join", "room": "TEST", "name": "ALICE", "role": "p1"}))
    ws_send_text(c2, json.dumps({"t": "join", "room": "TEST", "name": "BOB", "role": "p2"}))
    ws_send_text(c3, json.dumps({"t": "join", "room": "TEST", "name": "CAROL", "role": "spec"}))
    ws_send_text(c1, json.dumps({"t": "ping", "ts": 123456}))

    roles = {}
    bins = 0
    proto_ver = 0
    got_pong = False
    t0 = time.time()
    for s in (c1, c2, c3):
        s.settimeout(0.5)

    while time.time() - t0 < 2.2:
        for name, s in (("c1", c1), ("c2", c2), ("c3", c3)):
            try:
                f = ws_recv(s)
                if not f:
                    continue
                op, data = f
                if op == 1:
                    msg = json.loads(data.decode())
                    if msg.get("t") == "role":
                        roles[name] = msg["role"]
                    elif msg.get("t") == "pong" and msg.get("ts") == 123456:
                        got_pong = True
                elif op == 2 and len(data) >= 52:
                    bins += 1
                    proto_ver = data[39]
            except socket.timeout:
                pass
        if bins >= 2 and len(roles) == 3 and got_pong:
            break

    print("Roles:", roles, "Binary v3 snapshots:", bins, "proto:", proto_ver, "pong:", got_pong)
    assert roles == {"c1": "p1", "c2": "p2", "c3": "spec"}, roles
    assert bins >= 1 and proto_ver == 3, f"Bad v3 snapshot! bins={bins} proto={proto_ver}"
    assert got_pong, "Missing ping/pong echo!"

    ws_send_text(c3, json.dumps({"t": "emote", "e": 2}))
    # Wait until the server finishes the 1.45s intro and enters Fight (state == 2)
    t_fight = time.time()
    in_fight = False
    while time.time() - t_fight < 3.0:
        try:
            f = ws_recv(c2)
            if f and f[0] == 2 and len(f[1]) >= 52 and f[1][0] == 2:
                in_fight = True
                break
        except socket.timeout:
            pass
    assert in_fight, "Room never transitioned from Intro to Fight!"

    ws_send_text(c1, json.dumps({"t": "input", "a": 8, "d": 1}))  # Body L (0.16s PvP windup)
    ev_seq = 0
    t1 = time.time()
    while time.time() - t1 < 1.2:
        try:
            f = ws_recv(c2)
            if f and f[0] == 2 and len(f[1]) >= 52 and f[1][40] > 0:
                ev_seq = f[1][40]
                break
        except socket.timeout:
            pass
    print("FX event seq received by P2:", ev_seq)
    assert ev_seq > 0, "Expected FX event seq > 0 after P1 body shot!"
    for s in (c1, c2, c3):
        s.close()
    print("MULTIPLAYER v3 SMOKE TEST PASSED!")


if __name__ == "__main__":
    main()
