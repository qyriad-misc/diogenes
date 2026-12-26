"""As much of a Wayland client as pointer.py and keyboard.py need.

It writes the few messages of the protocol itself
(https://wayland.freedesktop.org/docs/html/ch04.html), because the shell has no Python binding
for Wayland and the two need no more than a dozen of them.
"""

import os
import socket
import struct
import sys

DISPLAY = 1


def text(value):
	raw = value.encode() + b"\0"
	return struct.pack("=I", len(raw)) + raw.ljust((len(raw) + 3) // 4 * 4, b"\0")


class Connection:
	def __init__(self):
		# With --desktop kde, WAYLAND_DISPLAY is the nested KWin, which has no such protocol.
		name = os.environ.get("DIOGENES_HEADLESS_SWAY_DISPLAY") or os.environ["WAYLAND_DISPLAY"]
		self.socket = socket.socket(socket.AF_UNIX)
		self.socket.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], name))
		self.last_id = DISPLAY
		self.globals = {}
		self.registry = self.new_id()
		self.send(DISPLAY, 1, struct.pack("=I", self.registry))
		self.round_trip()

	def new_id(self):
		# In order and without gaps, or the compositor ends the connection.
		self.last_id += 1
		return self.last_id

	def send(self, target, opcode, arguments=b"", files=()):
		message = struct.pack("=II", target, (8 + len(arguments)) << 16 | opcode) + arguments
		if files:
			socket.send_fds(self.socket, [message], files)
		else:
			self.socket.sendall(message)

	def receive(self, length):
		data = b""
		while len(data) < length:
			more = self.socket.recv(length - len(data))
			if not more:
				sys.exit("the compositor closed the connection")
			data += more
		return data

	def round_trip(self):
		callback = self.new_id()
		self.send(DISPLAY, 0, struct.pack("=I", callback))
		while True:
			target, header = struct.unpack("=II", self.receive(8))
			opcode, body = header & 0xffff, self.receive((header >> 16) - 8)
			if target == callback:
				return
			if target == DISPLAY and opcode == 0:
				_, code, length = struct.unpack_from("=III", body)
				sys.exit(f"the compositor refused it (error {code}): {body[12:11 + length].decode()}")
			if target == self.registry and opcode == 0:
				name, length = struct.unpack_from("=II", body)
				self.globals[body[8:7 + length].decode()] = name

	def bind(self, interface):
		if interface not in self.globals:
			sys.exit(f"the compositor has no {interface}; this works in a session of tools/headless-run, which is sway's")
		bound = self.new_id()
		self.send(self.registry, 0, struct.pack("=I", self.globals[interface]) + text(interface) + struct.pack("=II", 1, bound))
		return bound
