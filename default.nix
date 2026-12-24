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

	# A second, older Nixpkgs, used for exactly one thing: a KWin that can
	# still composite without a GPU (see nix/kwin-nested.nix). 26.05 is the
	# last release whose KWin (6.6) has the QPainter backends. Pass null to
	# do without; KDE windows are then shown undecorated.
	pkgsWithQPainterKWin ? import (fetchTarball "https://github.com/NixOS/nixpkgs/archive/nixos-26.05.tar.gz") {
		inherit (pkgs.stdenv.hostPlatform) system;
		config = import ./nix/nixpkgs-config.nix;
		overlays = [ ];
	},
}: let

	kwinNestedPrefix = if pkgsWithQPainterKWin == null
		then null
		else pkgsWithQPainterKWin.callPackage ./nix/kwin-nested.nix { };

in {
	inherit kwinNestedPrefix;

	devShell = pkgs.callPackage ./nix/devshell.nix {
		inherit kwinNestedPrefix;
	};
}
