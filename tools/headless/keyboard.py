#!/usr/bin/env python3
"""Press keys, in a tools/headless-run session of either desktop.

Usage: tools/headless-run --attach SESSION -- python3 tools/headless/keyboard.py STEP...

Steps, done in order:
	KEYS                as Ctrl+Tab, Ctrl+Shift+N, Escape, a, F1: pressed together and let go
	type:TEXT           one after another: small letters, digits, and . / - only
	at-once:TEXT        the same, with no time between them, as whoever types fast into a busy app
	at-once:TEXT+KEYS   and then KEYS together, as at-once:ocs+Return, before the app has dealt with the text
	wait:MILLISECONDS   and give the app time, before the keyboard goes with this program

It is a client of `zwp_virtual_keyboard_manager_v1`, talking to sway, which passes the keys on
to the nested KWin like a real keyboard's. KWin takes the *numbers* of the keys and has a layout
of its own, so what is sent here are the numbers that the kernel has for a US keyboard. `wtype`
makes up numbers for the letters it is asked for, and so types something else into KWin.
"""

import os
import struct
import sys
import time

sys.dont_write_bytecode = True  # Or running this leaves something in the tree.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wayland_client import Connection

# linux/input-event-codes.h
KEYS = {
	"escape": 1, "tab": 15, "return": 28, "ctrl": 29, "shift": 42, "alt": 56, "space": 57, "home": 102, "up": 103, "pgup": 104, "left": 105,
	"right": 106, "end": 107, "down": 108, "pgdown": 109, "del": 111, "menu": 127, "[": 26, "]": 27, "-": 12, ",": 51, ".": 52, "/": 53,
	**{digit: 2 + nth for nth, digit in enumerate("1234567890")},
	**{letter: 16 + nth for nth, letter in enumerate("qwertyuiop")},
	**{letter: 30 + nth for nth, letter in enumerate("asdfghjkl")},
	**{letter: 44 + nth for nth, letter in enumerate("zxcvbnm")},
	**{f"f{number}": 58 + number for number in range(1, 11)}, "f11": 87, "f12": 88,
}
# What a client is told apart from the keys: the first modifiers of every XKB keymap.
MODIFIER_BITS = {"shift": 1, "ctrl": 4, "alt": 8}

XKB_V1 = 1  # wl_keyboard.keymap_format
KEYMAP = """xkb_keymap {
	xkb_keycodes { include "evdev+aliases(qwerty)" };
	xkb_types { include "complete" };
	xkb_compat { include "complete" };
	xkb_symbols { include "pc+us+inet(evdev)" };
};
"""


class Keyboard:
	def __init__(self):
		self.connection = Connection()
		seat = self.connection.bind("wl_seat")
		manager = self.connection.bind("zwp_virtual_keyboard_manager_v1")
		self.keyboard = self.connection.new_id()
		self.connection.send(manager, 0, struct.pack("=II", seat, self.keyboard))
		keymap = KEYMAP.encode() + b"\0"
		file = os.memfd_create("keymap")
		os.write(file, keymap)
		self.connection.send(self.keyboard, 0, struct.pack("=II", XKB_V1, len(keymap)), [file])
		# The window hears that the seat has a keyboard now, and that it has the keyboard.
		self.settle(500)

	def settle(self, milliseconds=40):
		self.connection.round_trip()
		time.sleep(milliseconds / 1000)

	def key(self, name, pressed):
		now = int(time.monotonic() * 1000) & 0xffffffff
		self.connection.send(self.keyboard, 1, struct.pack("=III", now, KEYS[name], pressed))

	def press(self, names, settle=True):
		held = 0
		for name in names:
			self.key(name, 1)
			held |= MODIFIER_BITS.get(name, 0)
			self.connection.send(self.keyboard, 2, struct.pack("=IIII", held, 0, 0, 0))
			if settle:
				self.settle()
		for name in reversed(names):
			self.key(name, 0)
			held &= ~MODIFIER_BITS.get(name, 0)
			self.connection.send(self.keyboard, 2, struct.pack("=IIII", held, 0, 0, 0))
			if settle:
				self.settle()


def main():
	if len(sys.argv) < 2:
		sys.exit(__doc__)
	steps = []
	for step in sys.argv[1:]:
		kind, _, argument = step.partition(":")
		names = step.lower().split("+")
		if kind == "wait" and argument.isdigit():
			steps.append(int(argument))
		elif kind == "type" and all(letter in KEYS for letter in argument):
			steps.extend([letter] for letter in argument)
		elif kind == "at-once" and all(letter in KEYS for letter in argument.partition("+")[0]) and all(name in KEYS for name in argument.lower().split("+")[1:]):
			steps.append(argument)
		elif all(name in KEYS for name in names):
			steps.append(names)
		else:
			sys.exit(f"{step!r} is not a step; they are:\n{__doc__}\nand the keys: {' '.join(KEYS)}")
	keyboard = Keyboard()
	for step in steps:
		if isinstance(step, int):
			keyboard.settle(step)
		elif isinstance(step, str):
			text, *names = step.split("+")
			for letter in text:
				keyboard.key(letter, 1)
				keyboard.key(letter, 0)
			keyboard.press([name.lower() for name in names], settle=False)
			keyboard.settle()
		else:
			keyboard.press(step)
	keyboard.settle(300)


if __name__ == "__main__":
	main()
