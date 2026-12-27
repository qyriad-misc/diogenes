"""Press Tab until the keyboard is where it has been before, and say where it was. For `cargo xtask verify`.

Prints a JSON list, one object for each stop: {"role", "name"}. A control of a GTK menu button has the name on the button around it, and one
without any name is of no use to somebody who cannot see it either: it is listed with an empty one.
"""

import json
import os
import sys

import gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

sys.dont_write_bytecode = True  # Or running this leaves something in the tree.
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../tools/headless"))
from keyboard import Keyboard

# More than any window of ours has, so that a walk that never comes round ends too.
MOST = 60


def focused(node):
	"""The innermost one that has the keyboard."""
	states = node.get_state_set()
	if not states.contains(Atspi.StateType.SHOWING) and node.get_role() != Atspi.Role.APPLICATION:
		return None
	for index in range(min(node.get_child_count(), 200)):
		child = node.get_child_at_index(index)
		found = focused(child) if child is not None else None
		if found is not None:
			return found
	return node if states.contains(Atspi.StateType.FOCUSED) else None


def main():
	pid = int(os.environ["DIOGENES_HEADLESS_COMMAND_PID"])
	desktop = Atspi.get_desktop(0)
	apps = (desktop.get_child_at_index(index) for index in range(desktop.get_child_count()))
	app = next((app for app in apps if app is not None and app.get_process_id() == pid), None)
	if app is None:
		sys.exit(f"process {pid} is not on the accessibility bus")
	keyboard = Keyboard()
	stops = []
	for _ in range(MOST):
		keyboard.press(["tab"])
		keyboard.settle(150)
		node = focused(app)
		if node is None:
			stops.append((None, "", ""))
			continue
		extents = node.get_component_iface().get_extents(Atspi.CoordType.WINDOW)
		stop = ((extents.x, extents.y, extents.width, extents.height), node.get_role_name(), node.get_name() or "")
		if stop in stops:
			break
		stops.append(stop)
	print(json.dumps([{"role": role, "name": name} for _, role, name in stops], ensure_ascii=False, indent=1))


main()
