#!/bin/bash
# Builds the spike executables and assembles one minimal .app bundle each.
#
# usage: scripts/build.sh [s1] [s2] [s3]      (default: all three)
#
# Runs on macOS with Xcode. A bundle here is a directory tree written by
# hand: executable, Info.plist, resources, and an ad-hoc signature.

set -e
. "$(dirname "$0")/lib.sh"

SPIKES="${*:-s1 s2 s3}"
cd "$SPIKE_ROOT"

# assemble <bundle name> <executable> <Info.plist> [resource...]
assemble() {
	local app="$SPIKE_BUILD/$1.app"
	local executable="$2"
	local plist="$3"
	shift 3
	rm -rf "$app"
	mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
	cp "$SPIKE_ROOT/target/debug/$executable" "$app/Contents/MacOS/$executable"
	cp "$plist" "$app/Contents/Info.plist"
	printf 'APPL????' > "$app/Contents/PkgInfo"
	for resource in "$@"; do
		cp -R "$resource" "$app/Contents/Resources/"
	done
	echo "assembled $app"
}

# sign <bundle name>: ad-hoc. Enough to run locally; nothing here is distributed.
sign() {
	codesign --force --sign - "$SPIKE_BUILD/$1.app"
	codesign --verify --strict --verbose=2 "$SPIKE_BUILD/$1.app"
}

# Debug builds on purpose: objc2 then checks every define_class! method
# signature against the superclass when the class is registered, and panics
# on a mismatch instead of corrupting the stack later.
for spike in $SPIKES; do
	case "$spike" in
	s1)
		cargo build -p s1-document
		assemble S1Document s1-document bundle/s1-Info.plist
		sign S1Document
		;;
	s2)
		cargo build -p s2-scripting
		assemble S2Scripting s2-scripting bundle/s2-Info.plist bundle/s2.sdef
		sign S2Scripting
		;;
	s3)
		"$SPIKE_ROOT/scripts/build-s3.sh"
		;;
	*)
		echo "unknown spike '$spike' (expected s1, s2 or s3)" >&2
		exit 2
		;;
	esac
done
