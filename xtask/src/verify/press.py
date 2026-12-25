"""Do what a click does to one control, through AT-SPI. For `cargo xtask verify`.

Usage: press.py ROLE NAME        (inside a tools/headless-run session)

The headless session has no pointer, and a menu that is only opened by one is in no
D-Bus interface of the application's own. An accessible has actions, which is how a
person without a pointer opens it too.
"""

import os
import sys

import gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi


def find(node, role, name):
	if node.get_role_name() == role and node.get_name() == name:
		return node
	for index in range(node.get_child_count()):
		child = node.get_child_at_index(index)
		if child is not None:
			found = find(child, role, name)
			if found is not None:
				return found
	return None


def main():
	role, name = sys.argv[1:]
	pid = int(os.environ["DIOGENES_HEADLESS_COMMAND_PID"])
	desktop = Atspi.get_desktop(0)
	for index in range(desktop.get_child_count()):
		app = desktop.get_child_at_index(index)
		if app is None or app.get_process_id() != pid:
			continue
		control = find(app, role, name)
		if control is None:
			sys.exit(f"process {pid} has no {role} named {name!r}")
		action = control.get_action_iface()
		if action is None or action.get_n_actions() == 0:
			sys.exit(f"the {role} named {name!r} has no action")
		if not action.do_action(0):
			sys.exit(f"the {role} named {name!r} refused its first action")
		return
	sys.exit(f"process {pid} is not on the accessibility bus")


main()
