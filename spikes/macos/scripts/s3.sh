#!/bin/bash
# Spike S3: everything that can be checked without a person about whether an
# App Intents action in a Swift static library, linked into a Rust executable
# and built outside Xcode's build system, is discoverable.
#
# usage: scripts/build.sh s3 && scripts/s3.sh
#
# The decisive check (the action is listed in Shortcuts and a run returns the
# Rust side's answer) is for a person: see "For the owner" in
# docs/research/macos-spikes.md. This script gathers the evidence short of
# that, and then tries the Shortcuts window through the Accessibility API and
# says plainly how far it got.

. "$(dirname "$0")/lib.sh"

S3_BUILD="$SPIKE_BUILD/s3"
SPIKE_OUT="$SPIKE_OUT/s3"
mkdir -p "$SPIKE_OUT"
export DIOGENES_SPIKE_DIR="$SPIKE_OUT/run"
rm -rf "$DIOGENES_SPIKE_DIR"
mkdir -p "$DIOGENES_SPIKE_DIR"

APP="$SPIKE_BUILD/DiogenesSpikeS3.app"
BUNDLE_ID=org.diogenes.spike.s3
SPIKE_PROCESS=s3-intents
EXECUTABLE="$APP/Contents/MacOS/s3-intents"

# Everything on disk that could be an index of app actions, and which of
# those files mention this app.
index_evidence() {
	echo "--- files under ~/Library that look like an action index:"
	find "$HOME/Library/Shortcuts" "$HOME/Library/Group Containers" "$HOME/Library/Daemon Containers" "$HOME/Library/Application Support" "$HOME/Library/Caches" \
		-maxdepth 6 -type f \( -ipath '*shortcuts*' -o -ipath '*linkd*' -o -ipath '*appintents*' -o -ipath '*toolkit*' \) 2>/dev/null | head -n 200 > "$DIOGENES_SPIKE_DIR/index-files.txt"
	wc -l < "$DIOGENES_SPIKE_DIR/index-files.txt"
	echo "--- of those, the files that contain \"$BUNDLE_ID\" or \"DiogenesSpike\":"
	while IFS= read -r file; do
		if grep -q -a -e "$BUNDLE_ID" -e "DiogenesSpike" "$file" 2>/dev/null; then
			echo "$file"
		fi
	done < "$DIOGENES_SPIKE_DIR/index-files.txt"
	echo "--- Shortcuts' tool database, if there is one:"
	for database in "$HOME"/Library/Shortcuts/ToolKit/*.sqlite; do
		[ -e "$database" ] || continue
		echo "$database"
		sqlite3 "$database" ".tables" 2>&1 | head -n 20
		sqlite3 "$database" "select id from Tools where id like '%diogenes%' or id like '%Diogenes%';" 2>&1 | head -n 20
	done
	echo "--- (end)"
}

intents_log() {
	log show --last "$1" --style compact --info --debug \
		--predicate 'process == "linkd" OR process == "appintentsd" OR subsystem CONTAINS[c] "appintents" OR subsystem CONTAINS[c] "com.apple.link" OR subsystem CONTAINS[c] "shortcuts"' 2>/dev/null \
		| grep -i -E "spike.s3|DiogenesSpike[PC]" | tail -n 200
}

step prepare
pkill -x s3-intents 2>/dev/null
if [ -d "$S3_BUILD" ]; then
	mkdir -p "$SPIKE_OUT/build"
	cp "$S3_BUILD"/*.txt "$S3_BUILD"/*.log "$S3_BUILD"/*.diff "$S3_BUILD"/*.json "$S3_BUILD"/*.swiftconstvalues "$SPIKE_OUT/build/" 2>/dev/null
	cp -R "$S3_BUILD/metadata-early" "$S3_BUILD/metadata-late" "$SPIKE_OUT/build/" 2>/dev/null
fi
{
	echo "## the bundle"
	find "$APP" -type f | sort
	echo "## Metadata.appintents"
	ls -laR "$APP/Contents/Resources/Metadata.appintents" 2>&1
	echo "## version.json"
	cat "$APP/Contents/Resources/Metadata.appintents/version.json" 2>&1
	echo
	echo "## extract.actionsdata (pretty-printed)"
	python3 -m json.tool "$APP/Contents/Resources/Metadata.appintents/extract.actionsdata" 2>&1
} > "$SPIKE_OUT/metadata.txt"
head -n 30 "$SPIKE_OUT/metadata.txt"
{
	echo "## vtool -show-build"
	xcrun vtool -show-build "$EXECUTABLE" 2>&1
	echo "## otool -L (what the Rust executable now links)"
	otool -L "$EXECUTABLE" 2>&1
	echo "## rpaths"
	otool -l "$EXECUTABLE" | grep -A2 LC_RPATH
	echo "## Swift symbols of the intents that survived the link"
	nm -gU "$EXECUTABLE" 2>/dev/null | grep -i "DiogenesSpike" | xcrun swift-demangle | head -n 60
	echo "## Swift type and conformance sections"
	otool -l "$EXECUTABLE" | grep -E "sectname __swift5_(types|proto|fieldmd|reflstr)" 
	echo "## the C entry points Rust exports"
	nm -gU "$EXECUTABLE" 2>/dev/null | grep "diogenes_spike_intents"
	echo "## codesign"
	codesign -dv --verbose=2 "$APP" 2>&1
} > "$SPIKE_OUT/binary.txt" 2>&1
cat "$SPIKE_OUT/binary.txt"
{
	echo "## where Xcode keeps the list of protocols it extracts constant values for"
	DEVELOPER_DIR_PATH="$(xcode-select -p)"
	with_timeout 90 grep -r -l -a "AppShortcutsProvider" "$DEVELOPER_DIR_PATH/../PlugIns" "$DEVELOPER_DIR_PATH/../SharedFrameworks/SwiftBuild.framework" "$DEVELOPER_DIR_PATH/Library/Xcode/Plug-ins" 2>/dev/null | head -n 20
} > "$SPIKE_OUT/xcode-protocol-list.txt" 2>&1
cat "$SPIKE_OUT/xcode-protocol-list.txt"

step before-registration
index_evidence > "$SPIKE_OUT/index-before.txt" 2>&1
cat "$SPIKE_OUT/index-before.txt"

step register-and-launch
"$LSREGISTER" -f "$APP"
"$LSREGISTER" -dump 2>/dev/null | grep -B2 -A12 "$BUNDLE_ID" | head -n 60 > "$SPIKE_OUT/lsregister.txt"
open -a "$APP" --env "DIOGENES_SPIKE_DIR=$DIOGENES_SPIKE_DIR" --stderr "$SPIKE_OUT/stderr.txt" --stdout "$SPIKE_OUT/stdout.txt"
wait_for_log "main pump installed" 20
sleep 5
shot
grep "Shortcuts support" "$DIOGENES_SPIKE_DIR/app.log"

CONTROL="$SPIKE_BUILD/DiogenesSpikeS3Control.app"
if [ -d "$CONTROL" ]; then
	"$LSREGISTER" -f "$CONTROL"
	open -g -a "$CONTROL"
fi

step after-registration
sleep 10
intents_log 3m > "$SPIKE_OUT/intents-log-after-registration.txt"
echo "lines in the unified log from the intents daemons that mention this app: $(wc -l < "$SPIKE_OUT/intents-log-after-registration.txt")"
head -n 25 "$SPIKE_OUT/intents-log-after-registration.txt"
index_evidence > "$SPIKE_OUT/index-after-registration.txt" 2>&1
cat "$SPIKE_OUT/index-after-registration.txt"
echo "--- shortcuts CLI"
with_timeout 20 shortcuts list 2>&1 | head -n 20

step shortcuts-app
open -a Shortcuts
sleep 10
shot launched

# search_library <text>: a new shortcut, with the action library searched.
search_library() {
	system_events 'tell process "Shortcuts" to set frontmost to true' > /dev/null
	system_events 'tell process "Shortcuts" to click menu item "New Shortcut" of menu 1 of menu bar item "File" of menu bar 1' > /dev/null
	sleep 4
	# The menu item puts the keyboard in the library's search field.
	system_events 'tell process "Shortcuts" to click menu item "Search Actions" of menu 1 of menu bar item "Edit" of menu bar 1' > /dev/null
	sleep 1
	system_events "keystroke \"$1\""
	sleep 4
}

# add_and_run <action title> <name for the evidence>
add_and_run() {
	search_library "$1"
	system_events 'key code 125'
	sleep 0.5
	system_events 'key code 36'
	sleep 3
	shot "$2-added"
	system_events 'tell process "Shortcuts" to click menu item "Run" of menu 1 of menu bar item "Shortcut" of menu bar 1' > /dev/null
	sleep 7
	shot "$2-ran"
	dismiss_alerts Shortcuts
}

search_library Diogenes
shot searched
ax_dump com.apple.shortcuts searched
echo "--- does the Shortcuts window mention the spike's actions?"
grep -i -E "name=.*diogenes" "$SPIKE_OUT/$STEP-searched.ax.txt" | head -n 20 || echo "(no element of the Shortcuts window mentions Diogenes; look at the screenshot)"
system_events 'tell process "Shortcuts" to click menu item "Close" of menu 1 of menu bar item "File" of menu bar 1' > /dev/null

step shortcuts-add-and-run
add_and_run "Ping Diogenes Spike" rust
add_and_run "Ping Diogenes Control" control
echo "--- shortcuts the system now has:"
with_timeout 20 shortcuts list --show-identifiers 2>&1 | tee "$SPIKE_OUT/shortcuts-list.txt"
# What each shortcut returns, from the command line.
sed -n 's/.*(\([0-9A-F-]\{36\}\))$/\1/p' "$SPIKE_OUT/shortcuts-list.txt" > "$SPIKE_OUT/shortcuts-ids.txt"
while IFS= read -r id; do
	echo "--- shortcuts run $id"
	with_timeout 40 shortcuts run "$id" --output-type public.utf8-plain-text --output-path "$SPIKE_OUT/output-$id.txt" < /dev/null 2>&1
	echo "exit $?; output: $(cat "$SPIKE_OUT/output-$id.txt" 2>&1)"
done < "$SPIKE_OUT/shortcuts-ids.txt"
echo "--- did Rust see an intent?"
grep "INTENT-" "$DIOGENES_SPIKE_DIR/app.log" || echo "(the Rust entry point was not called in this process)"
# Unfiltered: why a connection was refused does not name the app.
log show --last 2m --style compact --info --debug --predicate 'process == "linkd" OR process == "BackgroundShortcutRunner" OR process == "Control"' 2>/dev/null | tail -n 4000 > "$SPIKE_OUT/linkd-raw.txt"
grep -i -E "team|reject|entitle|valid|denied|mediator" "$SPIKE_OUT/linkd-raw.txt" | cut -c1-400 | tail -n 40

step after-shortcuts
intents_log 5m > "$SPIKE_OUT/intents-log-after-shortcuts.txt"
echo "lines in the unified log from the intents daemons that mention this app: $(wc -l < "$SPIKE_OUT/intents-log-after-shortcuts.txt")"
head -n 25 "$SPIKE_OUT/intents-log-after-shortcuts.txt"
index_evidence > "$SPIKE_OUT/index-after-shortcuts.txt" 2>&1
cat "$SPIKE_OUT/index-after-shortcuts.txt"

step collect
pkill -x Shortcuts 2>/dev/null
pkill -x Control 2>/dev/null
app_command quit
wait_for_exit s3-intents 8
cp "$DIOGENES_SPIKE_DIR/app.log" "$SPIKE_OUT/app.log"
collect_os_log s3-intents oslog.txt
ls "$HOME/Library/Logs/DiagnosticReports/" 2>/dev/null | grep -i s3-intents && cp "$HOME/Library/Logs/DiagnosticReports/"s3-intents* "$SPIKE_OUT/" 2>/dev/null
rm -rf "$DIOGENES_SPIKE_DIR"
echo "S3 evidence is in $SPIKE_OUT"
