#!/bin/bash
# Spike S1: walks the never-dirty NSDocument shell through the checklist of
# decision 0006 (Deferred 2) and leaves evidence for every item in $SPIKE_OUT.
#
# usage: scripts/build.sh s1 && scripts/s1.sh
#
# Each step leaves a screenshot, and where useful an accessibility dump, named
# after the step. The app's own log (app.log) carries a marker line per step,
# so "what did AppKit call, on which thread, because of this" can be read off.
#
# The script does not stop at the first surprise: a step that fails says so
# and the next one runs, because a run on a hosted runner is expensive.

. "$(dirname "$0")/lib.sh"

SPIKE_OUT="$SPIKE_OUT/s1"
mkdir -p "$SPIKE_OUT"
export DIOGENES_SPIKE_DIR="$SPIKE_OUT/run"
rm -rf "$DIOGENES_SPIKE_DIR"
mkdir -p "$DIOGENES_SPIKE_DIR"

APP="$SPIKE_BUILD/S1Document.app"
BUNDLE_ID=org.diogenes.spike.s1
SPIKE_PROCESS=s1-document
FIXTURES="$HOME/diogenes-spike-fixtures"
VOLUME_NAME=DiogenesSpikeVol

# ---------------------------------------------------------------------------
# helpers particular to S1
# ---------------------------------------------------------------------------

# launch [VAR=value ...] [-- file ...]: starts the app through LaunchServices,
# the way Finder and the Dock do, with the given extra environment.
launch() {
	local arguments=(-a "$APP" --env "DIOGENES_SPIKE_DIR=$DIOGENES_SPIKE_DIR" --stderr "$SPIKE_OUT/stderr-$STEP.txt" --stdout "$SPIKE_OUT/stdout-$STEP.txt")
	while [ $# -gt 0 ] && [ "$1" != "--" ]; do
		arguments+=(--env "$1")
		shift
	done
	if [ $# -gt 0 ]; then
		shift
		arguments+=("$@")
	fi
	echo "launch-marker $STEP" >> "$DIOGENES_SPIKE_DIR/app.log"
	open "${arguments[@]}"
	# The pump line is written once per launch; wait for one after our marker.
	local waited=0
	until awk -v marker="launch-marker $STEP" 'found && /main pump installed/ { ok = 1 } $0 == marker { found = 1 } END { exit ok ? 0 : 1 }' "$DIOGENES_SPIKE_DIR/app.log"; do
		sleep 0.25
		waited=$((waited + 1))
		if [ "$waited" -ge 80 ]; then
			echo "WARNING: the app did not come up within 20 s"
			[ -s "$SPIKE_OUT/stderr-$STEP.txt" ] && tail -n 20 "$SPIKE_OUT/stderr-$STEP.txt"
			return 1
		fi
	done
	sleep 2
}

# open_file <path>: hand a file to the (running or not) app the way a
# double-click does when the app is the chosen handler.
open_file() {
	open -a "$APP" "$1"
	sleep 2.5
}

quit_app() {
	app_command dump-overrides
	app_command quit
	wait_for_exit s1-document 10
}

observe() {
	app_command status
	shot "${1:-}"
}

make_zip() {
	local directory
	directory="$(mktemp -d)"
	echo "contents of $1" > "$directory/readme.txt"
	(cd "$directory" && zip -q "$FIXTURES/$1" readme.txt)
	rm -rf "$directory"
}

# ---------------------------------------------------------------------------
# preparation
# ---------------------------------------------------------------------------

step prepare
pkill -x s1-document 2>/dev/null
rm -rf "$FIXTURES"
mkdir -p "$FIXTURES"
for name in alpha.zip beta.zip gamma.zip delta.zip extract-me.zip readonly.zip replacement.zip trashme.zip; do
	make_zip "$name"
done
for name in finder-open extract-me; do
	cp "$FIXTURES/alpha.zip" "$FIXTURES/$name.dgspike"
done
chmod 444 "$FIXTURES/readonly.zip"
(cd "$FIXTURES" && tar cf viewer.tar alpha.zip)
mkdir -p "$HOME/Downloads"
cp "$FIXTURES/alpha.zip" "$HOME/Downloads/diogenes-spike-downloaded.zip"
# What a browser leaves on a download.
xattr -w com.apple.quarantine "0083;$(printf '%x' "$(date +%s)");Safari;" "$HOME/Downloads/diogenes-spike-downloaded.zip"
ls -la "$FIXTURES"

"$LSREGISTER" -f "$APP"
defaults delete "$BUNDLE_ID" 2>/dev/null
rm -rf "$HOME/Library/Saved Application State/$BUNDLE_ID.savedState"

{
	echo "## vtool -show-build"
	xcrun vtool -show-build "$APP/Contents/MacOS/s1-document"
	echo "## otool -L"
	otool -L "$APP/Contents/MacOS/s1-document"
	echo "## codesign -dv"
	codesign -dv --verbose=2 "$APP" 2>&1
	echo "## non-Rust sources in the bundle"
	find "$APP" -type f
} > "$SPIKE_OUT/binary.txt" 2>&1
cat "$SPIKE_OUT/binary.txt"

# ---------------------------------------------------------------------------
# A. the shell as ruled; File menu has openDocument: and nothing about recents
# ---------------------------------------------------------------------------

step open-by-launchservices
if ! launch S1_OPEN_RECENT=none -- "$FIXTURES/alpha.zip"; then
	echo "FATAL: the S1 app did not start; nothing further can be learned in this run."
	cat "$SPIKE_OUT"/stderr-*.txt 2>/dev/null | tail -n 60
	cp "$DIOGENES_SPIKE_DIR/app.log" "$SPIKE_OUT/app.log"
	collect_os_log s1-document oslog.txt
	exit 1
fi
observe
ax_dump "$BUNDLE_ID"
app_command menu-dump

step open-by-finder
# The real thing: Finder sends the open-documents event.
with_timeout 30 osascript -e "tell application \"Finder\" to open (POSIX file \"$FIXTURES/finder-open.dgspike\" as alias)" 2>&1 || echo "(Finder open failed or timed out)"
sleep 3
observe
dismiss_alerts Finder
app_command "close-named finder-open"

step open-recent-menu
app_command menu-dump
ax_dump "$BUNDLE_ID"
# Show the File menu on screen. Clicking a menu through System Events returns
# only when the menu closes, so do it in the background and dismiss it after.
system_events "set frontmost of (first process whose bundle identifier is \"$BUNDLE_ID\") to true"
(with_timeout 12 osascript -e "tell application \"System Events\" to tell (first process whose bundle identifier is \"$BUNDLE_ID\") to click menu bar item \"File\" of menu bar 1" > /dev/null 2>&1 &)
sleep 2
shot file-menu
(with_timeout 12 osascript -e "tell application \"System Events\" to tell (first process whose bundle identifier is \"$BUNDLE_ID\") to click menu item \"Open Recent\" of menu 1 of menu bar item \"File\" of menu bar 1" > /dev/null 2>&1 &)
sleep 2
shot open-recent-submenu
system_events "key code 53"
sleep 0.5
system_events "key code 53"
sleep 1

step rename-in-finder
with_timeout 30 osascript -e "tell application \"Finder\" to set name of (POSIX file \"$FIXTURES/alpha.zip\" as alias) to \"alpha-renamed.zip\"" 2>&1 || echo "(Finder rename failed or timed out)"
sleep 3
observe
ls -la "$FIXTURES"

step rename-by-mv
# What a shell or another program does: rename(2), no file coordination.
open_file "$FIXTURES/beta.zip"
mv "$FIXTURES/beta.zip" "$FIXTURES/beta-moved.zip"
sleep 3
app_command status
# Does AppKit notice when the app is activated again?
system_events "set frontmost of process \"Finder\" to true"
sleep 1
open -a "$APP"
sleep 2
observe after-reactivation
app_command "close-named beta"

step replaced-by-worker-rename
# Exactly what the job engine's commit does (0008): write beside, rename over.
cp "$FIXTURES/replacement.zip" "$FIXTURES/.commit.tmp"
echo "extra bytes so that size and mtime differ" >> "$FIXTURES/.commit.tmp"
mv -f "$FIXTURES/.commit.tmp" "$FIXTURES/alpha-renamed.zip"
sleep 3
observe
system_events "set frontmost of process \"Finder\" to true"
sleep 1
open -a "$APP"
sleep 2
observe after-reactivation
ax_dump "$BUNDLE_ID"
# D2.4: tell the shell the modification time from the job's commit report.
app_command "set-mod-date $(stat -f %m "$FIXTURES/alpha-renamed.zip")"
app_command status
# The first recorded run lost the file from Open Recent at this point.
app_command note-recent
app_command status

step replaced-by-swap
# The same commit done with renamex_np(RENAME_SWAP), then with
# NSFileManager's replaceItemAtURL: do recents survive either?
cp "$FIXTURES/replacement.zip" "$FIXTURES/.commit.tmp"
python3 -c 'import ctypes, os, sys
libc = ctypes.CDLL(None, use_errno=True)
print("renamex_np(RENAME_SWAP):", libc.renamex_np(sys.argv[1].encode(), sys.argv[2].encode(), 2), os.strerror(ctypes.get_errno()))' "$FIXTURES/.commit.tmp" "$FIXTURES/alpha-renamed.zip"
rm -f "$FIXTURES/.commit.tmp"
sleep 3
app_command status
app_command note-recent
cp "$FIXTURES/replacement.zip" "$FIXTURES/.commit.tmp"
with_timeout 20 osascript -l JavaScript -e "ObjC.import('Foundation'); var u = p => \$.NSURL.fileURLWithPath(p); 'replaceItemAtURL: ' + \$.NSFileManager.defaultManager.replaceItemAtURLWithItemAtURLBackupItemNameOptionsResultingItemURLError(u('$FIXTURES/alpha-renamed.zip'), u('$FIXTURES/.commit.tmp'), \$(), 0, null, null)" 2>&1
sleep 3
observe

step modified-in-place
# Not what our jobs do, but what another program might: write into the file.
echo "appended by something else" >> "$FIXTURES/alpha-renamed.zip"
sleep 3
observe
system_events "set frontmost of process \"Finder\" to true"
sleep 1
open -a "$APP"
sleep 2
observe after-reactivation

step rename-after-replacement
# After its inode was swapped under it, does the document still follow the file?
with_timeout 30 osascript -e "tell application \"Finder\" to set name of (POSIX file \"$FIXTURES/alpha-renamed.zip\" as alias) to \"alpha-again.zip\"" 2>&1 || echo "(Finder rename failed or timed out)"
sleep 3
observe

step title-bar-rename
# File > Rename… is the same action the title bar's own rename uses.
open -a "$APP"
sleep 1
app_command "perform renameDocument:"
sleep 1.5
shot editing
ax_dump "$BUNDLE_ID" editing
system_events "keystroke \"titlebar-renamed\""
sleep 0.5
system_events "key code 36"
sleep 3
observe
ls -la "$FIXTURES"

step title-bar-popover
# Click the title itself: on an autosaving document this opens the popover
# with Name, Tags and Where.
with_timeout 30 osascript <<APPLESCRIPT 2>&1 || echo "(title click failed or timed out)"
tell application "System Events" to tell (first process whose bundle identifier is "$BUNDLE_ID")
	set frontmost to true
	set w to window 1
	set titleElements to (every static text of w)
	if (count of titleElements) is 0 then return "no static text in the window to click"
	set p to position of item 1 of titleElements
	set s to size of item 1 of titleElements
	click at {(item 1 of p) + ((item 1 of s) div 2), (item 2 of p) + ((item 2 of s) div 2)}
	return "clicked the title at " & ((item 1 of p) + ((item 1 of s) div 2)) & "," & ((item 2 of p) + ((item 2 of s) div 2))
end tell
APPLESCRIPT
sleep 2
shot
ax_dump "$BUNDLE_ID"
system_events "key code 53"
sleep 1

step close-with-veto
# D4.6: who is asked, in what order, and does a "no" from the window delegate hold?
app_command "veto-close on"
app_command "perform performClose:"
sleep 1.5
observe
app_command "veto-close off"

step close-by-close-button
with_timeout 30 osascript -e "tell application \"System Events\" to tell (first process whose bundle identifier is \"$BUNDLE_ID\") to click (first button of window 1 whose subrole is \"AXCloseButton\")" 2>&1 || echo "(pressing the close button failed or timed out)"
sleep 2
observe

step extract-disposition-open
# The funnel completes with NSUserCancelledError and no document. Is anything shown?
open_file "$FIXTURES/extract-me.zip"
observe by-launchservices
with_timeout 30 osascript -e "tell application \"Finder\" to open (POSIX file \"$FIXTURES/extract-me.dgspike\" as alias)" 2>&1 || echo "(Finder open failed or timed out)"
sleep 3
observe by-finder
app_command "open $FIXTURES/extract-me.zip"
sleep 1.5
observe by-the-store
ax_dump "$BUNDLE_ID"
dismiss_alerts Finder
dismiss_alerts s1-document

step open-read-only
open_file "$FIXTURES/readonly.zip"
observe
app_command menu-dump

step open-from-downloads
open_file "$HOME/Downloads/diogenes-spike-downloaded.zip"
observe
ax_dump "$BUNDLE_ID"

step open-viewer-role
open_file "$FIXTURES/viewer.tar"
observe
app_command menu-dump

step file-deleted-by-rm
open_file "$FIXTURES/delta.zip"
rm -f "$FIXTURES/delta.zip"
sleep 3
observe
system_events "set frontmost of process \"Finder\" to true"
sleep 1
open -a "$APP"
sleep 2
observe after-reactivation

step file-trashed-in-finder
open_file "$FIXTURES/trashme.zip"
with_timeout 30 osascript -e "tell application \"Finder\" to delete (POSIX file \"$FIXTURES/trashme.zip\" as alias)" 2>&1 || echo "(Finder delete failed or timed out)"
sleep 3
observe

step cross-volume-move
app_command close-documents
sleep 1
rm -f "$DIOGENES_SPIKE_DIR/volume.dmg"
hdiutil create -size 900m -fs APFS -volname "$VOLUME_NAME" "$DIOGENES_SPIKE_DIR/volume.dmg" > /dev/null && hdiutil attach "$DIOGENES_SPIKE_DIR/volume.dmg" > /dev/null
ls -d "/Volumes/$VOLUME_NAME" || echo "(the test volume is not mounted)"
# Real blocks, so that a copy across volumes takes measurable time.
dd if=/dev/urandom of="$FIXTURES/big.zip" bs=1m count=700 2> /dev/null
ls -la "$FIXTURES/big.zip"
open_file "$FIXTURES/big.zip"
app_command status
app_command "move-to /Volumes/$VOLUME_NAME/big-moved.zip"
wait_for_log "moveToURL completion handler" 90
sleep 1
observe
echo "--- main-thread stalls logged during the move:"
app_log_since_step | grep MAIN-THREAD-STALL || echo "(none)"
ls -la "/Volumes/$VOLUME_NAME" "$FIXTURES/big.zip" 2>&1
echo "--- can the volume be ejected while the document is open?"
with_timeout 30 osascript -e "tell application \"Finder\" to eject disk \"$VOLUME_NAME\"" 2>&1
sleep 3
ls -d "/Volumes/$VOLUME_NAME" 2>&1
observe after-eject-attempt
dismiss_alerts Finder

step move-to-panel
open_file "$FIXTURES/gamma.zip"
app_command "perform moveDocument:"
sleep 3
shot
ax_dump "$BUNDLE_ID"
dismiss_alerts s1-document
system_events "key code 53"
sleep 1
app_command status

step open-panel
# Is it the move panel, or every panel that lives in another process?
system_events "keystroke \"o\" using command down"
sleep 4
shot
dismiss_alerts s1-document
system_events "key code 53"
sleep 1
app_command status

step move-to-panel-in-textedit
# The control: the same command in an app of Apple's.
echo "a text file" > "$FIXTURES/control.txt"
open -a TextEdit "$FIXTURES/control.txt"
sleep 3
(with_timeout 12 osascript -e "tell application \"System Events\" to tell process \"TextEdit\"" -e "click menu item \"Move To…\" of menu 1 of menu bar item \"File\" of menu bar 1" -e "end tell" 2>&1 &)
sleep 4
shot
dismiss_alerts TextEdit
pkill -x TextEdit

step quit-deferred
# D4.7: answer "later", then no; ask again, answer "later", then yes.
app_command close-documents
app_command "terminate-later on"
with_timeout 20 osascript -e "tell application \"System Events\" to tell (first process whose bundle identifier is \"$BUNDLE_ID\")" -e "set frontmost to true" -e "keystroke \"q\" using command down" -e "end tell" 2>&1
sleep 3
pgrep -x s1-document > /dev/null && echo "still running after the store said no"
app_command dump-overrides
system_events "keystroke \"q\" using command down"
wait_for_exit s1-document 10 && echo "exited after the store said yes"
hdiutil detach "/Volumes/$VOLUME_NAME" -force > /dev/null 2>&1
rm -f "$FIXTURES/big.zip" "$DIOGENES_SPIKE_DIR/volume.dmg"

# ---------------------------------------------------------------------------
# B. restoration, with the other Open Recent variant
# ---------------------------------------------------------------------------

step restoration-first-run
# "Close windows when quitting an application" is on by default, which turns
# restoration off for a normal quit. Turn it the other way for this app.
defaults write "$BUNDLE_ID" NSQuitAlwaysKeepsWindows -bool true
launch S1_OPEN_RECENT=clear-item -- "$FIXTURES/gamma.zip"
observe
app_command menu-dump
ax_dump "$BUNDLE_ID"
(with_timeout 12 osascript -e "tell application \"System Events\" to tell (first process whose bundle identifier is \"$BUNDLE_ID\") to click menu bar item \"File\" of menu bar 1" > /dev/null 2>&1 &)
sleep 2
(with_timeout 12 osascript -e "tell application \"System Events\" to tell (first process whose bundle identifier is \"$BUNDLE_ID\") to click menu item \"Open Recent\" of menu 1 of menu bar item \"File\" of menu bar 1" > /dev/null 2>&1 &)
sleep 2
shot open-recent-submenu
system_events "key code 53"
sleep 0.5
system_events "key code 53"
sleep 1
# Quit the way the Quit menu item does.
app_command dump-overrides
app_command "perform terminate:"
wait_for_exit s1-document 10
ls -la "$HOME/Library/Saved Application State/$BUNDLE_ID.savedState" 2>&1

step restoration-relaunch
launch S1_OPEN_RECENT=clear-item
observe
grep -h -A3 panicked "$SPIKE_OUT/stderr-$STEP.txt"
ax_dump "$BUNDLE_ID"
quit_app

# ---------------------------------------------------------------------------
# C. controls: what do the declarations of D2.2 buy?
# ---------------------------------------------------------------------------

step control-not-autosaving
defaults write "$BUNDLE_ID" NSQuitAlwaysKeepsWindows -bool false
launch S1_OPEN_RECENT=none S1_AUTOSAVES_IN_PLACE=0 -- "$FIXTURES/gamma.zip"
observe
app_command menu-dump
ax_dump "$BUNDLE_ID"
quit_app

step control-default-writable-types
launch S1_OPEN_RECENT=none S1_NO_WRITABLE_TYPES=0 -- "$FIXTURES/gamma.zip"
observe
app_command menu-dump
quit_app

step save-and-duplicate-on-a-shell
# AppKit offers Save and Duplicate to a document with no writable types.
# D2.3 disables them; this is what they would do if we did not, just after a
# job has replaced the file.
launch S1_OPEN_RECENT=none -- "$FIXTURES/gamma.zip"
cp "$FIXTURES/replacement.zip" "$FIXTURES/.commit.tmp"
mv -f "$FIXTURES/.commit.tmp" "$FIXTURES/gamma.zip"
sleep 2
system_events "keystroke \"s\" using command down"
sleep 3
shot save
dismiss_alerts s1-document
system_events "keystroke \"s\" using {command down, shift down}"
sleep 3
shot duplicate
dismiss_alerts s1-document
app_command status
quit_app

# ---------------------------------------------------------------------------
# collection
# ---------------------------------------------------------------------------

step collect
cp "$DIOGENES_SPIKE_DIR/app.log" "$SPIKE_OUT/app.log"
collect_os_log s1-document oslog.txt
ls "$HOME/Library/Logs/DiagnosticReports/" 2>/dev/null | grep -i s1-document && cp "$HOME/Library/Logs/DiagnosticReports/"s1-document* "$SPIKE_OUT/" 2>/dev/null
defaults read "$BUNDLE_ID" > "$SPIKE_OUT/defaults.txt" 2>&1
echo "--- anything AppKit presented as an error:"
grep ERROR-PRESENTATION "$SPIKE_OUT/app.log" || echo "(nothing)"
echo "--- anything the shell was asked that it must never be asked:"
grep UNEXPECTED "$SPIKE_OUT/app.log" || echo "(nothing)"
echo "--- overrides that ran off the main thread:"
grep "OFF-MAIN" "$SPIKE_OUT/app.log" | grep override | sed 's/^[0-9.]* //' | sort | uniq -c || echo "(none)"
echo "--- the last override table:"
awk '/override-table begin/ { table = "" } /override-table/ { table = table $0 "\n" } END { printf "%s", table }' "$SPIKE_OUT/app.log"
rm -rf "$DIOGENES_SPIKE_DIR"
echo "S1 evidence is in $SPIKE_OUT"
