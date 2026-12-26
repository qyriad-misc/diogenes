"""What the runs with a job need that Rust has no library here for. For `cargo xtask verify`.

Usage:
	jobs.py archive FILE NAME:MEGABYTES...   writes a zip of files of zeros
	jobs.py select-all                       in a session: selects every row of the app's list
	jobs.py hold FOLDER                      in a session: waits until a job of the app has begun to
	                                         write in FOLDER, and stops its process there; prints its id
	jobs.py go ID                            lets it go on

A job that is held is what a slow one looks like, for as long as it takes to look: the worker
is a process of its own (0008), so stopping it touches neither the app nor what is written.
"""

import os
import signal
import sys
import time
import zipfile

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


def select_all():
	import gi
	gi.require_version("Atspi", "2.0")
	from gi.repository import Atspi

	def walk(node):
		yield node
		for index in range(node.get_child_count()):
			child = node.get_child_at_index(index)
			if child is not None:
				yield from walk(child)

	pid = int(os.environ["DIOGENES_HEADLESS_COMMAND_PID"])
	desktop = Atspi.get_desktop(0)
	for index in range(desktop.get_child_count()):
		app = desktop.get_child_at_index(index)
		if app is None or app.get_process_id() != pid:
			continue
		for node in walk(app):
			selection = node.get_selection_iface()
			if node.get_role_name() in LISTS and selection is not None and selection.select_all():
				return
		sys.exit("the app has no list that can be selected")
	sys.exit(f"process {pid} is not on the accessibility bus")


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


{"archive": archive, "select-all": select_all, "hold": hold, "go": go}[sys.argv[1]](*sys.argv[2:])
