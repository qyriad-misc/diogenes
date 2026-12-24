#!/usr/bin/env python3
"""List what applications export on the session bus: names, object paths, interfaces.

Used by tools/headless-run. The standard interfaces every object has
(Introspectable, Peer, Properties) are left out; the rest is printed with
method, signal and property signatures.
"""

import argparse
import os
import sys
import xml.etree.ElementTree as ElementTree

import gi
from gi.repository import Gio, GLib

BORING_INTERFACES = {
	"org.freedesktop.DBus.Introspectable",
	"org.freedesktop.DBus.Peer",
	"org.freedesktop.DBus.Properties",
}


def call(bus, name, path, interface, method, arguments=None, reply_type=None):
	return bus.call_sync(
		name, path, interface, method, arguments,
		GLib.VariantType(reply_type) if reply_type else None,
		Gio.DBusCallFlags.NO_AUTO_START, 5_000, None,
	)


def descendants_of(root_pid):
	"""`root_pid` and every process below it, from /proc."""
	children = {}
	for entry in os.listdir("/proc"):
		if not entry.isdigit():
			continue
		try:
			with open(f"/proc/{entry}/stat") as stat:
				parent = int(stat.read().rsplit(")", 1)[1].split()[1])
		except (OSError, ValueError, IndexError):
			continue
		children.setdefault(parent, []).append(int(entry))
	found, queue = set(), [root_pid]
	while queue:
		pid = queue.pop()
		if pid in found:
			continue
		found.add(pid)
		queue.extend(children.get(pid, []))
	return found


def signature(element, direction):
	return "".join(arg.get("type", "?") for arg in element.findall("arg") if arg.get("direction", "in") == direction)


def dump_object(bus, name, path, out, budget):
	if budget[0] <= 0:
		return
	budget[0] -= 1
	try:
		(xml,) = call(bus, name, path, "org.freedesktop.DBus.Introspectable", "Introspect", None, "(s)").unpack()
	except GLib.Error as error:
		print(f"  {path}  <not introspectable: {error.message}>", file=out)
		return
	try:
		node = ElementTree.fromstring(xml)
	except ElementTree.ParseError as error:
		print(f"  {path}  <introspection XML does not parse: {error}>", file=out)
		return

	interfaces = [i for i in node.findall("interface") if i.get("name") not in BORING_INTERFACES]
	if interfaces:
		print(f"  {path}", file=out)
	for interface in interfaces:
		print(f"    interface {interface.get('name')}", file=out)
		for method in interface.findall("method"):
			print(f"      method   {method.get('name')}({signature(method, 'in')}) -> ({signature(method, 'out')})", file=out)
		for signal in interface.findall("signal"):
			# Signal arguments have no direction attribute; they are all "out".
			types = "".join(arg.get("type", "?") for arg in signal.findall("arg"))
			print(f"      signal   {signal.get('name')}({types})", file=out)
		for prop in interface.findall("property"):
			print(f"      property {prop.get('name')}: {prop.get('type')} ({prop.get('access')})", file=out)

	for child in node.findall("node"):
		child_name = child.get("name")
		if child_name:
			dump_object(bus, name, path.rstrip("/") + "/" + child_name, out, budget)


def main():
	parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
	parser.add_argument("output", nargs="?", help="file to write (default: stdout)")
	parser.add_argument("--pid-tree", type=int, metavar="PID", help="only names owned by PID or a process below it")
	parser.add_argument("--name", action="append", default=[], help="only this bus name (repeatable)")
	parser.add_argument("--max-objects", type=int, default=2000, help="object paths visited per name (default: %(default)s)")
	args = parser.parse_args()

	out = open(args.output, "w") if args.output else sys.stdout
	bus = Gio.bus_get_sync(Gio.BusType.SESSION)
	(names,) = call(bus, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "ListNames", None, "(as)").unpack()

	wanted_pids = descendants_of(args.pid_tree) if args.pid_tree else None
	own_name = bus.get_unique_name()

	# Group well-known names under the connection that owns them, so that a
	# process with three names is introspected once.
	connections = {}
	for name in sorted(names):
		if name == "org.freedesktop.DBus" or name == own_name:
			continue
		try:
			(owner,) = call(bus, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "GetNameOwner", GLib.Variant("(s)", (name,)), "(s)").unpack()
			(pid,) = call(bus, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "GetConnectionUnixProcessID", GLib.Variant("(s)", (name,)), "(u)").unpack()
		except GLib.Error:
			continue  # the name went away between ListNames and now
		entry = connections.setdefault(owner, {"pid": pid, "names": []})
		if not name.startswith(":"):
			entry["names"].append(name)

	shown = 0
	for owner, entry in sorted(connections.items(), key=lambda item: (item[1]["pid"], item[0])):
		if wanted_pids is not None and entry["pid"] not in wanted_pids:
			continue
		if args.name and not set(args.name) & set(entry["names"] + [owner]):
			continue
		shown += 1
		try:
			with open(f"/proc/{entry['pid']}/comm") as comm:
				process = comm.read().strip()
		except OSError:
			process = "?"
		well_known = ", ".join(entry["names"]) or "(no well-known name)"
		print(f"{well_known}  [connection {owner}, pid {entry['pid']}, {process}]", file=out)
		dump_object(bus, owner, "/", out, [args.max_objects])
		print(file=out)

	if shown == 0:
		scope = f" owned by pid {args.pid_tree} or its children" if args.pid_tree else ""
		print(f"# No connections on the session bus{scope}.", file=out)
		sys.exit(3)


if __name__ == "__main__":
	main()
