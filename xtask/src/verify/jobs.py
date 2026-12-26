"""What the runs with a job need that Rust has no library here for. For `cargo xtask verify`.

Usage:
	jobs.py archive FILE NAME:MEGABYTES...   writes a zip of files of zeros
	jobs.py select-all                       in a session: selects every row of the app's list
	jobs.py hold FOLDER                      in a session: waits until a job of the app has begun to
	                                         write in FOLDER, and stops its process there; prints its id
	jobs.py go ID                            lets it go on
	jobs.py starve ID                        lets it open no more files, so that each fails that it
	                                         comes to; feed ID lets it again
	jobs.py press-and-escape ROLE NAME BEFORE AFTER
	                                         in a session: does what a click on that control does, and
	                                         presses Escape as soon as something asks "BEFORE…AFTER" that
	                                         did not before; prints how many milliseconds that took, and
	                                         what stands for the "…"

A job that is held is what a slow one looks like, for as long as it takes to look: the worker
is a process of its own (0008), so stopping it touches neither the app nor what is written.
"""

import os
import resource
import signal
import sys
import time
import zipfile

sys.dont_write_bytecode = True  # Or running this leaves something in the tree.
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../tools/headless"))

PATIENCE = 30
# GTK's, and what Qt calls a QTreeView.
LISTS = {"list", "tree", "tree table", "table"}


def archive(path, *files):
	with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=1) as written:
		for file in files:
			name, megabytes = file.rsplit(":", 1)
			with written.open(name, "w", force_zip64=True) as entry:
				for _ in range(int(megabytes)):
					entry.write(bytes(1_000_000))


def walk(node, but_not_in=()):
	yield node
	for index in range(node.get_child_count()):
		child = node.get_child_at_index(index)
		if child is not None and child.get_role_name() not in but_not_in:
			yield from walk(child, but_not_in)


def accessible_app():
	import gi
	gi.require_version("Atspi", "2.0")
	from gi.repository import Atspi

	pid = int(os.environ["DIOGENES_HEADLESS_COMMAND_PID"])
	desktop = Atspi.get_desktop(0)
	for index in range(desktop.get_child_count()):
		app = desktop.get_child_at_index(index)
		if app is not None and app.get_process_id() == pid:
			return app
	sys.exit(f"process {pid} is not on the accessibility bus")


def select_all():
	for node in walk(accessible_app()):
		selection = node.get_selection_iface()
		if node.get_role_name() in LISTS and selection is not None and selection.select_all():
			return
	sys.exit("the app has no list that can be selected")


def press_and_escape(role, name, before, after):
	from gi.repository import GLib
	from keyboard import Keyboard

	def asked(node):
		try:
			# Not in the rows of a list, which are many calls away and would take too long.
			for said in (found.get_name() or "" for found in walk(node, LISTS)):
				if len(said) > len(before) + len(after) and said.startswith(before) and said.endswith(after):
					yield said[len(before):len(said) - len(after)]
		except GLib.Error:
			pass  # It went while it was looked at.

	app = accessible_app()
	keyboard = Keyboard()  # First, since the window takes a while to hear that there is one.
	known = set(asked(app))
	control = next((node for node in walk(app) if node.get_role_name() == role and node.get_name() == name), None)
	if control is None or not control.get_action_iface().do_action(0):
		sys.exit(f"there is no {role} named {name!r} that can be pressed")
	pressed = time.monotonic()
	while time.monotonic() < pressed + PATIENCE:
		new = next((what for what in asked(app) if what not in known), None)
		if new is not None:
			keyboard.press(["escape"])
			# From before it can have been shown, so it was there for less than this.
			print(round((time.monotonic() - pressed) * 1000), new)
			keyboard.settle(300)
			return
	sys.exit(f"nothing asks “{before}…{after}” anew within {PATIENCE} seconds")


def workers_of(app):
	for process in filter(str.isdigit, os.listdir("/proc")):
		try:
			with open(f"/proc/{process}/stat", encoding="utf-8", errors="replace") as stat:
				parent = int(stat.read().rsplit(")", 1)[1].split()[1])
			if parent == app and os.path.basename(os.readlink(f"/proc/{process}/exe")) == "diogenes-job":
				yield int(process)
		except (OSError, IndexError):
			pass  # It has ended meanwhile.


def has_begun(folder):
	for parent, _, files in os.walk(folder):
		if ".diogenes-staging-" in parent and any(os.path.getsize(os.path.join(parent, file)) > 0 for file in files):
			return True
	return False


def hold(folder):
	app, deadline = int(os.environ["DIOGENES_HEADLESS_COMMAND_PID"]), time.monotonic() + PATIENCE
	while time.monotonic() < deadline:
		try:
			if has_begun(folder):
				held = list(workers_of(app))
				for worker in held:
					os.kill(worker, signal.SIGSTOP)
				if held:
					print(*held)
					return
		except FileNotFoundError:
			pass  # Something was moved while it was looked at.
		time.sleep(0.005)
	sys.exit(f"no job of process {app} wrote anything in {folder} within {PATIENCE} seconds, or it was done before it could be held")


def go(*workers):
	for worker in workers:
		os.kill(int(worker), signal.SIGCONT)


def starve(*workers):
	for worker in workers:
		hard = resource.prlimit(int(worker), resource.RLIMIT_NOFILE)[1]
		resource.prlimit(int(worker), resource.RLIMIT_NOFILE, (3, hard))


def feed(*workers):
	for worker in workers:
		hard = resource.prlimit(int(worker), resource.RLIMIT_NOFILE)[1]
		resource.prlimit(int(worker), resource.RLIMIT_NOFILE, (min(1024, hard), hard))


DOES = {
	"archive": archive, "select-all": select_all, "hold": hold, "go": go, "starve": starve, "feed": feed, "press-and-escape": press_and_escape,
}
DOES[sys.argv[1]](*sys.argv[2:])
