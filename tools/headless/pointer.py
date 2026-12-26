#!/usr/bin/env python3
"""Move, click and scroll with a pointer, in a tools/headless-run session.

Usage: tools/headless-run --attach SESSION -- python3 tools/headless/pointer.py STEP...

Steps, done in order:
	move:X,Y            go there
	click:X,Y           go there, press and let go; right-click:X,Y with the other button
	double-click:X,Y
	press:X,Y  release:X,Y
	scroll:X,Y,NOTCHES  go there and turn the wheel; down is positive
	wait:MILLISECONDS   and give the app time, before the pointer goes with this program

X and Y are of the whole output in logical pixels: what `--capture screen` shows at
`--scale 1`. All steps of one gesture belong in one call. The seat has a pointer for only
as long as this program runs (docs/research/linux-dev-environment.md, section 12).

It is a client of wlroots' `zwlr_virtual_pointer_manager_v1`, talking to sway, which
passes the pointer on to the nested KWin like a real one. It writes the few messages of the
protocol itself (https://wayland.freedesktop.org/docs/html/ch04.html), because the shell
has no Python binding for Wayland and this needs no more than seven of them.
"""

import json
import os
import socket
import struct
import subprocess
import sys
import time

BUTTON_LEFT, BUTTON_RIGHT = 0x110, 0x111  # linux/input-event-codes.h
AXIS_VERTICAL, AXIS_SOURCE_WHEEL = 0, 0  # wl_pointer
PIXELS_A_NOTCH = 15  # What libinput says of a wheel's click, and so what toolkits expect.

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

	def send(self, target, opcode, arguments=b""):
		self.socket.sendall(struct.pack("=II", target, (8 + len(arguments)) << 16 | opcode) + arguments)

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


class Pointer:
	def __init__(self):
		outputs = json.loads(subprocess.check_output(["swaymsg", "-t", "get_outputs"]))
		self.extent = outputs[0]["rect"]["width"], outputs[0]["rect"]["height"]
		self.connection = Connection()
		seat = self.connection.bind("wl_seat")
		manager = self.connection.bind("zwlr_virtual_pointer_manager_v1")
		self.pointer = self.connection.new_id()
		self.connection.send(manager, 0, struct.pack("=II", seat, self.pointer))
		# The toolkit hears that the seat has a pointer now, and has to take it up.
		self.settle(300)

	def settle(self, milliseconds=60):
		self.connection.round_trip()
		time.sleep(milliseconds / 1000)

	def event(self, opcode, arguments):
		now = int(time.monotonic() * 1000) & 0xffffffff
		self.connection.send(self.pointer, opcode, struct.pack("=I", now) + arguments)

	def frame(self):
		self.connection.send(self.pointer, 4)
		self.settle()

	def move(self, x, y):
		self.event(1, struct.pack("=IIII", int(x), int(y), *self.extent))
		self.frame()

	def button(self, button, pressed):
		self.event(2, struct.pack("=II", button, pressed))
		self.frame()

	def click(self, button=BUTTON_LEFT):
		self.button(button, 1)
		self.button(button, 0)

	def scroll(self, notches):
		step = 1 if notches > 0 else -1
		for _ in range(abs(notches)):
			self.connection.send(self.pointer, 5, struct.pack("=I", AXIS_SOURCE_WHEEL))
			self.event(7, struct.pack("=Iii", AXIS_VERTICAL, step * PIXELS_A_NOTCH * 256, step))
			self.connection.send(self.pointer, 4)
			self.settle(10)


def main():
	if len(sys.argv) < 2:
		sys.exit(__doc__)
	pointer = Pointer()
	for step in sys.argv[1:]:
		kind, _, arguments = step.partition(":")
		try:
			numbers = [int(number) for number in arguments.split(",")]
			if kind == "wait":
				pointer.settle(*numbers)
				continue
			x, y, *rest = numbers
			if len(rest) != (kind == "scroll"):
				raise ValueError
			act = {
				"move": lambda: None,
				"click": pointer.click,
				"right-click": lambda: pointer.click(BUTTON_RIGHT),
				"double-click": lambda: (pointer.click(), pointer.click()),
				"press": lambda: pointer.button(BUTTON_LEFT, 1),
				"release": lambda: pointer.button(BUTTON_LEFT, 0),
				"scroll": lambda: pointer.scroll(*rest),
			}[kind]
		except (ValueError, KeyError, TypeError):
			sys.exit(f"{step!r} is not a step; they are:\n{__doc__}")
		pointer.move(x, y)
		act()
	pointer.settle(300)


main()
