"""A desktop portal whose file chooser answers by itself, for `cargo xtask verify`.

Usage: file-chooser.py --files ADDRESS... --folder ADDRESS

Whoever asks it for files gets the first, and whoever asks for a folder gets the second. The dialogs of GTK offer nothing but files with
a path unless GVfs is there, which this session has not; on a GNOME desktop the portal's offer whatever is mounted
(https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html).
"""
import argparse

from gi.repository import Gio, GLib

NAME = "org.freedesktop.portal.Desktop"
PATH = "/org/freedesktop/portal/desktop"
INTERFACE = """<node><interface name="org.freedesktop.portal.FileChooser">
	<method name="OpenFile">
		<arg type="s" direction="in"/><arg type="s" direction="in"/><arg type="a{sv}" direction="in"/><arg type="o" direction="out"/>
	</method>
	<property name="version" type="u" access="read"/>
</interface></node>"""

arguments = argparse.ArgumentParser()
arguments.add_argument("--files", nargs="+", required=True)
arguments.add_argument("--folder", required=True)
chosen = arguments.parse_args()


def called(bus, sender, _path, _interface, _method, parameters, invocation):
	_parent, _title, options = parameters.unpack()
	request = f"{PATH}/request/{sender[1:].replace('.', '_')}/{options.get('handle_token', 'nameless')}"
	invocation.return_value(GLib.Variant("(o)", (request,)))
	answer = {"uris": GLib.Variant("as", [chosen.folder] if options.get("directory") else chosen.files)}

	def respond():
		bus.emit_signal(sender, request, "org.freedesktop.portal.Request", "Response", GLib.Variant("(ua{sv})", (0, answer)))
		return False

	GLib.timeout_add(200, respond)


def on_the_bus(bus, _name):
	interface = Gio.DBusNodeInfo.new_for_xml(INTERFACE).interfaces[0]
	bus.register_object(PATH, interface, called, lambda *_: GLib.Variant("u", 4), None)


Gio.bus_own_name(Gio.BusType.SESSION, NAME, Gio.BusNameOwnerFlags.REPLACE, on_the_bus, None, None)
GLib.MainLoop().run()
