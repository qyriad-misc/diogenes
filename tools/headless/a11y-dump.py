#!/usr/bin/env python3
"""Dump the AT-SPI accessibility tree of running applications as indented text.

Used by tools/headless-run; needs the session bus the applications are on and
a running AT-SPI registry (tools/headless-run starts one).

One line per accessible, a line break in a name written as ⏎:
    role "name" desc='description' keys='what invokes it' [states] (actions) {interfaces} @x,y WxH

Of a long list only the first children are there, forty unless told otherwise, and a line in "<" and ">" says how many are not. So what is not
in a dump with such a line may still be on the screen: `cargo xtask verify` takes nothing for absent that it did not find in one.
"""

import argparse
import sys
import warnings

import gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

# Atspi.Action.get_action_name is deprecated in favour of Atspi.Action.get_name,
# but from Python the latter is unreachable: every Action is also an
# Accessible, whose own get_name (the accessible's name) shadows it.
warnings.filterwarnings("ignore", message=".*get_action_name is deprecated.*")

# States that say something about what a user or a test can do with a widget.
# The full state set is mostly noise (ENABLED, SENSITIVE, SHOWING, VISIBLE...).
INTERESTING_STATES = [
	Atspi.StateType.ACTIVE,
	Atspi.StateType.CHECKED,
	Atspi.StateType.EXPANDED,
	Atspi.StateType.FOCUSED,
	Atspi.StateType.SELECTED,
	Atspi.StateType.EDITABLE,
	Atspi.StateType.FOCUSABLE,
	Atspi.StateType.SELECTABLE,
	Atspi.StateType.MULTISELECTABLE,
	Atspi.StateType.MANAGES_DESCENDANTS,
]


# Helpers that tools/headless-run's session starts for the toolkit's benefit.
# They are on the accessibility bus but are not what anyone asked about.
SESSION_SERVICE_PREFIXES = ("xdg-desktop-portal",)


def keys_of(node):
	"""What invokes it from the keyboard. GTK has an attribute for that, and Qt a binding of the first action."""
	attribute = (node.get_attributes() or {}).get("keyshortcuts")
	if attribute:
		return attribute
	action = node.get_action_iface()
	try:
		binding = action.get_key_binding(0) if action is not None and action.get_n_actions() else None
	except Exception:  # as below
		return None
	# GTK has three empty ones for whatever can be clicked.
	return binding if binding and binding.strip(";") else None


def describe(node, all_states):
	parts = [node.get_role_name() or "?"]

	name = node.get_name()
	if name:
		parts.append(f'"{name}"')
	description = node.get_description()
	if description:
		parts.append(f"desc={description!r}")

	keys = keys_of(node)
	if keys:
		parts.append(f"keys={keys!r}")

	states = node.get_state_set()
	if all_states:
		shown = [state.value_nick for state in states.get_states()]
	else:
		shown = [state.value_nick for state in INTERESTING_STATES if states.contains(state)]
		if not states.contains(Atspi.StateType.SHOWING):
			shown.append("not-showing")
		if not states.contains(Atspi.StateType.SENSITIVE) and not states.contains(Atspi.StateType.ENABLED):
			shown.append("insensitive")
	if shown:
		parts.append("[" + ",".join(shown) + "]")

	action = node.get_action_iface()
	if action is not None:
		names = []
		for i in range(action.get_n_actions()):
			try:
				names.append(action.get_action_name(i))
			except Exception:  # GTK counts the actions of a widget that is insensitive, and then has none
				pass
		if names:
			parts.append("(" + ",".join(names) + ")")

	interfaces = [iface for iface in node.get_interfaces() if iface not in ("Accessible", "Component", "Action", "Collection")]
	if interfaces:
		parts.append("{" + ",".join(interfaces) + "}")

	component = node.get_component_iface()
	if component is not None:
		extents = component.get_extents(Atspi.CoordType.WINDOW)
		parts.append(f"@{extents.x},{extents.y} {extents.width}x{extents.height}")

	return " ".join(parts)


def dump(node, out, depth, args, budget):
	try:
		line = describe(node, args.all_states)
	except Exception as error:  # a peer that died or misbehaves mid-walk
		line = f"<error reading accessible: {error}>"
	# One line for each: a break inside a name is shown as Pango shows it in a label of one line.
	print("  " * depth + line.replace("\n", "\u23ce"), file=out)

	if args.max_depth is not None and depth >= args.max_depth:
		return
	try:
		count = node.get_child_count()
	except Exception as error:
		print("  " * (depth + 1) + f"<error counting children: {error}>", file=out)
		return

	# A 100 000-row list reports 100 000 children (or more: one per cell).
	# Walking them all is what a screen reader must never do either.
	shown = min(count, args.max_children)
	for index in range(shown):
		if budget[0] <= 0:
			print("  " * (depth + 1) + "<node budget exhausted; raise --max-nodes>", file=out)
			return
		budget[0] -= 1
		try:
			child = node.get_child_at_index(index)
		except Exception as error:
			print("  " * (depth + 1) + f"<error reading child {index}: {error}>", file=out)
			continue
		if child is None:
			print("  " * (depth + 1) + f"<child {index} is null>", file=out)
			continue
		dump(child, out, depth + 1, args, budget)
	if shown < count:
		print("  " * (depth + 1) + f"<{count - shown} more children not shown; raise --max-children>", file=out)


def main():
	parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
	parser.add_argument("output", nargs="?", help="file to write (default: stdout)")
	parser.add_argument("--app", help="only dump applications whose name contains this (case-insensitive)")
	parser.add_argument("--max-children", type=int, default=40, help="children shown per node (default: %(default)s)")
	parser.add_argument("--max-depth", type=int, default=None)
	parser.add_argument("--max-nodes", type=int, default=20000, help="total nodes visited (default: %(default)s)")
	parser.add_argument(
		"--session-services", action="store_true",
		help="also dump the session's own helpers (the desktop portal), which are skipped by default",
	)
	parser.add_argument("--all-states", action="store_true", help="print every state, not only the informative ones")
	args = parser.parse_args()

	out = open(args.output, "w", encoding="utf-8") if args.output else sys.stdout
	desktop = Atspi.get_desktop(0)
	budget = [args.max_nodes]
	matched = 0
	for index in range(desktop.get_child_count()):
		app = desktop.get_child_at_index(index)
		if app is None:
			continue
		name = app.get_name() or ""
		if args.app and args.app.lower() not in name.lower():
			continue
		if not args.app and not args.session_services and name.startswith(SESSION_SERVICE_PREFIXES):
			continue
		matched += 1
		toolkit = f"{app.get_toolkit_name()} {app.get_toolkit_version()}"
		print(f"# application \"{name}\" pid={app.get_process_id()} toolkit={toolkit}", file=out)
		dump(app, out, 0, args, budget)
		print(file=out)

	if matched == 0:
		print(
			"# No applications on the accessibility bus"
			+ (f" matching {args.app!r}" if args.app else "")
			+ ". GTK needs the org.a11y.Bus service reachable when it starts; "
			"Qt additionally needs QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1 unless a screen reader is registered.",
			file=out,
		)
		sys.exit(3)


if __name__ == "__main__":
	main()
