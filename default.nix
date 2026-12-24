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
}: {
	devShell = pkgs.callPackage ./nix/devshell.nix { };
}
