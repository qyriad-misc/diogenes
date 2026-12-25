# Shared by the spike scripts. Source it; do not run it.
#
# Written for the bash 3.2 that macOS ships, so no associative arrays, no
# mapfile, no ${var,,}.
#
# Expects:
#   SPIKE_OUT   directory that receives evidence (screenshots, dumps, logs)
#   SPIKE_BUILD directory that holds the assembled .app bundles
# and, set by each spike script:
#   DIOGENES_SPIKE_DIR  the directory the app logs to and reads commands from
#   SPIKE_PROCESS       the app's process name, so that a command is not left
#                       waiting for an app that has died

set -u

SPIKE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
: "${SPIKE_OUT:=$SPIKE_ROOT/out}"
: "${SPIKE_BUILD:=$SPIKE_ROOT/build}"
mkdir -p "$SPIKE_OUT" "$SPIKE_BUILD"

LSREGISTER=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister

STEP_NUMBER=0
STEP="00-start"

# step <slug>: names what follows, in the console, in file names, and in the
# app's own log so that its lines can be attributed to a step.
step() {
	STEP_NUMBER=$((STEP_NUMBER + 1))
	STEP="$(printf '%02d' "$STEP_NUMBER")-$1"
	echo
	echo "=== step $STEP ==="
	if [ -n "${DIOGENES_SPIKE_DIR:-}" ]; then
		echo "=== step $STEP ===" >> "$DIOGENES_SPIKE_DIR/app.log"
	fi
}

# shot [suffix]: a screenshot of the whole screen, named after the step.
shot() {
	screencapture -x "$SPIKE_OUT/$STEP${1:+-$1}.png" || echo "screencapture failed"
}

# with_timeout <seconds> <command...>: macOS has no timeout(1). Exit status
# 142 means the command was killed by the alarm.
with_timeout() {
	local seconds="$1"
	shift
	perl -e 'alarm shift; exec @ARGV or die "exec: $!"' "$seconds" "$@"
}

# app_command <text>: hand one command to the running spike app through its
# command file, and wait until the app has taken it.
app_command() {
	if [ -n "${SPIKE_PROCESS:-}" ] && ! pgrep -x "$SPIKE_PROCESS" > /dev/null; then
		echo "WARNING: $SPIKE_PROCESS is not running; the command '$*' was not sent"
		return 1
	fi
	printf '%s\n' "$*" > "$DIOGENES_SPIKE_DIR/command.tmp"
	mv "$DIOGENES_SPIKE_DIR/command.tmp" "$DIOGENES_SPIKE_DIR/command"
	local waited=0
	while [ -e "$DIOGENES_SPIKE_DIR/command" ] && [ "$waited" -lt 80 ]; do
		sleep 0.1
		waited=$((waited + 1))
	done
	if [ -e "$DIOGENES_SPIKE_DIR/command" ]; then
		echo "WARNING: the app did not take the command '$*' within 8 s (is it running? is its main thread blocked?)"
		rm -f "$DIOGENES_SPIKE_DIR/command"
		return 1
	fi
	sleep 0.4
}

# wait_for_log <text> <seconds>: until the app's log contains the text.
wait_for_log() {
	local waited=0
	while ! grep -q -- "$1" "$DIOGENES_SPIKE_DIR/app.log" 2>/dev/null; do
		sleep 0.25
		waited=$((waited + 1))
		if [ "$waited" -ge $(( $2 * 4 )) ]; then
			echo "WARNING: '$1' did not appear in the app log within $2 s"
			return 1
		fi
	done
}

# wait_for_exit <process name> <seconds>
wait_for_exit() {
	local waited=0
	while pgrep -x "$1" > /dev/null; do
		sleep 0.25
		waited=$((waited + 1))
		if [ "$waited" -ge $(( $2 * 4 )) ]; then
			echo "WARNING: $1 is still running after $2 s; killing it"
			pkill -x "$1"
			return 1
		fi
	done
}

# ax_dump <bundle id> [suffix]: the accessibility tree of the app's windows
# and menus, read through System Events.
ax_dump() {
	with_timeout 45 osascript "$SPIKE_ROOT/scripts/axdump.applescript" "$1" \
		> "$SPIKE_OUT/$STEP${2:+-$2}.ax.txt" 2>&1 \
		|| echo "(accessibility dump failed or timed out; see $STEP${2:+-$2}.ax.txt)"
}

# system_events <applescript line...>: one statement told to System Events.
system_events() {
	with_timeout 20 osascript -e "tell application \"System Events\" to $*" 2>&1 || echo "(System Events call failed or timed out: $*)"
}

# app_log_since_step: the part of the app log written during the current step.
app_log_since_step() {
	awk -v marker="=== step $STEP ===" 'found { print } $0 == marker { found = 1 }' "$DIOGENES_SPIKE_DIR/app.log"
}

# collect_os_log <process name> <file>: what the unified log has for a process.
collect_os_log() {
	log show --last 20m --style compact --info --predicate "process == \"$1\"" 2>/dev/null | tail -n 3000 > "$SPIKE_OUT/$2" || true
}

# dismiss_alerts <process name>: presses OK on any alert that process shows,
# so that one refused step does not cover the windows of the next.
dismiss_alerts() {
	with_timeout 15 osascript - "$1" <<'APPLESCRIPT' 2>&1
on run argv
	set pressed to ""
	tell application "System Events" to tell process (item 1 of argv)
		repeat with w in (get windows)
			try
				set alertText to value of every static text of w
				click button "OK" of w
				set pressed to pressed & "dismissed an alert of " & (item 1 of argv) & ": " & (alertText as text) & linefeed
			end try
		end repeat
	end tell
	return pressed
end run
APPLESCRIPT
}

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


# finder_open <path>: selects the file in a Finder window and presses Command-O,
# as a person would. Telling Finder to open it does not do: macOS 26 answers
# that with "The application osascript does not have permission to open ...".
finder_open() {
	with_timeout 30 osascript - "$1" <<'APPLESCRIPT' 2>&1 || echo "(Finder open failed or timed out)"
on run argv
	tell application "Finder"
		activate
		reveal (POSIX file (item 1 of argv) as alias)
	end tell
	delay 1.5
	tell application "System Events" to keystroke "o" using command down
	return "pressed Command-O in Finder on " & (item 1 of argv)
end run
APPLESCRIPT
}
