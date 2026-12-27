"""List the open menu of the app under test, as JSON. For `cargo xtask verify`.

One object for each separator and each item, with a tick or without, in order: {"role", "name", "keys"}. `keys` is
the attribute `keyshortcuts`, which the dump of tools/headless does not show and which is
all that tells two items of a GTK menu apart: GTK gives them no name
(docs/research/plan-against-accessibility.md).
"""

import json
import os
import sys

import gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi


def walk(node):
	yield node
	for index in range(node.get_child_count()):
		child = node.get_child_at_index(index)
		if child is not None:
			yield from walk(child)


def main():
	pid = int(os.environ["DIOGENES_HEADLESS_COMMAND_PID"])
	desktop = Atspi.get_desktop(0)
	apps = (desktop.get_child_at_index(index) for index in range(desktop.get_child_count()))
	for app in apps:
		if app is None or app.get_process_id() != pid:
			continue
		for menu in walk(app):
			if menu.get_role_name() != "menu" or not menu.get_state_set().contains(Atspi.StateType.SHOWING):
				continue
			rows = [
				{"role": node.get_role_name(), "name": node.get_name() or "", "keys": (node.get_attributes() or {}).get("keyshortcuts", "")}
				for node in walk(menu)
				if node.get_role_name() in ("menu item", "check menu item", "separator")
			]
			print(json.dumps(rows, ensure_ascii=False, indent=1))
			return
	sys.exit("no menu is open")


main()
