#!/bin/sh
# Run inside a shell that has Qt 6 and KConfig for the compiler (NIX_CFLAGS_COMPILE, or add -I and -L).
# $1: a checkout of libqt6c.
set -eu
lib="$1"; here="$(dirname "$0")"
qt="$(echo "$NIX_CFLAGS_COMPILE" | tr ' ' '\n' | grep 'qtbase-.*/include$' | head -1)"
kc="$(echo "$NIX_CFLAGS_COMPILE" | tr ' ' '\n' | grep 'kconfig-[0-9.]*-dev/include$' | head -1)"
g++ -std=c++20 -g -O0 -fPIC -fsanitize=address -fno-omit-frame-pointer \
    -I"$lib/src/extras-kconfig" -I"$lib/src" \
    -I"$qt" -I"$qt/QtCore" -I"$kc/KF6/KConfigCore" -I"$kc/KF6/KConfig" \
    "$here/repro.cpp" "$lib/src/extras-kconfig/libkcoreconfigskeleton.cpp" \
    -lKF6ConfigCore -lQt6Core -o "$here/repro"
