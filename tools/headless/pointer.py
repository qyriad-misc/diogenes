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
passes the pointer on to the nested KWin like a real one.

A menu goes when the pointer does, so to photograph one, run this in the background with a
long `wait` at its end and `--attach SESSION --screenshot` meanwhile.
"""

import json
import os
import struct
import subprocess
import sys
import time

sys.dont_write_bytecode = True  # Or running this leaves something in the tree.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wayland_client import Connection

BUTTON_LEFT, BUTTON_RIGHT = 0x110, 0x111  # linux/input-event-codes.h
AXIS_VERTICAL, AXIS_SOURCE_WHEEL = 0, 0  # wl_pointer
PIXELS_A_NOTCH = 15  # What libinput says of a wheel's click, and so what toolkits expect.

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
