#!/usr/bin/env python3
"""Report which process creates, deletes or renames entries directly in /dev.

A diagnostic for the cloud sandbox, where everything runs as root and
/dev/null was twice found replaced by an ordinary file (see
docs/research/linux-dev-environment.md). Run it in the background and read the
log when it happens again:

    python3 tools/sandbox/dev-node-watch.py /tmp/dev-node-watch.log &

It needs root: fanotify for the events (which carry the acting PID), and the
kernel's process connector to remember the command lines of processes that
have already exited by the time the event is read.
"""
import ctypes
import os
import struct
import sys
import time

libc = ctypes.CDLL(None, use_errno=True)

FAN_CLASS_NOTIF = 0x0
FAN_REPORT_FID = 0x200
FAN_REPORT_DIR_FID = 0x400
FAN_REPORT_NAME = 0x800
FAN_REPORT_DFID_NAME = FAN_REPORT_DIR_FID | FAN_REPORT_NAME
FAN_MARK_ADD = 0x1
FAN_CREATE = 0x100
FAN_DELETE = 0x200
FAN_MOVED_FROM = 0x40
FAN_MOVED_TO = 0x80
FAN_ONDIR = 0x40000000
FAN_EVENT_ON_CHILD = 0x08000000
AT_FDCWD = -100

fd = libc.fanotify_init(FAN_CLASS_NOTIF | FAN_REPORT_DFID_NAME, os.O_RDONLY)
if fd < 0:
    sys.exit(f"fanotify_init: {os.strerror(ctypes.get_errno())}")
mask = FAN_CREATE | FAN_DELETE | FAN_MOVED_FROM | FAN_MOVED_TO | FAN_EVENT_ON_CHILD
libc.fanotify_mark.argtypes = [ctypes.c_int, ctypes.c_uint, ctypes.c_uint64, ctypes.c_int, ctypes.c_char_p]
if libc.fanotify_mark(fd, FAN_MARK_ADD, mask, AT_FDCWD, b"/dev") < 0:
    sys.exit(f"fanotify_mark: {os.strerror(ctypes.get_errno())}")

names = {FAN_CREATE: "CREATE", FAN_DELETE: "DELETE", FAN_MOVED_FROM: "MOVED_FROM", FAN_MOVED_TO: "MOVED_TO"}


import collections
import socket
import threading

known = collections.OrderedDict()   # pid -> (ppid, cmdline, cwd)
parents = collections.OrderedDict()  # child -> parent


def remember(pid):
    try:
        cmd = open(f"/proc/{pid}/cmdline", "rb").read().replace(b"\0", b" ").decode(errors="replace")[:600]
        stat = open(f"/proc/{pid}/stat").read()
        ppid = int(stat.rsplit(")", 1)[1].split()[1])
        cwd = os.readlink(f"/proc/{pid}/cwd")
    except OSError:
        return
    known[pid] = (ppid, cmd, cwd)
    while len(known) > 200000:
        known.popitem(last=False)


def proc_events():
    s = socket.socket(socket.AF_NETLINK, socket.SOCK_DGRAM, 11)
    s.bind((os.getpid(), 1))
    # nlmsghdr + cn_msg(idx=1,val=1) + PROC_CN_MCAST_LISTEN
    payload = struct.pack("IIIIHH", 1, 1, 0, 0, 4, 0) + struct.pack("I", 1)
    s.send(struct.pack("IHHII", 16 + len(payload), 3, 0, 0, os.getpid()) + payload)
    while True:
        data = s.recv(65536)
        what = struct.unpack_from("I", data, 36)[0]
        if what == 1:  # fork
            ppid, ptgid, cpid, ctgid = struct.unpack_from("iiii", data, 52)
            parents[ctgid] = ptgid
            while len(parents) > 200000:
                parents.popitem(last=False)
        elif what == 2:  # exec
            pid, tgid = struct.unpack_from("ii", data, 52)
            remember(tgid)


threading.Thread(target=proc_events, daemon=True).start()


def describe(pid):
    chain = []
    while pid > 1 and len(chain) < 8:
        if not os.path.exists(f"/proc/{pid}"):
            if pid in known:
                ppid, cmd, cwd = known[pid]
                chain.append(f"  pid {pid} (exited) cwd={cwd}: {cmd}")
                pid = ppid
                continue
            if pid in parents:
                chain.append(f"  pid {pid} (exited, never exec'd)")
                pid = parents[pid]
                continue
        try:
            cmd = open(f"/proc/{pid}/cmdline", "rb").read().replace(b"\0", b" ").decode(errors="replace")[:600]
            stat = open(f"/proc/{pid}/stat").read()
            ppid = int(stat.rsplit(")", 1)[1].split()[1])
            cwd = os.readlink(f"/proc/{pid}/cwd")
        except OSError as e:
            chain.append(f"  pid {pid}: gone ({e})")
            break
        chain.append(f"  pid {pid} cwd={cwd}: {cmd}")
        pid = ppid
    return "\n".join(chain)


if len(sys.argv) != 2:
    sys.exit(__doc__)
out = open(sys.argv[1], "a", buffering=1)
out.write(f"watching /dev since {time.strftime('%T')}\n")
while True:
    buf = os.read(fd, 65536)
    off = 0
    while off < len(buf):
        event_len, vers, _res, meta_len, emask, efd, pid = struct.unpack_from("IBBHQii", buf, off)
        name = b"?"
        ioff = off + meta_len
        while ioff < off + event_len:
            info_type, _pad, info_len = struct.unpack_from("BBH", buf, ioff)
            # fsid (8) + file_handle header (8) + handle bytes + name
            handle_bytes, _htype = struct.unpack_from("Ii", buf, ioff + 4 + 8)
            name_off = ioff + 4 + 8 + 8 + handle_bytes
            name = buf[name_off:ioff + info_len].split(b"\0", 1)[0]
            ioff += info_len
        kinds = "|".join(v for k, v in names.items() if emask & k)
        out.write(f"{time.strftime('%T')}.{int(time.time()*1000)%1000:03d} {kinds} {name.decode()} by pid {pid}\n{describe(pid)}\n")
        off += event_len
