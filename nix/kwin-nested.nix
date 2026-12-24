# callPackage-style, but from an *older* Nixpkgs than the dev shell's:
# `pkgsWithQPainterKWin.callPackage ./nix/kwin-nested.nix { }`.
#
# A KWin that can composite without a GPU, for tools/headless-run to put KDE
# windows in so that they get real KWin decorations.
#
# KWin 6.8.0 removed its QPainter (software, wl_shm) backends. From then on
# KWin needs an OpenGL render device: a DRM render node, or llvmpipe through
# /dev/udmabuf. The cloud sandbox kernel has neither, so KWin 6.8 starts,
# reports "Compositing is not active", shows nothing and crashes when asked
# for a screenshot. KWin up to 6.7 still composites with KWIN_COMPOSE=Q.
#
# The compositor is a separate process that talks Wayland to the application,
# so it does not have to match the Qt and KF6 the application is built
# against; it brings its own closure and must be run with its own plugin and
# data paths (see tools/headless-run).
{
	lib,
	buildEnv,
	kdePackages,
}: let

	inherit (kdePackages)
		kwin
		breeze
		breeze-icons
		frameworkintegration
		kconfig
		kcoreaddons
		kdecoration
		plasma-integration
		qtsvg
		qtwayland
	;

in assert lib.assertMsg (lib.versionOlder kwin.version "6.8") ''
	nix/kwin-nested.nix needs a KWin older than 6.8 (this one is ${kwin.version}):
	6.8.0 removed the QPainter backends, and without them KWin cannot
	composite on a machine that has no DRM render node and no /dev/udmabuf.
''; buildEnv {
	name = "kwin-nested-prefix-${kwin.version}";

	paths = [
		kwin
		# The decoration plugin and the colour schemes it paints with.
		breeze
		breeze-icons
		kdecoration
		# KWin's own Qt needs its own platform and image plugins.
		qtsvg
		qtwayland
		# KWin is itself a KDE application and loads the Plasma platform
		# theme. This exact set is what was tested; with only the entries
		# above, KWin 6.6.6 segfaults during startup. Which of the four it
		# cannot do without was not narrowed down.
		frameworkintegration
		plasma-integration
		kconfig
		kcoreaddons
	];

	pathsToLink = [
		"/bin"
		"/share"
		"/etc/xdg"
		"/${kdePackages.qtbase.qtPluginPrefix}"
		"/${kdePackages.qtbase.qtQmlPrefix}"
	];
	ignoreCollisions = true;

	passthru = {
		kwinVersion = kwin.version;
	};
}
