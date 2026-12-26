#!/usr/bin/env python3
"""Stand in for the notification server that a tools/headless-run session does not have.

Usage: tools/headless-run --attach SESSION -- python3 tools/headless/notification-server.py [--persistence] [--body-markup] LOG

Owns org.freedesktop.Notifications until it is ended, and says that it can do `body` and
`actions`, and with `--persistence` that too: that is what GNOME Shell has and what tells
an app that a notification is still there when somebody looks for it. With `--body-markup` it says that it
reads markup in a body, as Plasma does.

It shows nothing. LOG gets a line of JSON for each thing that happened, when it did:
	{"did": "owns-name"}
	{"did": "GetCapabilities", "answer": [...]}
	{"did": "Notify", "id": 1, "replaces": 0, "title": ..., "body": ..., "actions": [...], "from": ...}
	{"did": "CloseNotification", "id": 1}
	{"did": "invoke", "id": 1, "action": ...}

What a person would do with a notification is asked for on the bus, of the same object:
	busctl --user call org.freedesktop.Notifications /org/freedesktop/Notifications \\
		me.qyriad.Diogenes.Test.Notifications Invoke us 1 default
"default" is a click on the notification itself, and a button has the name in `actions`.
"""

import argparse
import json
import sys

import gi
gi.require_version("Gio", "2.0")
from gi.repository import Gio, GLib

NAME, PATH = "org.freedesktop.Notifications", "/org/freedesktop/Notifications"

# https://specifications.freedesktop.org/notification-spec/latest/protocol.html
INTERFACES = """<node>
	<interface name="org.freedesktop.Notifications">
		<method name="GetCapabilities"><arg direction="out" type="as"/></method>
		<method name="GetServerInformation">
			<arg direction="out" type="s"/><arg direction="out" type="s"/><arg direction="out" type="s"/><arg direction="out" type="s"/>
		</method>
		<method name="Notify">
			<arg direction="in" type="s"/><arg direction="in" type="u"/><arg direction="in" type="s"/><arg direction="in" type="s"/>
			<arg direction="in" type="s"/><arg direction="in" type="as"/><arg direction="in" type="a{sv}"/><arg direction="in" type="i"/>
			<arg direction="out" type="u"/>
		</method>
		<method name="CloseNotification"><arg direction="in" type="u"/></method>
		<signal name="NotificationClosed"><arg type="u"/><arg type="u"/></signal>
		<signal name="ActionInvoked"><arg type="u"/><arg type="s"/></signal>
	</interface>
	<interface name="me.qyriad.Diogenes.Test.Notifications">
		<method name="Invoke"><arg direction="in" type="u"/><arg direction="in" type="s"/></method>
	</interface>
</node>"""


class Server:
	def __init__(self, bus, capabilities, log):
		self.bus, self.capabilities, self.log = bus, capabilities, log
		self.last_id = 0

	def wrote(self, **what):
		print(json.dumps(what, ensure_ascii=False), file=self.log, flush=True)

	def called(self, _bus, sender, _path, _interface, method, arguments, invocation):
		arguments = arguments.unpack()
		if method == "GetCapabilities":
			self.wrote(did=method, answer=self.capabilities)
			invocation.return_value(GLib.Variant("(as)", (self.capabilities,)))
		elif method == "GetServerInformation":
			invocation.return_value(GLib.Variant("(ssss)", ("stand-in", "Diogenes", "0", "1.2")))
		elif method == "Notify":
			_, replaces, _, title, body, actions, _, _ = arguments
			if not replaces:
				self.last_id += 1
			shown = replaces or self.last_id
			self.wrote(did=method, id=shown, replaces=replaces, title=title, body=body, actions=actions, **{"from": sender})
			invocation.return_value(GLib.Variant("(u)", (shown,)))
		elif method == "CloseNotification":
			self.wrote(did=method, id=arguments[0])
			invocation.return_value(None)
			self.say("NotificationClosed", "(uu)", (arguments[0], 3))
		elif method == "Invoke":
			self.wrote(did="invoke", id=arguments[0], action=arguments[1])
			self.say("ActionInvoked", "(us)", arguments)
			self.say("NotificationClosed", "(uu)", (arguments[0], 2))
			invocation.return_value(None)

	def say(self, signal, signature, arguments):
		self.bus.emit_signal(None, PATH, NAME, signal, GLib.Variant(signature, arguments))


def main():
	parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
	parser.add_argument("--persistence", action="store_true", help="say that notifications stay until they are dismissed")
	parser.add_argument("--body-markup", action="store_true", help="say that the body is read as markup")
	parser.add_argument("log")
	options = parser.parse_args()

	bus = Gio.bus_get_sync(Gio.BusType.SESSION)
	loop = GLib.MainLoop()
	with open(options.log, "w", encoding="utf-8") as log:
		server = Server(bus, ["body", "actions"] + ["persistence"] * options.persistence + ["body-markup"] * options.body_markup, log)
		for interface in Gio.DBusNodeInfo.new_for_xml(INTERFACES).interfaces:
			bus.register_object(PATH, interface, server.called, None, None)
		lost = lambda *_: (print(f"{NAME} belongs to somebody else", file=sys.stderr), loop.quit())
		Gio.bus_own_name_on_connection(bus, NAME, Gio.BusNameOwnerFlags.DO_NOT_QUEUE, lambda *_: server.wrote(did="owns-name"), lost)
		loop.run()


main()
