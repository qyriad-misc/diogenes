# Unlocked entry point: uses whatever `<nixpkgs>` the caller has. The flake
# (and `use-flake.nix`, for non-flake commands) pin Nixpkgs instead.
#
# There is no product package yet, so for now this evaluates to an attribute
# set rather than to the package. Once `package.nix` exists this file becomes
# `callPackage ./package.nix { }` and the shell moves to its
# `passthru.mkDevShell`.
{
	pkgs ? import <nixpkgs> {
		config = import ./nix/nixpkgs-config.nix;
	},

	# A second, older Nixpkgs, used for two things: a KWin that can still
	# composite without a GPU (see nix/kwin-nested.nix), and the oldest Qt the
	# KDE frontend supports (kdeFloorShell below). 26.05 is the last release
	# whose KWin (6.6) has the QPainter backends. Pass null to do without;
	# KDE windows are then shown undecorated, and there is no kdeFloorShell.
	pkgsWithQPainterKWin ? import (fetchTarball "https://github.com/NixOS/nixpkgs/archive/nixos-26.05.tar.gz") {
		inherit (pkgs.stdenv.hostPlatform) system;
		config = import ./nix/nixpkgs-config.nix;
		overlays = [ ];
	},
}: let

	inherit (pkgs) lib;

	kwinNestedPrefix = if pkgsWithQPainterKWin == null
		then null
		else pkgsWithQPainterKWin.callPackage ./nix/kwin-nested.nix { };

in {
	inherit kwinNestedPrefix;

	devShell = pkgs.callPackage ./nix/devshell.nix {
		inherit kwinNestedPrefix;
	};

	/** The dev shell, with KDE's side taken from the older Nixpkgs: Qt 6.11,
	the oldest Qt the KDE frontend supports (0004, "Amendments", on the
	floor). Everything else, the compiler included, is the dev shell's own.
	What a binary needs of Qt is decided by the Qt it is built against, so
	this is where "still runs on 6.11" is tested.
	*/
	kdeFloorShell = assert lib.assertMsg (pkgsWithQPainterKWin != null) ''
		kdeFloorShell takes its Qt from pkgsWithQPainterKWin, which is null.
	''; assert lib.assertMsg (lib.versions.majorMinor pkgsWithQPainterKWin.qt6.qtbase.version == "6.11") ''
		kdeFloorShell is for Qt 6.11, the floor of the KDE frontend, and
		pkgsWithQPainterKWin has Qt ${pkgsWithQPainterKWin.qt6.qtbase.version}.
	''; pkgs.callPackage ./nix/devshell.nix {
		inherit kwinNestedPrefix;
		inherit (pkgsWithQPainterKWin) qt6 kdePackages;
		# Its Qt reads the font rules, and rules written for a newer fontconfig are to an
		# older one a page of warnings and no rules.
		inherit (pkgsWithQPainterKWin) fontconfig;
	};
}
