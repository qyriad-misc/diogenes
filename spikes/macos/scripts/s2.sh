#!/bin/bash
# Spike S2: drives the Rust-declared Cocoa Scripting classes with osascript,
# and finds out what Automation consent (TCC) does to that on this machine.
#
# usage: scripts/build.sh s2 && scripts/s2.sh
#
# Environment:
#   S2_GRANT=auto   (default) if the first Apple event is refused or hangs,
#                   try the remedies below, in order, and say which one worked
#   S2_GRANT=tcc    apply remedy 2 before the first event, to learn whether it
#                   is enough by itself
#   S2_GRANT=never  only observe; change nothing. Use this on a Mac you care
#                   about: you will be asked for consent in the normal way.
#
# The remedies, least invasive first:
#   1. press "Allow" on the consent prompt through System Events;
#   2. copy the Automation rows the hosted image already has for Finder,
#      retargeted at this app, into the user's TCC database. This is what the
#      runner image's own provisioning does for Finder and System Events. It
#      needs System Integrity Protection off, which hosted runners have and a
#      normal Mac does not, and it belongs nowhere but a throwaway runner.

. "$(dirname "$0")/lib.sh"

SPIKE_OUT="$SPIKE_OUT/s2"
mkdir -p "$SPIKE_OUT"
export DIOGENES_SPIKE_DIR="$SPIKE_OUT/run"
rm -rf "$DIOGENES_SPIKE_DIR"
mkdir -p "$DIOGENES_SPIKE_DIR"

APP="$SPIKE_BUILD/S2Scripting.app"
BUNDLE_ID=org.diogenes.spike.s2
SPIKE_PROCESS=s2-scripting
RESULTS="$SPIKE_OUT/probes.txt"
USER_TCC="$HOME/Library/Application Support/com.apple.TCC/TCC.db"
SYSTEM_TCC="/Library/Application Support/com.apple.TCC/TCC.db"
: "${S2_GRANT:=auto}"

now_ms() {
	perl -MTime::HiRes=time -e 'printf "%d\n", time * 1000'
}

# probe <name> <timeout seconds> <osascript arguments...>
# Records the script, its output, its exit status and how long it took.
CONSECUTIVE_TIMEOUTS=0
probe() {
	local name="$1" seconds="$2"
	shift 2
	local started ended status
	if [ "$CONSECUTIVE_TIMEOUTS" -ge 3 ]; then
		echo "### $name: SKIPPED, the three probes before it all timed out" | tee -a "$RESULTS"
		return 1
	fi
	started="$(now_ms)"
	with_timeout "$seconds" osascript "$@" > "$DIOGENES_SPIKE_DIR/probe.out" 2> "$DIOGENES_SPIKE_DIR/probe.err"
	status=$?
	ended="$(now_ms)"
	if [ "$status" = 142 ]; then
		CONSECUTIVE_TIMEOUTS=$((CONSECUTIVE_TIMEOUTS + 1))
	else
		CONSECUTIVE_TIMEOUTS=0
	fi
	{
		echo "### $name"
		echo "osascript $*"
		echo "exit $status after $((ended - started)) ms$([ "$status" = 142 ] && echo ' (KILLED BY TIMEOUT)')"
		echo "stdout: $(cat "$DIOGENES_SPIKE_DIR/probe.out")"
		echo "stderr: $(cat "$DIOGENES_SPIKE_DIR/probe.err")"
		echo
	} | tee -a "$RESULTS"
	return "$status"
}

tell_app() {
	echo "tell application id \"$BUNDLE_ID\" to $*"
}

tcc_rows() {
	echo "--- Automation (kTCCServiceAppleEvents) rows, user database:"
	sqlite3 "$USER_TCC" "select client, auth_value, indirect_object_identifier from access where service = 'kTCCServiceAppleEvents' order by 3, 1;" 2>&1
	echo "--- Automation rows, system database:"
	sudo -n sqlite3 "$SYSTEM_TCC" "select client, auth_value, indirect_object_identifier from access where service = 'kTCCServiceAppleEvents' order by 3, 1;" 2>&1
}

tcc_log() {
	log show --last "$1" --style compact --info --debug --predicate 'subsystem == "com.apple.TCC"' 2>/dev/null \
		| grep -i -E "AppleEvents|$BUNDLE_ID|osascript" | tail -n 60
}

step prepare
pkill -x s2-scripting 2>/dev/null
: > "$RESULTS"
"$LSREGISTER" -f "$APP"
{
	echo "## csrutil status"
	csrutil status 2>&1
	echo "## who runs this"
	id -un
	ps -o pid=,ppid=,comm= -p $$ -p $PPID 2>&1
	echo "## the dictionary as the system reads it (sdef)"
	sdef "$APP" 2>&1
	echo "## vtool -show-build"
	xcrun vtool -show-build "$APP/Contents/MacOS/s2-scripting" 2>&1
} > "$SPIKE_OUT/environment.txt" 2>&1
head -n 12 "$SPIKE_OUT/environment.txt"
tcc_rows > "$SPIKE_OUT/tcc-before.txt" 2>&1
cat "$SPIKE_OUT/tcc-before.txt"

# start_app [VAR=value]: launches the app and waits until it is up.
start_app() {
	echo "launch-marker $STEP" >> "$DIOGENES_SPIKE_DIR/app.log"
	open -a "$APP" --env "DIOGENES_SPIKE_DIR=$DIOGENES_SPIKE_DIR" --env "${1:-S2_ENTRIES=per-call}" --stderr "$SPIKE_OUT/stderr.txt" --stdout "$SPIKE_OUT/stdout.txt"
	local waited=0
	until awk -v marker="launch-marker $STEP" 'found && /main pump installed/ { ok = 1 } $0 == marker { found = 1 } END { exit ok ? 0 : 1 }' "$DIOGENES_SPIKE_DIR/app.log"; do
		sleep 0.25
		waited=$((waited + 1))
		[ "$waited" -ge 80 ] && return 1
	done
	# Not implied: the loop's own status is that of the last test above.
	return 0
}

# restart_app [VAR=value]: also when its main thread is stuck.
restart_app() {
	app_command dump-overrides
	pkill -9 -x s2-scripting
	wait_for_exit s2-scripting 5
	CONSECUTIVE_TIMEOUTS=0
	start_app "$@"
	sleep 1
}

clone_tcc_rows() {
	# Clone the image's own Finder rows, retargeted at this app.
	local clone="create temp table spike as select * from access where service = 'kTCCServiceAppleEvents' and indirect_object_identifier = 'com.apple.finder';
		update spike set indirect_object_identifier = '$BUNDLE_ID', indirect_object_code_identity = NULL, auth_value = 2;
		insert or replace into access select * from spike;
		select 'rows cloned: ' || count(*) from spike;"
	echo "user database:"
	sqlite3 "$USER_TCC" "$clone" 2>&1
	echo "system database:"
	sudo -n sqlite3 "$SYSTEM_TCC" "$clone" 2>&1
}

if [ "$S2_GRANT" = tcc ]; then
	step grant-by-tcc-database-first
	clone_tcc_rows | tee "$SPIKE_OUT/tcc-insert.txt"
fi

step launch
if ! start_app; then
	echo "FATAL: the S2 app did not start; nothing further can be learned in this run."
	tail -n 60 "$SPIKE_OUT/stderr.txt" 2>/dev/null
	cp "$DIOGENES_SPIKE_DIR/app.log" "$SPIKE_OUT/app.log" 2>/dev/null
	collect_os_log s2-scripting oslog.txt
	exit 1
fi
sleep 1
shot

# ---------------------------------------------------------------------------
# What happens to an Apple event from osascript when nobody has consented?
# ---------------------------------------------------------------------------

step first-event-without-consent
GRANTED_BY="nothing was needed (S2_GRANT=$S2_GRANT)"
if probe "first event, no consent given" 20 -e "$(tell_app 'get name of front document')"; then
	echo "The first Apple event went through with no consent step."
else
	sleep 1
	shot consent-prompt
	system_events 'get name of every window of process "UserNotificationCenter"' | tee "$SPIKE_OUT/consent-prompt-windows.txt"
	tcc_log 2m > "$SPIKE_OUT/tcc-log-first-event.txt"
	tail -n 15 "$SPIKE_OUT/tcc-log-first-event.txt"
	GRANTED_BY="NOT GRANTED"

	if [ "$S2_GRANT" = auto ]; then
		step grant-by-pressing-allow
		# The prompt, if one is up, belongs to UserNotificationCenter.
		with_timeout 20 osascript <<'APPLESCRIPT' 2>&1 | tee "$SPIKE_OUT/press-allow.txt"
tell application "System Events"
	if not (exists process "UserNotificationCenter") then return "there is no UserNotificationCenter process, so no prompt to press"
	tell process "UserNotificationCenter"
		if (count of windows) is 0 then return "UserNotificationCenter has no window"
		set names to name of every button of window 1
		repeat with candidate in {"Allow", "OK"}
			if names contains (candidate as text) then
				click button (candidate as text) of window 1
				return "pressed \"" & candidate & "\"; the buttons were: " & (names as text)
			end if
		end repeat
		return "no Allow button; the buttons were: " & (names as text)
	end tell
end tell
APPLESCRIPT
		sleep 2
		shot
		if probe "after pressing Allow" 20 -e "$(tell_app 'get name of front document')"; then
			GRANTED_BY="pressing Allow on the consent prompt through System Events"
		else
			step grant-by-tcc-database
			pkill -x UserNotificationCenter 2>/dev/null
			clone_tcc_rows | tee "$SPIKE_OUT/tcc-insert.txt"
			sleep 1
			if probe "after inserting TCC rows" 20 -e "$(tell_app 'get name of front document')"; then
				GRANTED_BY="inserting Automation rows for this app into the TCC database"
			else
				# tccd may have cached the earlier answer.
				sudo -n killall tccd 2>/dev/null
				killall tccd 2>/dev/null
				sleep 2
				if probe "after inserting TCC rows and restarting tccd" 20 -e "$(tell_app 'get name of front document')"; then
					GRANTED_BY="inserting Automation rows for this app into the TCC database and restarting tccd"
				fi
			fi
			tcc_log 2m > "$SPIKE_OUT/tcc-log-after-grant.txt"
		fi
	fi
fi
echo "Automation consent for osascript -> $BUNDLE_ID: $GRANTED_BY" | tee "$SPIKE_OUT/consent-outcome.txt"
CONSECUTIVE_TIMEOUTS=0
tcc_rows > "$SPIKE_OUT/tcc-after.txt" 2>&1

# ---------------------------------------------------------------------------
# The checklist, from osascript
# ---------------------------------------------------------------------------

step probes
probe "application name (no class of ours involved)" 20 -e "$(tell_app 'get name')"
probe "name of front document" 20 -e "$(tell_app 'get name of front document')"
probe "count documents" 20 -e "$(tell_app 'count documents')"
probe "name of every document" 20 -e "$(tell_app 'get name of every document')"
probe "a document as an object (objectSpecifier)" 20 -e "$(tell_app 'get document 1')"
probe "document by name" 20 -e "$(tell_app 'get id of document "big.zip"')"
probe "document by id" 20 -e "$(tell_app 'get name of document id "doc-2"')"
probe "scalar property through KVC (entry count)" 20 -e "$(tell_app 'get entry count of document 1')"
probe "whose: count entries whose name ends with .raw" 20 -e "$(tell_app 'count (entries of document 1 whose name ends with ".raw")')"
probe "whose: names of entries whose size > 1000" 20 -e "$(tell_app 'get name of (entries of document 1 whose size > 1000)')"
probe "whose with two tests" 20 -e "$(tell_app 'get name of (entries of document 1 whose name ends with ".raw" and size < 1000)')"
probe "entries as objects (objectSpecifier)" 20 -e "$(tell_app 'get entries 1 thru 2 of document 1')"
probe "entry by name" 20 -e "$(tell_app 'get size of entry "b.raw" of document 1')"
probe "entry by id" 20 -e "$(tell_app 'get name of entry id "e-3" of document 1')"
probe "entry by index, last" 20 -e "$(tell_app 'get name of last entry of document 1')"
probe "exists, true" 20 -e "$(tell_app 'exists entry "a.raw" of document 1')"
probe "exists, false" 20 -e "$(tell_app 'exists entry "nope" of document 1')"
probe "error: index out of range" 20 -e "$(tell_app 'get name of document 7')"
probe "error: read-only property" 20 -e "$(tell_app 'set name of document 1 to "x"')"
probe "verb: test archive (suspends, a job ends, resumes)" 20 -e "$(tell_app 'test archive document 1')"
probe "verb: test archive, in a tell block" 20 -e "tell application id \"$BUNDLE_ID\"" -e "tell document 2 to test archive" -e "end tell"
probe "verb: count matching, named parameter" 20 -e "$(tell_app 'count matching document 1 suffix ".raw"')"
probe "verb: count matching, wrong parameter type" 20 -e "$(tell_app 'count matching document 1 suffix 5')"
probe "verb: count matching, not a document" 20 -e "$(tell_app 'count matching "text" suffix ".raw"')"
probe "verb: fail deliberately" 20 -e "$(tell_app 'fail deliberately')"
probe "route: direct parameter is a specifier" 20 -e "$(tell_app 'probe specifier document 1')"
probe "route: direct parameter is any" 20 -e "$(tell_app 'probe any document 1')"
probe "route: responds-to with an empty method" 20 -e "$(tell_app 'probe empty method document 1')"
probe "route: document as a named parameter" 20 -e "$(tell_app 'probe named parameter in document 1')"
probe "JavaScript for Automation: whose" 20 -l JavaScript -e "Application('$BUNDLE_ID').documents[0].entries.whose({name: {_endsWith: '.raw'}}).length"
probe "JavaScript for Automation: verb" 20 -l JavaScript -e "var app = Application('$BUNDLE_ID'); app.testArchive(app.documents[0])"

# ---------------------------------------------------------------------------
# The same questions asked from inside the app's own process (no consent
# needed).
# ---------------------------------------------------------------------------

step in-process-scripts
cat > "$DIOGENES_SPIKE_DIR/in-process-1.applescript" <<APPLESCRIPT
tell application id "$BUNDLE_ID"
	set a to name of front document
	set b to count (entries of document 1 whose name ends with ".raw")
	set c to count matching document 1 suffix ".raw"
	return a & " | whose-count " & b & " | verb-count " & c
end tell
APPLESCRIPT
app_command "run-script $DIOGENES_SPIKE_DIR/in-process-1.applescript"
# A suspended command cannot finish while the script that sent it is blocking
# the same main thread; give it a short timeout to show what happens.
cat > "$DIOGENES_SPIKE_DIR/in-process-2.applescript" <<APPLESCRIPT
with timeout of 5 seconds
	tell application id "$BUNDLE_ID" to test archive document 1
end timeout
APPLESCRIPT
app_command "run-script $DIOGENES_SPIKE_DIR/in-process-2.applescript"
sleep 1
for result in "$DIOGENES_SPIKE_DIR"/in-process-*.result; do
	echo "$(basename "$result"): $(cat "$result")"
done | tee "$SPIKE_OUT/in-process-results.txt"

# Quick ones first; the app is restarted after, in case a slow one leaves its
# main thread busy for good.
probes_on_100k() {
	probe "100k, $1: entry count" 30 -e "$(tell_app 'get entry count of document "big.zip"')"
	probe "100k, $1: the filter through the custom verb" 30 -e "$(tell_app 'count matching document "big.zip" suffix ".raw"')"
	probe "100k, $1: count entries" 30 -e "$(tell_app 'count entries of document "big.zip"')"
	probe "100k, $1: one entry by index" 30 -e "$(tell_app 'get name of entry 99999 of document "big.zip"')"
	probe "100k, $1: one entry by id" 30 -e "$(tell_app 'get name of entry id "e-99998" of document "big.zip"')"
	probe "100k, $1: one entry by name" 45 -e "$(tell_app 'get size of entry "dir499/file099999.txt" of document "big.zip"')"
	probe "100k, $1: whose name ends with .raw" 60 -e "$(tell_app 'count (entries of document "big.zip" whose name ends with ".raw")')"
}

step probes-on-100k-entries
restart_app S2_ENTRIES=per-call
probes_on_100k "wrappers made per call"

step probes-on-100k-entries-cached
restart_app S2_ENTRIES=cached
probes_on_100k "wrappers cached"
restart_app S2_ENTRIES=per-call

step quit
shot
probe "quit through the Standard Suite" 20 -e "$(tell_app 'quit')"
if ! wait_for_exit s2-scripting 8; then
	echo "(the app did not quit through AppleScript)"
fi

step collect
cp "$DIOGENES_SPIKE_DIR/app.log" "$SPIKE_OUT/app.log"
collect_os_log s2-scripting oslog.txt
ls "$HOME/Library/Logs/DiagnosticReports/" 2>/dev/null | grep -i s2-scripting && cp "$HOME/Library/Logs/DiagnosticReports/"s2-scripting* "$SPIKE_OUT/" 2>/dev/null
echo "--- overrides that ran off the main thread:"
grep "OFF-MAIN" "$SPIKE_OUT/app.log" | sed 's/^[0-9.]* //' | sort | uniq -c | head -n 20
[ -n "$(grep -c "OFF-MAIN" "$SPIKE_OUT/app.log" | grep -v '^0$')" ] || echo "(none)"
echo "--- the override table:"
awk '/override-table begin/ { table = "" } /override-table/ { table = table $0 "\n" } END { printf "%s", table }' "$SPIKE_OUT/app.log"
echo "--- probes that did not exit 0:"
awk '/^### / { name = $0 } /^exit [^0]/ { print name " :: " $0 }' "$RESULTS"
rm -rf "$DIOGENES_SPIKE_DIR"
echo "S2 evidence is in $SPIKE_OUT"
