# callPackage-style: `pkgs.callPackage ./nix/devshell.nix { }`.
#
# The Linux development environment for both Linux frontends (GNOME and KDE
# Plasma are separate platforms; see VISION.md), plus everything needed to run
# and inspect them without a display: session bus, AT-SPI, headless
# compositors, screenshot tools. `tools/headless-run` is the consumer of the
# `DIOGENES_*` variables exported at the bottom.
#
# There is no `package.nix` yet. When there is, this function becomes its
# `passthru.mkDevShell` (with `inputsFrom = [ self ]`), per the usual
# default.nix / shell.nix / flake.nix trio.
{
	lib,
	mkShell,
	stdenv,
	buildEnv,
	fontconfig,
	glibc,
	runCommand,
	writeText,

	# Build tools.
	pkg-config,
	cmake,
	ninja,
	gettext,
	gdb,
	rustup,

	# GNOME platform.
	glib,
	gtk4,
	libadwaita,
	gnome-autoar,
	libarchive,
	gsettings-desktop-schemas,
	adwaita-icon-theme,
	hicolor-icon-theme,
	adwaita-fonts,
	cantarell-fonts,
	librsvg,
	gobject-introspection,
	xdg-desktop-portal,
	xdg-desktop-portal-gtk,
	shared-mime-info,

	# KDE platform.
	qt6,
	kdePackages,
	noto-fonts,
	noto-fonts-color-emoji,
	hack-font,

	# Session plumbing and inspection.
	dbus,
	at-spi2-core,
	python3,
	systemdMinimal,

	# Headless display and capture.
	sway,
	grim,
	xorg-server,
	xwd,
	xprop,
	imagemagick,

	/** The result of `./kwin-nested.nix`, built from an older Nixpkgs; or
	null, in which case tools/headless-run shows KDE windows without window
	decorations.
	*/
	kwinNestedPrefix ? null,
}: let

	inherit (qt6)
		qtbase
		qtsvg
		qtwayland
		qttools
	;

	inherit (kdePackages)
		extra-cmake-modules
		karchive
		kcolorscheme
		kcompletion
		kconfig
		kconfigwidgets
		kcoreaddons
		kcrash
		kdbusaddons
		kguiaddons
		ki18n
		kiconthemes
		kio
		kitemviews
		kjobwidgets
		knotifications
		kservice
		kwidgetsaddons
		kwindowsystem
		kxmlgui
		solid

		breeze
		breeze-icons
		frameworkintegration
		kimageformats
		plasma-integration
	;

	/** A locale of a real place. Qt's "C" writes a date "25 12 2026", as no one does,
	and Nixpkgs' whole archive of locales is 220 MB. */
	enUsLocale = runCommand "diogenes-locale-en-us" { } ''
		mkdir -p "$out"
		${lib.getBin glibc}/bin/localedef --no-archive --prefix=/ -i en_US -f UTF-8 "$out/en_US.UTF-8"
	'';

	/** Libraries the two Linux frontends compile and link against. */
	gnomeLibs = [
		glib
		gtk4
		libadwaita
		gnome-autoar
		libarchive
		gsettings-desktop-schemas
	];

	kdeLibs = [
		qtbase
		qtsvg
		qtwayland
		karchive
		kcolorscheme
		kcompletion
		kconfig
		kconfigwidgets
		kcoreaddons
		kcrash
		kdbusaddons
		kguiaddons
		ki18n
		kiconthemes
		kio
		kitemviews
		kjobwidgets
		knotifications
		kservice
		kwidgetsaddons
		kwindowsystem
		kxmlgui
		solid
	];

	/** Things that are never linked but that a real session has installed:
	themes, icons, platform plugins, the compositor. Without these the
	toolkits fall back to unstyled defaults, which defeats the purpose of
	looking at a screenshot.
	*/
	gnomeRuntime = [
		adwaita-icon-theme
		hicolor-icon-theme
		librsvg
		at-spi2-core
		gobject-introspection
		# GTK on Wayland takes its desktop settings (titlebar button layout,
		# fonts, colour scheme) from the Settings portal and from nowhere
		# else, so a GNOME-looking window needs a portal in the session.
		# GNOME proper uses xdg-desktop-portal-gnome, which needs a running
		# gnome-shell; the GTK backend serves the same GSettings keys.
		xdg-desktop-portal
		xdg-desktop-portal-gtk
	];

	/** What a session of either desktop has installed.

	Without a database of content types GIO knows none, and every file has
	the icon of any file. It used to be found at the end of XDG_DATA_DIRS, in
	the host's /usr/share, or not at all: a screenshot depended on the
	machine.
	*/
	sharedRuntime = [
		shared-mime-info
	];

	kdeRuntime = [
		breeze
		breeze-icons
		frameworkintegration
		kimageformats
		plasma-integration
	];

	/** One merged prefix, the way a NixOS system profile merges
	`/run/current-system/sw`. Every KF6 module lives in its own store path;
	Qt finds plugins, KDE finds `ui_standards.rc` and colour schemes, GTK
	finds icon themes, and D-Bus finds service files by searching a small
	number of prefixes, so they need one.
	*/
	runtimePrefix = buildEnv {
		name = "diogenes-linux-runtime-prefix";
		paths = map lib.getLib (gnomeLibs ++ kdeLibs)
			++ map (pkg: pkg.out) (gnomeLibs ++ kdeLibs ++ gnomeRuntime ++ kdeRuntime ++ sharedRuntime)
			++ [ dbus.out ];
		pathsToLink = [
			"/share"
			"/etc/xdg"
			"/lib/girepository-1.0"
			"/${qtbase.qtPluginPrefix}"
			"/${qtbase.qtQmlPrefix}"
		];
		ignoreCollisions = true;
		# buildEnv leaves every package's compiled database of content types
		# out, because only one made from all of share/mime/packages is right.
		nativeBuildInputs = [ shared-mime-info ];
		postBuild = ''
			update-mime-database "$out/share/mime"
		'';
	};

	/** A fontconfig configuration that knows exactly the given fonts.

	Not `makeFontsConf`: outside NixOS that also searches /usr/share/fonts,
	the Nix profiles and the host's /etc/fonts/conf.d, so that what
	"sans-serif" or "monospace" resolves to, and with it every screenshot,
	depends on the machine. Here the only inputs are fontconfig's own
	default rules and the fonts named.
	*/
	fontsConfFor = {
		desktop,
		fonts,
		sansSerif,
		serif,
		monospace,
	}: let
		prefer = generic: family: ''
			<alias binding="same">
				<family>${generic}</family>
				<prefer><family>${family}</family></prefer>
			</alias>
		'';
	# No `<?xml ...?>` line: it would have to be the very first bytes of the
	# file, and Nix strips spaces, not tabs, from an indented string.
	in writeText "diogenes-${desktop}-fonts.conf" ''
		<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
		<fontconfig>
			<description>Pinned fonts for a headless ${desktop} session</description>
			${lib.concatMapStrings (font: "<dir>${font}</dir>\n") fonts}
			<cachedir prefix="xdg">fontconfig</cachedir>
			<!-- Before the include: each rule inserts its family in front of
			     the generic name, so the first rule to run ends up first. -->
			${prefer "sans-serif" sansSerif}
			${prefer "sans" sansSerif}
			${prefer "system-ui" sansSerif}
			${prefer "serif" serif}
			${prefer "monospace" monospace}
			<include ignore_missing="yes">${fontconfig.out}/etc/fonts/conf.d</include>
		</fontconfig>
	'';

	# GNOME's interface, document and monospace fonts since GNOME 48
	# (Cantarell before that; kept for applications that still name it).
	gnomeFontsConf = fontsConfFor {
		desktop = "gnome";
		fonts = [ adwaita-fonts cantarell-fonts noto-fonts noto-fonts-color-emoji ];
		sansSerif = "Adwaita Sans";
		serif = "Noto Serif";
		monospace = "Adwaita Mono";
	};

	# Plasma's defaults: Noto Sans for everything, Hack for fixed width.
	kdeFontsConf = fontsConfFor {
		desktop = "kde";
		fonts = [ noto-fonts hack-font noto-fonts-color-emoji ];
		sansSerif = "Noto Sans";
		serif = "Noto Serif";
		monospace = "Hack";
	};

	pythonForInspection = python3.withPackages (pyPkgs: [
		pyPkgs.pygobject3
		pyPkgs.pyatspi
	]);

	/** Only `busctl`: putting all of systemd on PATH would shadow the host's
	`systemctl` and friends for no benefit.
	*/
	busctlOnly = runCommand "busctl-only" { } ''
		mkdir -p "$out/bin"
		ln -s ${lib.getExe' systemdMinimal "busctl"} "$out/bin/busctl"
	'';

in (mkShell.override { inherit stdenv; }) {
	name = "diogenes-linux-devshell";

	nativeBuildInputs = [
		pkg-config
		cmake
		ninja
		gettext
		gdb
		rustup
		extra-cmake-modules
		qttools

		dbus
		at-spi2-core
		pythonForInspection
		busctlOnly

		# The headless session is sway + grim. Xvfb and friends are here
		# for comparing against X11, which tools/headless-run does not use.
		sway
		grim
		xorg-server
		xwd
		xprop
		imagemagick
	];

	buildInputs = gnomeLibs ++ kdeLibs;

	# This is a shell, not a package: nothing gets wrapped. Applications run
	# from here find their plugins and data through the environment below.
	dontWrapQtApps = true;

	env = lib.optionalAttrs stdenv.hostPlatform.isx86_64 {
		# rustup's rustc links with its bundled rust-lld by default on
		# x86_64 Linux. That bypasses the Nixpkgs linker wrapper, which is the
		# thing that records the store paths of GTK, Qt and friends as
		# RUNPATH; the result links fine and then fails to start with
		# "libadwaita-1.so.0: cannot open shared object file". Hand linking
		# back to the wrapped `cc`.
		#
		# Scoped to the host triple so that cross targets are unaffected.
		# Cargo ignores this if RUSTFLAGS is set; then pass the flag there.
		"CARGO_TARGET_${stdenv.hostPlatform.rust.cargoEnvVarTarget}_RUSTFLAGS" = "-Clinker-features=-lld";
	} // {
		DIOGENES_DEVSHELL = "1";
		# In a build of a package, its own lib/ belongs on the RUNPATH of what is
		# linked. In a shell `$out` is `outputs/out` under wherever the shell was
		# entered, so every binary looked there for GTK and Qt first: in the checkout.
		NIX_NO_SELF_RPATH = "1";
		DIOGENES_RUNTIME_PREFIX = runtimePrefix;
		DIOGENES_GNOME_FONTS_CONF = gnomeFontsConf;
		DIOGENES_KDE_FONTS_CONF = kdeFontsConf;
		# librsvg's loader cache lists the stock loaders plus SVG, which is
		# what icon themes need.
		DIOGENES_GDK_PIXBUF_MODULE_FILE = "${librsvg}/lib/gdk-pixbuf-2.0/2.10.0/loaders.cache";
		# Nixpkgs' dbus-daemon looks for /etc/dbus-1/session.conf, which only
		# NixOS generates. The stock one searches XDG_DATA_DIRS for services.
		DIOGENES_DBUS_SESSION_CONF = "${dbus}/share/dbus-1/session.conf";
		DIOGENES_LOCPATH = "${enUsLocale}";
		DIOGENES_AT_SPI_BUS_LAUNCHER = "${at-spi2-core}/libexec/at-spi-bus-launcher";
		# Qt's own tools (moc, rcc, uic) live in libexec, not bin. CMake finds
		# them through Qt6CoreTools; this is for humans and for scripts.
		DIOGENES_QT_LIBEXEC = "${qtbase}/libexec";
	} // lib.optionalAttrs (kwinNestedPrefix != null) {
		DIOGENES_KWIN_NESTED_PREFIX = kwinNestedPrefix;
	};

	shellHook = ''
		# GSETTINGS_SCHEMAS_PATH is filled in by glib's setup hook with the
		# per-package schema directories that Nixpkgs moves out of share/.
		export XDG_DATA_DIRS="$DIOGENES_RUNTIME_PREFIX/share''${GSETTINGS_SCHEMAS_PATH:+:$GSETTINGS_SCHEMAS_PATH}''${XDG_DATA_DIRS:+:$XDG_DATA_DIRS}"
		export XDG_CONFIG_DIRS="$DIOGENES_RUNTIME_PREFIX/etc/xdg''${XDG_CONFIG_DIRS:+:$XDG_CONFIG_DIRS}"
		export QT_PLUGIN_PATH="$DIOGENES_RUNTIME_PREFIX/${qtbase.qtPluginPrefix}''${QT_PLUGIN_PATH:+:$QT_PLUGIN_PATH}"
		export QML2_IMPORT_PATH="$DIOGENES_RUNTIME_PREFIX/${qtbase.qtQmlPrefix}''${QML2_IMPORT_PATH:+:$QML2_IMPORT_PATH}"
		export GI_TYPELIB_PATH="$DIOGENES_RUNTIME_PREFIX/lib/girepository-1.0''${GI_TYPELIB_PATH:+:$GI_TYPELIB_PATH}"
	'';
}
