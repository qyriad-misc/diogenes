"""What the runs with a job need that Rust has no library here for. For `cargo xtask verify`.

Usage:
	jobs.py archive FILE NAME:MEGABYTES...   writes a zip of files of zeros
	jobs.py archive-of-folders FILE COUNT DEPTH
	                                         writes one with so many empty files, each so many folders deep
	                                         below one of its own, and lists none of the folders
	jobs.py archive-of-folders-for-nothing FILE COUNT DEPTH
	                                         writes the same with files of a few bytes, all of them damaged
	jobs.py archive-that-claims FILE COUNT   writes one with so many files of nothing in `big/`, and says
	                                         of each that it is of 4 GB
	jobs.py archive-with FILE NAME...        writes one with these files, of a few bytes each, and folders
	                                         if a name ends in "/"
	jobs.py archive-with-a-comment FILE NAME COMMENT
	                                         writes one with this file, of which it says this
	jobs.py archive-in-doubt FILE COUNT      writes one with so many files of nothing, the last of which
	                                         has another name in its own header
	jobs.py archive-damaged FILE NAME:MEGABYTES...
	                                         writes the same, in which all but the first are damaged
	jobs.py archive-packed-otherwise FILE NAME...
	                                         writes the same as archive-with, and says of each but the first that
	                                         it is packed by a method that nobody here knows
	jobs.py hold-now                         in a session: waits until the app has a job, and stops its
	                                         process whatever that has done; prints its id
	jobs.py step MILLISECONDS ID             lets it go on for so long, and stops it again
	jobs.py act ROLE ACTION                  in a session: does this action of the first control of that role
	jobs.py press-showing ROLE DESCRIPTION [NAME]
	                                         in a session: does what a click does to the control that is
	                                         described so and can be seen
	jobs.py text-of ROLE                     in a session: prints the text in the first control of that role that
	                                         can be seen
	jobs.py select-all                       in a session: selects every row of the app's list
	jobs.py hold FOLDER                      in a session: waits until a job of the app has begun to
	                                         write in FOLDER, and stops its process there; prints its id
	jobs.py hold-with FOLDER COUNT           the same as soon as FOLDER has more than so many things in it
	jobs.py hold-when-fewer FOLDER COUNT     the same once it had that many things in it and has fewer again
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
DIALOGS = {"alert", "dialog"}


def archive(path, *files):
	with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=1) as written:
		for file in files:
			name, megabytes = file.rsplit(":", 1)
			with written.open(name, "w", force_zip64=True) as entry:
				for _ in range(int(megabytes)):
					entry.write(bytes(1_000_000))


def archive_of_folders(path, count, depth):
	with zipfile.ZipFile(path, "w") as written:
		for number in range(int(count)):
			written.writestr(f"{number:03}/" + "d/" * (int(depth) - 1) + "f", b"")


def archive_of_folders_for_nothing(path, count, depth):
	text = b"What it says it is."
	with zipfile.ZipFile(path, "w") as written:
		for number in range(int(count)):
			written.writestr(f"{number:03}/" + "d/" * (int(depth) - 1) + "f", text)
	with open(path, "rb") as file:
		data = file.read()
	# As long as before, and with another checksum than the archive has.
	with open(path, "wb") as file:
		file.write(data.replace(text, text[::-1]))


def archive_with(path, *names):
	with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as written:
		for number, name in enumerate(names):
			written.writestr(zipfile.ZipInfo(name, (2026, 12, 27, 12, 0, 0)), b"" if name.endswith("/") else b"text " * (number + 1))


def archive_with_a_comment(path, name, comment):
	entry = zipfile.ZipInfo(name, (2026, 12, 27, 0, 0, 0))
	entry.comment = comment.encode()
	with zipfile.ZipFile(path, "w") as written:
		written.writestr(entry, b"text")


def archive_in_doubt(path, count):
	names = [f"file {number:07}.txt" for number in range(int(count))]
	with zipfile.ZipFile(path, "w") as written:
		for name in names:
			written.writestr(zipfile.ZipInfo(name, (2026, 12, 27, 12, 0, 0)), b"")
		last = written.getinfo(names[-1]).header_offset
	with open(path, "r+b") as file:
		file.seek(last + 30)  # APPNOTE.TXT 4.3.7
		file.write(b"else")


def archive_damaged(path, *files):
	archive(path, *files)
	with zipfile.ZipFile(path) as read:
		headers = [entry.header_offset for entry in read.infolist()[1:]]
	with open(path, "r+b") as file:
		for header in headers:
			file.seek(header + 26)  # APPNOTE.TXT 4.3.7: how long the name and the extra field are, and then they, and the data.
			name, extra = int.from_bytes(file.read(2), "little"), int.from_bytes(file.read(2), "little")
			file.seek(name + extra, os.SEEK_CUR)
			file.write(b"\xff" * 16)


def archive_packed_otherwise(path, *names):
	archive_with(path, *names)
	with zipfile.ZipFile(path) as read:
		headers = [entry.header_offset for entry in read.infolist()[1:]]
	with open(path, "rb") as file:
		data = bytearray(file.read())
	unknown = (97).to_bytes(2, "little")  # WavPack, APPNOTE.TXT 4.4.5.
	for header in headers:
		data[header + 8:header + 10] = unknown
	at = data.find(b"PK\1\2") + 1
	while (at := data.find(b"PK\1\2", at)) >= 0:
		data[at + 10:at + 12] = unknown
		at += 1
	with open(path, "wb") as file:
		file.write(data)


def archive_that_claims(path, count):
	with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as written:
		for number in range(int(count)):
			written.writestr(f"big/{number:04}", b"")
	with open(path, "rb") as file:
		data = bytearray(file.read())
	# APPNOTE.TXT 4.3.7 and 4.3.12: where the size before compression is in each of the two headers.
	for signature, place in ((b"PK\3\4", 22), (b"PK\1\2", 24)):
		at = data.find(signature)
		while at >= 0:
			data[at + place:at + place + 4] = (0xFFFF_FFF0).to_bytes(4, "little")
			at = data.find(signature, at + 4)
	with open(path, "wb") as file:
		file.write(data)


def children(node):
	return filter(None, (node.get_child_at_index(index) for index in range(node.get_child_count())))


def walk(node):
	yield node
	for child in children(node):
		yield from walk(child)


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


def press_showing(role, description, name=None):
	from gi.repository import Atspi

	for node in walk(accessible_app()):
		if (node.get_role_name(), node.get_description()) == (role, description) and name in (None, node.get_name()) and node.get_state_set().contains(Atspi.StateType.SHOWING):
			if node.get_action_iface().do_action(0):
				return
	sys.exit(f"no {role} that can be seen is described {description!r}")


def text_of(role):
	from gi.repository import Atspi

	for node in walk(accessible_app()):
		if node.get_role_name() == role and node.get_state_set().contains(Atspi.StateType.SHOWING):
			print(Atspi.Text.get_text(node, 0, -1))
			return
	sys.exit(f"no {role} can be seen")


def act(role, action):
	for node in walk(accessible_app()):
		actions = node.get_action_iface() if node.get_role_name() == role else None
		for number in range(actions.get_n_actions()) if actions else ():
			if actions.get_action_name(number) == action:
				if actions.do_action(number):
					return
				sys.exit(f"{action} of the {role} did nothing")
	sys.exit(f"the app has no {role} with the action {action}")


def press_and_escape(role, name, before, after):
	from gi.repository import GLib
	from keyboard import Keyboard

	def dialogs(node, no_deeper_than=3):
		if node.get_role_name() in DIALOGS:
			yield node
		elif no_deeper_than:
			for child in children(node):
				yield from dialogs(child, no_deeper_than - 1)

	app = accessible_app()
	keyboard = Keyboard()  # First, since the window takes a while to hear that there is one.
	known = list(dialogs(app))
	control = next((node for node in walk(app) if node.get_role_name() == role and node.get_name() == name), None)
	if control is None or not control.get_action_iface().do_action(0):
		sys.exit(f"there is no {role} named {name!r} that can be pressed")
	pressed = time.monotonic()
	while time.monotonic() < pressed + PATIENCE:
		try:
			new = next((dialog for dialog in dialogs(app) if dialog not in known), None)
		except GLib.Error:
			continue  # Something went while it was looked at.
		if new is not None:
			# What it asks is read later: it would take longer than the dialog waits.
			keyboard.press(["escape"])
			# It was not there before the press, so it has been there for less than this.
			waited = round((time.monotonic() - pressed) * 1000)
			keyboard.settle(300)
			for said in (node.get_name() or "" for node in walk(new)):
				if len(said) > len(before) + len(after) and said.startswith(before) and said.endswith(after):
					print(waited, said[len(before):len(said) - len(after)])
					return
			sys.exit(f"{waited} ms after that a dialog came, and Escape was pressed; it does not ask “{before}…{after}”, or has gone")
		time.sleep(0.005)
	sys.exit(f"no dialog came within {PATIENCE} seconds")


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
		for file in files if ".diogenes-staging-" in parent else []:
			try:
				if os.path.getsize(os.path.join(parent, file)) > 0:
					return True
			except FileNotFoundError:
				return True  # It is done and has its name. Whoever waits for one that stays finds the last.
	return False


def hold_with(folder, count):
	hold(folder, lambda folder: len(os.listdir(folder)) > int(count))


def hold_when_fewer(folder, count):
	most = 0

	def is_going(folder):
		nonlocal most
		there = len(os.listdir(folder)) - 1  # The archive is among them.
		most = max(most, there)
		return most >= int(count) and there < int(count)

	hold(folder, is_going)


def hold(folder, is_far_enough=has_begun):
	app, deadline = int(os.environ["DIOGENES_HEADLESS_COMMAND_PID"]), time.monotonic() + PATIENCE
	while time.monotonic() < deadline:
		if is_far_enough(folder):
			held = list(workers_of(app))
			for worker in held:
				os.kill(worker, signal.SIGSTOP)
			if held:
				print(*held)
				return
		time.sleep(0.005)
	sys.exit(f"no job of process {app} wrote anything in {folder} within {PATIENCE} seconds, or it was done before it could be held")


def hold_now():
	hold(".", lambda folder: True)


def step(milliseconds, *workers):
	go(*workers)
	time.sleep(int(milliseconds) / 1000)
	for worker in workers:
		os.kill(int(worker), signal.SIGSTOP)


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
	"archive": archive, "archive-of-folders": archive_of_folders, "archive-of-folders-for-nothing": archive_of_folders_for_nothing, "archive-that-claims": archive_that_claims,
	"archive-with": archive_with, "archive-with-a-comment": archive_with_a_comment, "archive-in-doubt": archive_in_doubt, "archive-damaged": archive_damaged, "archive-packed-otherwise": archive_packed_otherwise, "press-showing": press_showing, "text-of": text_of, "hold-now": hold_now, "step": step,
	"act": act, "select-all": select_all, "hold": hold, "hold-with": hold_with, "hold-when-fewer": hold_when_fewer, "go": go, "starve": starve, "feed": feed, "press-and-escape": press_and_escape,
}
DOES[sys.argv[1]](*sys.argv[2:])
