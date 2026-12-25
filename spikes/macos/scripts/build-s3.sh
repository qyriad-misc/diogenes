#!/bin/bash
# Builds spike S3 without Xcode's build system: swiftc, cargo, and Apple's
# metadata processor run by hand.
#
# usage: scripts/build-s3.sh        (or: scripts/build.sh s3)
#
# The order is the experiment:
#   1. swiftc compiles the Swift into ONE static library, recording the
#      constant values of every type that conforms to an App Intents protocol;
#   2. appintentsmetadataprocessor is run once BEFORE the Rust executable
#      exists, against a path that does not exist ("early" metadata);
#   3. cargo links the static library into the Rust executable;
#   4. the bundle is assembled, and the processor is run again the way Xcode
#      runs it, against the real executable and the linker's dependency info
#      ("late" metadata, which is what goes into the bundle);
#   5. early and late are compared. If they are the same, the metadata does
#      not depend on the final link, and decision 0006 Deferred 4's cache
#      (build the Swift artefacts once on a Mac, reuse them elsewhere) is
#      sound as far as the metadata goes.
#
# S3_SIGN_IDENTITY names the signing identity (default "-", ad hoc). With an
# Apple Development certificate in the keychain:
#   S3_SIGN_IDENTITY="Apple Development" scripts/build.sh s3
#
# Needs full Xcode (not only the Command Line Tools) for the processor.

set -e
. "$(dirname "$0")/lib.sh"

S3_BUILD="$SPIKE_BUILD/s3"
rm -rf "$S3_BUILD"
mkdir -p "$S3_BUILD"

: "${S3_SIGN_IDENTITY:=-}"
: "${S3_METADATA:=late}"
MODULE=DiogenesSpikeIntents
BUNDLE_ID=org.diogenes.spike.s3
DEPLOYMENT_TARGET=14.0
ARCH="$(uname -m)"
TRIPLE="$ARCH-apple-macosx$DEPLOYMENT_TARGET"
SWIFT_SOURCES="$SPIKE_ROOT/s3-intents/swift"
APP="$SPIKE_BUILD/DiogenesSpikeS3.app"

SDK="$(xcrun --sdk macosx --show-sdk-path)"
SWIFTC="$(xcrun --find swiftc)"
TOOLCHAIN_DIR="${SWIFTC%/usr/bin/swiftc}"
XCODE_BUILD="$(xcodebuild -version | awk '/Build version/ { print $3 }')"
PROCESSOR="$(xcrun --find appintentsmetadataprocessor 2>/dev/null || true)"

{
	echo "sdk:        $SDK ($(xcrun --sdk macosx --show-sdk-version))"
	echo "swiftc:     $SWIFTC"
	echo "toolchain:  $TOOLCHAIN_DIR"
	echo "xcode:      $(xcodebuild -version | tr '\n' ' ')"
	echo "triple:     $TRIPLE"
	echo "processor:  ${PROCESSOR:-NOT FOUND (full Xcode is needed; the Command Line Tools do not have it)}"
} | tee "$S3_BUILD/toolchain.txt"

echo
echo "--- 1. swiftc: one static library, with constant values extracted"
# The protocols whose conforming types the compiler should describe. Xcode
# passes a list like this from its own build settings; a name that matches
# nothing costs nothing.
cat > "$S3_BUILD/const_extract_protocols.json" <<'JSON'
["AppIntent", "EntityQuery", "AppEntity", "TransientEntity", "AppEnum", "AppShortcutProviding", "AppShortcutsProvider", "AnyResolverProviding", "AppIntentsPackage", "DynamicOptionsProvider", "_IntentValueRepresentable", "_AssistantIntentsProvider", "_GenerativeFunctionExtractable", "IntentValueQuery", "Resolver", "AppExtension", "ExtensionPointDefining"]
JSON
set -x
"$SWIFTC" \
	-parse-as-library -wmo -O -swift-version 5 \
	-module-name "$MODULE" \
	-target "$TRIPLE" -sdk "$SDK" \
	-import-objc-header "$SWIFT_SOURCES/include/diogenes_spike_intents.h" \
	-emit-object -o "$S3_BUILD/$MODULE.o" \
	-emit-module -emit-module-path "$S3_BUILD/$MODULE.swiftmodule" \
	-emit-const-values-path "$S3_BUILD/$MODULE.swiftconstvalues" \
	-Xfrontend -const-gather-protocols-file -Xfrontend "$S3_BUILD/const_extract_protocols.json" \
	"$SWIFT_SOURCES/DiogenesIntentsRuntime.swift" "$SWIFT_SOURCES/SpikeIntents.swift"
xcrun libtool -static -o "$S3_BUILD/lib$MODULE.a" "$S3_BUILD/$MODULE.o"
{ set +x; } 2>/dev/null
ls -la "$S3_BUILD"
echo "const values: $(wc -c < "$S3_BUILD/$MODULE.swiftconstvalues") bytes"

printf '%s\n' "$SWIFT_SOURCES/DiogenesIntentsRuntime.swift" "$SWIFT_SOURCES/SpikeIntents.swift" > "$S3_BUILD/$MODULE.SwiftFileList"
printf '%s\n' "$S3_BUILD/$MODULE.swiftconstvalues" > "$S3_BUILD/$MODULE.SwiftConstValuesFileList"
: > "$S3_BUILD/$MODULE.DependencyMetadataFileList"
: > "$S3_BUILD/$MODULE.DependencyStaticMetadataFileList"

# run_processor <output directory> <binary file> <dependency file or empty>
# Tries the invocation Xcode itself uses; if the processor rejects it, falls
# back to the shorter one Bazel's rules_apple uses. Both are logged.
run_processor() {
	local output="$1" binary="$2" dependency_file="$3"
	mkdir -p "$output"
	local common=(
		--toolchain-dir "$TOOLCHAIN_DIR"
		--module-name "$MODULE"
		--sdk-root "$SDK"
		--xcode-version "$XCODE_BUILD"
		--platform-family macOS
		--deployment-target "$DEPLOYMENT_TARGET"
		--bundle-identifier "$BUNDLE_ID"
		--output "$output"
		--target-triple "$TRIPLE"
		--binary-file "$binary"
		--source-file-list "$S3_BUILD/$MODULE.SwiftFileList"
		--swift-const-vals-list "$S3_BUILD/$MODULE.SwiftConstValuesFileList"
		--compile-time-extraction
	)
	local xcode_like=("${common[@]}"
		--stringsdata-file "$output/ExtractedAppShortcutsMetadata.stringsdata"
		--metadata-file-list "$S3_BUILD/$MODULE.DependencyMetadataFileList"
		--static-metadata-file-list "$S3_BUILD/$MODULE.DependencyStaticMetadataFileList"
		--deployment-aware-processing
		--validate-assistant-intents
		--no-app-shortcuts-localization
	)
	if [ -n "$dependency_file" ]; then
		xcode_like+=(--dependency-file "$dependency_file")
	fi
	echo "+ appintentsmetadataprocessor ${xcode_like[*]}"
	if "$PROCESSOR" "${xcode_like[@]}"; then
		echo "(the Xcode-style invocation was accepted)"
	else
		echo "(the Xcode-style invocation failed with status $?; trying the short one)"
		echo "+ appintentsmetadataprocessor ${common[*]}"
		"$PROCESSOR" "${common[@]}" || echo "(the short invocation failed too, status $?)"
	fi
	find "$output" -type f | sort
}

if [ -n "$PROCESSOR" ]; then
	"$PROCESSOR" --help > "$S3_BUILD/processor-help.txt" 2>&1 || true
	echo
	echo "--- 2. metadata, early: before the Rust executable exists"
	run_processor "$S3_BUILD/metadata-early" "$S3_BUILD/there-is-no-binary-yet" "" 2>&1 | tee "$S3_BUILD/processor-early.log"
fi

echo
echo "--- 3. cargo: link the Swift static library into the Rust executable"
cd "$SPIKE_ROOT"
MACOSX_DEPLOYMENT_TARGET="$DEPLOYMENT_TARGET" \
S3_SWIFT_LIB_DIR="$S3_BUILD" \
S3_SWIFT_SEARCH_PATHS="$SDK/usr/lib/swift:$TOOLCHAIN_DIR/usr/lib/swift/macosx" \
S3_LINK_DEPENDENCY_INFO="$S3_BUILD/s3-intents_dependency_info.dat" \
	cargo build -p s3-intents

echo
echo "--- 4. bundle, and metadata the way Xcode produces it"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$SPIKE_ROOT/target/debug/s3-intents" "$APP/Contents/MacOS/s3-intents"
cp "$SPIKE_ROOT/bundle/s3-Info.plist" "$APP/Contents/Info.plist"
printf 'APPL????' > "$APP/Contents/PkgInfo"
if [ -n "$PROCESSOR" ]; then
	run_processor "$S3_BUILD/metadata-late" "$APP/Contents/MacOS/s3-intents" "$S3_BUILD/s3-intents_dependency_info.dat" 2>&1 | tee "$S3_BUILD/processor-late.log"
	if [ "$S3_METADATA" = early ]; then
		# Deferred 4's second question: is metadata made before the link,
		# and merely copied in, as good to Shortcuts?
		echo "S3_METADATA=early: bundling the metadata made before the executable existed."
		cp -R "$S3_BUILD/metadata-early/Metadata.appintents" "$APP/Contents/Resources/"
	elif [ -d "$S3_BUILD/metadata-late/Metadata.appintents" ]; then
		cp -R "$S3_BUILD/metadata-late/Metadata.appintents" "$APP/Contents/Resources/"
	elif [ -d "$S3_BUILD/metadata-early/Metadata.appintents" ]; then
		echo "NOTE: only the early metadata exists; bundling that."
		cp -R "$S3_BUILD/metadata-early/Metadata.appintents" "$APP/Contents/Resources/"
	else
		echo "WARNING: no Metadata.appintents was produced. The app will run, and Shortcuts will list nothing for it."
	fi

	echo
	echo "--- 5. does the metadata depend on the final link?"
	if diff -r "$S3_BUILD/metadata-early/Metadata.appintents" "$S3_BUILD/metadata-late/Metadata.appintents" > "$S3_BUILD/metadata-early-vs-late.diff" 2>&1; then
		echo "early and late Metadata.appintents are IDENTICAL" | tee -a "$S3_BUILD/metadata-early-vs-late.diff"
	else
		echo "early and late Metadata.appintents DIFFER:"
		head -n 40 "$S3_BUILD/metadata-early-vs-late.diff"
	fi
else
	echo "WARNING: appintentsmetadataprocessor was not found. The app is built without Metadata.appintents, and Shortcuts will list nothing for it."
fi

codesign --force --sign "$S3_SIGN_IDENTITY" "$APP"
codesign --verify --strict --verbose=2 "$APP"
echo "assembled $APP"

echo
echo "--- 6. the control: an ordinary Swift app, built and signed by Xcode"
xcodebuild -project "$SPIKE_ROOT/s3-control/Control.xcodeproj" -target Control -configuration Debug \
	CODE_SIGN_IDENTITY="$S3_SIGN_IDENTITY" SYMROOT="$S3_BUILD/control" OBJROOT="$S3_BUILD/control-obj" \
	> "$S3_BUILD/control-build.log" 2>&1 || echo "WARNING: the control app did not build; see control-build.log"
tail -n 3 "$S3_BUILD/control-build.log"
if [ -d "$S3_BUILD/control/Debug/Control.app" ]; then
	rm -rf "$SPIKE_BUILD/DiogenesSpikeS3Control.app"
	cp -R "$S3_BUILD/control/Debug/Control.app" "$SPIKE_BUILD/DiogenesSpikeS3Control.app"
	codesign -dv --verbose=2 "$SPIKE_BUILD/DiogenesSpikeS3Control.app" 2>&1 | grep -E "Identifier|Signature|Authority"
	find "$SPIKE_BUILD/DiogenesSpikeS3Control.app" -type f
fi
