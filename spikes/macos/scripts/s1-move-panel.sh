#!/bin/bash
# Spike S1: why can AppKit not show its Move To panel for our shell, when it
# does for an ad-hoc signed Swift app (s1-panels.sh)? Undo the differences
# between the two one at a time and look at each.
#
# usage: scripts/build.sh s1 && scripts/s1-move-panel.sh

. "$(dirname "$0")/lib.sh"

SPIKE_OUT="$SPIKE_OUT/s1-move"
mkdir -p "$SPIKE_OUT"
export DIOGENES_SPIKE_DIR="$SPIKE_OUT/run"
rm -rf "$DIOGENES_SPIKE_DIR"
mkdir -p "$DIOGENES_SPIKE_DIR"

ORIGINAL="$SPIKE_BUILD/S1Document.app"
BUNDLE_ID=org.diogenes.spike.s1
SPIKE_PROCESS=s1-document
FIXTURES="$HOME/diogenes-spike-move"
SUMMARY="$SPIKE_OUT/summary.txt"
: > "$SUMMARY"

# look <how: menu|pump> [VAR=value ...]: launch $APP, ask for the panel, and
# say whether AppKit's own log reports the failure.
look() {
	local how="$1"
	shift
	launch S1_OPEN_RECENT=none "$@" -- "$FIXTURES/one.zip"
	if [ "$how" = menu ]; then
		(with_timeout 12 osascript -e "tell application \"System Events\" to tell (first process whose bundle identifier is \"$BUNDLE_ID\") to click menu item \"Move To…\" of menu 1 of menu bar item \"File\" of menu bar 1" > /dev/null 2>&1 &)
	else
		app_command "perform moveDocument:"
	fi
	sleep 4
	shot
	log show --last 8s --style compact --info --debug --predicate 'process == "s1-document" OR eventMessage CONTAINS[c] "openAndSavePanelService"' > "$SPIKE_OUT/$STEP.oslog.txt" 2>/dev/null
	if grep -q NSViewBridgeErrorServiceBootstrap "$SPIKE_OUT/$STEP.oslog.txt"; then
		echo "$STEP: FAILS (ViewBridge 14)" | tee -a "$SUMMARY"
	else
		echo "$STEP: no ViewBridge error; see the screenshot" | tee -a "$SUMMARY"
	fi
	pkill -9 -x s1-document
	wait_for_exit s1-document 5
}

# variant <name>: a copy of the bundle to change; sets APP.
variant() {
	APP="$SPIKE_BUILD/move-$1/S1Document.app"
	rm -rf "$SPIKE_BUILD/move-$1"
	mkdir -p "$SPIKE_BUILD/move-$1"
	cp -R "$ORIGINAL" "$APP"
}

seal() {
	codesign --force --sign - "$APP" 2>&1
	"$LSREGISTER" -f "$APP"
}

rm -rf "$FIXTURES"
mkdir -p "$FIXTURES"
echo contents > "$FIXTURES/readme.txt"
(cd "$FIXTURES" && zip -q one.zip readme.txt)
defaults write "$BUNDLE_ID" NSQuitAlwaysKeepsWindows -bool false
APP="$ORIGINAL"
"$LSREGISTER" -f "$APP"

step baseline
look pump
step chosen-from-the-menu
look menu
step no-toolbar
look pump S1_TOOLBAR=0
step entire-file-loaded
look pump S1_ENTIRE_FILE_LOADED=1
step not-autosaving
look pump S1_AUTOSAVES_IN_PLACE=0

step plist-minimum-14
variant plist-minimum
plutil -replace LSMinimumSystemVersion -string 14.0 "$APP/Contents/Info.plist"
seal
look pump

step plist-region-and-platform
variant plist-region
plutil -insert CFBundleDevelopmentRegion -string en "$APP/Contents/Info.plist"
plutil -insert CFBundleSupportedPlatforms -json '["MacOSX"]' "$APP/Contents/Info.plist"
seal
look pump

step binary-minimum-14
variant binary-minimum
(cd "$SPIKE_ROOT" && MACOSX_DEPLOYMENT_TARGET=14.0 cargo build -p s1-document --target-dir "$SPIKE_BUILD/target-14" 2>&1 | tail -n 1)
cp "$SPIKE_BUILD/target-14/debug/s1-document" "$APP/Contents/MacOS/s1-document"
plutil -replace LSMinimumSystemVersion -string 14.0 "$APP/Contents/Info.plist"
seal
look pump

step everything-at-once
plutil -insert CFBundleDevelopmentRegion -string en "$APP/Contents/Info.plist"
plutil -insert CFBundleSupportedPlatforms -json '["MacOSX"]' "$APP/Contents/Info.plist"
seal
look menu S1_TOOLBAR=0 S1_ENTIRE_FILE_LOADED=1 S1_NO_WRITABLE_TYPES=0

cp "$DIOGENES_SPIKE_DIR/app.log" "$SPIKE_OUT/app.log"
rm -rf "$DIOGENES_SPIKE_DIR" "$FIXTURES"
echo "--- summary"
cat "$SUMMARY"
