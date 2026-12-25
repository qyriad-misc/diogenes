#!/bin/bash
# Spike S1, a second look at three things the long walk (s1.sh) left open:
# why AppKit cannot show its Move To panel for the shell, what the title bar
# itself offers, and a real open from Finder. Also what Save does once the
# shell has been told the modification time a job left behind (D2.4).
#
# usage: scripts/build.sh s1 && scripts/s1-panels.sh

. "$(dirname "$0")/lib.sh"

SPIKE_OUT="$SPIKE_OUT/s1-panels"
mkdir -p "$SPIKE_OUT"
export DIOGENES_SPIKE_DIR="$SPIKE_OUT/run"
rm -rf "$DIOGENES_SPIKE_DIR"
mkdir -p "$DIOGENES_SPIKE_DIR"

APP="$SPIKE_BUILD/S1Document.app"
BUNDLE_ID=org.diogenes.spike.s1
SPIKE_PROCESS=s1-document
FIXTURES="$HOME/diogenes-spike-panels"

quit_app() {
	app_command quit
	wait_for_exit s1-document 10
}

# mouse <move|click> <x> <y>
mouse() {
	python3 - "$@" <<'PYTHON'
import ctypes, sys, time
cg = ctypes.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
class Point(ctypes.Structure):
    _fields_ = [("x", ctypes.c_double), ("y", ctypes.c_double)]
cg.CGEventCreateMouseEvent.restype = ctypes.c_void_p
cg.CGEventCreateMouseEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint32, Point, ctypes.c_uint32]
cg.CGEventPost.argtypes = [ctypes.c_uint32, ctypes.c_void_p]
x, y = float(sys.argv[2]), float(sys.argv[3])
def post(kind, x, y):
    cg.CGEventPost(0, cg.CGEventCreateMouseEvent(None, kind, Point(x, y), 0))
    time.sleep(0.05)
for step in range(12):  # moved, in steps, so that tracking areas notice
    post(5, x - 11 + step, y)
if sys.argv[1] == "click":
    post(1, x, y)
    post(2, x, y)
PYTHON
}

app_os_log() {
	log show --last 40s --style compact --info --debug --predicate 'process == "s1-document" OR process CONTAINS "openAndSavePanelService"' 2>/dev/null > "$SPIKE_OUT/$STEP.oslog.txt"
	grep -i -E "panel|viewbridge|remoteview|sandbox|deny" "$SPIKE_OUT/$STEP.oslog.txt" | cut -c1-330 | tail -n 25
}

step prepare
pkill -x s1-document 2>/dev/null
rm -rf "$FIXTURES"
mkdir -p "$FIXTURES"
echo "contents" > "$FIXTURES/readme.txt"
(cd "$FIXTURES" && zip -q one.zip readme.txt && cp one.zip finder-open.dgspike && cp one.zip extract-me.dgspike)
"$LSREGISTER" -f "$APP"
defaults write "$BUNDLE_ID" NSQuitAlwaysKeepsWindows -bool false

step title-bar
launch S1_OPEN_RECENT=none -- "$FIXTURES/one.zip"
shot at-rest
# The window is placed at x 120, its title bar centre is near y 222.
mouse move 262 222
sleep 1.5
shot hover
mouse click 262 222
sleep 2
shot clicked
ax_dump "$BUNDLE_ID" clicked
system_events "key code 53"

step save-after-commit-report
# As s1.sh's last step, but the shell is told the new modification time first,
# exactly as Foundation reads it from the file.
cp "$FIXTURES/finder-open.dgspike" "$FIXTURES/.commit.tmp"
touch "$FIXTURES/.commit.tmp"
mv -f "$FIXTURES/.commit.tmp" "$FIXTURES/one.zip"
sleep 2
app_command take-mod-date-from-file
system_events "keystroke \"s\" using command down"
sleep 3
shot
app_log_since_step | grep -E "save|write|ERROR"
pkill -9 -x s1-document
wait_for_exit s1-document 5

step save-with-nothing-changed
# The baseline: Command-S on a shell whose file nobody touched.
launch S1_OPEN_RECENT=none -- "$FIXTURES/one.zip"
system_events "keystroke \"s\" using command down"
sleep 3
shot
app_log_since_step | grep -E "save|write|ERROR"
pkill -9 -x s1-document
wait_for_exit s1-document 5
launch S1_OPEN_RECENT=none -- "$FIXTURES/one.zip"

step move-panel-with-no-writable-types
app_command status
app_command "perform moveDocument:"
sleep 4
shot
app_os_log
dismiss_alerts s1-document
pkill -9 -x s1-document
wait_for_exit s1-document 5

step move-panel-with-default-writable-types
launch S1_OPEN_RECENT=none S1_NO_WRITABLE_TYPES=0 -- "$FIXTURES/one.zip"
app_command "perform moveDocument:"
sleep 4
shot
app_os_log
dismiss_alerts s1-document
system_events "key code 53"
sleep 1

step move-panel-of-an-ad-hoc-swift-app
# The control: not Rust, not our shell, built by Xcode, signed ad hoc.
xcodebuild -project "$SPIKE_ROOT/s3-control/Control.xcodeproj" -target Control -configuration Debug \
	SYMROOT="$DIOGENES_SPIKE_DIR/control" OBJROOT="$DIOGENES_SPIKE_DIR/control-obj" > "$SPIKE_OUT/control-build.log" 2>&1
tail -n 2 "$SPIKE_OUT/control-build.log"
open -a "$DIOGENES_SPIKE_DIR/control/Debug/Control.app" --env "CONTROL_FILE=$FIXTURES/one.zip" --stderr "$SPIKE_OUT/control-stderr.txt"
sleep 8
shot
tail -n 5 "$SPIKE_OUT/control-stderr.txt"
dismiss_alerts Control
pkill -x Control

step finder-open
finder_open "$FIXTURES/finder-open.dgspike"
sleep 3
shot
app_command status
app_log_since_step | grep -E "openDocument|open completion"

step finder-open-of-an-extract
finder_open "$FIXTURES/extract-me.dgspike"
sleep 3
shot
app_log_since_step | grep -E "openDocument|funnel|ERROR"

step collect
quit_app
cp "$DIOGENES_SPIKE_DIR/app.log" "$SPIKE_OUT/app.log"
rm -rf "$DIOGENES_SPIKE_DIR" "$FIXTURES"
echo "evidence is in $SPIKE_OUT"
