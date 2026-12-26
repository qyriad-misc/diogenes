#!/usr/bin/env python3
"""Stand in for Plasma's list of running jobs, which a tools/headless-run session does not have.

Usage: tools/headless-run --attach SESSION -- python3 tools/headless/job-view-server.py LOG

Owns org.kde.kuiserver and org.kde.JobViewServer until it is ended. KDE's job tracker asks the
first whether it needs a window of its own, and shows its jobs to the second; Plasma owns both.
It has to be there before the app has its first job: the tracker asks once, and again when the
first of the two names changes hands.

It shows nothing. LOG gets a line of JSON for each thing that happened, when it did:
	{"did": "owns-names"}
	{"did": "requestView", "job": 1, "app": ..., "capabilities": 3, "hints": {...}}
	{"did": "update", "job": 1, "properties": {...}}
	{"did": "terminate", "job": 1, "error": 0, "message": ""}
	{"did": "press", "job": 1, "button": "cancel"}

What a person would press in Plasma is asked for on the bus, of the same object:
	busctl --user call org.kde.JobViewServer /JobViewServer \\
		me.qyriad.Diogenes.Test.JobViews Press us 1 cancel
The buttons are cancel, suspend and resume.
"""

import argparse
import json
import sys

import gi
gi.require_version("Gio", "2.0")
from gi.repository import Gio, GLib

NAMES, PATH = ["org.kde.kuiserver", "org.kde.JobViewServer"], "/JobViewServer"

# https://invent.kde.org/frameworks/kjobwidgets/-/tree/v6.33.0/src/dbus, and for
# org.kde.kuiserver https://invent.kde.org/frameworks/kio/-/blob/v6.33.0/src/widgets/org.kde.kuiserver.xml
SERVER = """<node>
	<interface name="org.kde.kuiserver">
		<method name="requiresJobTracker"><arg direction="out" type="b"/></method>
		<signal name="requiresJobTrackerChanged"><arg type="b"/></signal>
	</interface>
	<interface name="org.kde.JobViewServerV2">
		<method name="requestView">
			<arg direction="in" type="s"/><arg direction="in" type="i"/><arg direction="in" type="a{sv}"/><arg direction="out" type="o"/>
		</method>
	</interface>
	<interface name="me.qyriad.Diogenes.Test.JobViews">
		<method name="Press"><arg direction="in" type="u"/><arg direction="in" type="s"/></method>
	</interface>
</node>"""
VIEW = """<node>
	<interface name="org.kde.JobViewV3">
		<method name="terminate"><arg direction="in" type="u"/><arg direction="in" type="s"/><arg direction="in" type="a{sv}"/></method>
		<method name="update"><arg direction="in" type="a{sv}"/></method>
		<signal name="suspendRequested"/><signal name="resumeRequested"/><signal name="cancelRequested"/>
	</interface>
</node>"""


class Server:
	def __init__(self, bus, log):
		self.bus, self.log, self.jobs, self.registered = bus, log, 0, {}

	def wrote(self, **what):
		print(json.dumps(what, ensure_ascii=False), file=self.log, flush=True)

	def called(self, _bus, _sender, _path, _interface, method, arguments, invocation):
		arguments = arguments.unpack()
		if method == "requiresJobTracker":
			invocation.return_value(GLib.Variant("(b)", (False,)))
		elif method == "requestView":
			self.jobs += 1
			job, (app, capabilities, hints) = self.jobs, arguments
			view = Gio.DBusNodeInfo.new_for_xml(VIEW).interfaces[0]
			self.registered[job] = self.bus.register_object(f"{PATH}/JobView_{job}", view, lambda *call: self.told(job, *call), None, None)
			self.wrote(did=method, job=job, app=app, capabilities=capabilities, hints=hints)
			invocation.return_value(GLib.Variant("(o)", (f"{PATH}/JobView_{job}",)))
		elif method == "Press":
			job, button = arguments
			self.wrote(did="press", job=job, button=button)
			self.bus.emit_signal(None, f"{PATH}/JobView_{job}", "org.kde.JobViewV3", f"{button}Requested", None)
			invocation.return_value(None)

	def told(self, job, _bus, _sender, _path, _interface, method, arguments, invocation):
		if method == "update":
			self.wrote(did=method, job=job, properties=arguments.unpack()[0])
		else:
			error, message, _ = arguments.unpack()
			self.wrote(did=method, job=job, error=error, message=message)
			self.bus.unregister_object(self.registered.pop(job))
		invocation.return_value(None)


def main():
	parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
	parser.add_argument("log")
	options = parser.parse_args()

	bus = Gio.bus_get_sync(Gio.BusType.SESSION)
	loop = GLib.MainLoop()
	owned = set()
	with open(options.log, "w", encoding="utf-8") as log:
		server = Server(bus, log)
		for interface in Gio.DBusNodeInfo.new_for_xml(SERVER).interfaces:
			bus.register_object(PATH, interface, server.called, None, None)

		def acquired(_bus, name):
			owned.add(name)
			if len(owned) == len(NAMES):
				server.wrote(did="owns-names")

		def lost(_bus, name):
			if name not in owned:
				print(f"{name} belongs to somebody else", file=sys.stderr)
			loop.quit()

		for name in NAMES:
			Gio.bus_own_name_on_connection(bus, name, Gio.BusNameOwnerFlags.DO_NOT_QUEUE, acquired, lost)
		loop.run()


main()
