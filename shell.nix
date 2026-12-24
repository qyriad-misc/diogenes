# `nix-shell` entry point; unlocked like `default.nix`.
# For the Nixpkgs pinned in flake.lock: `nix develop`, or
# `nix-shell use-flake.nix -A devShell`.
{
	pkgs ? import <nixpkgs> {
		config = import ./nix/nixpkgs-config.nix;
	},
}: (import ./default.nix { inherit pkgs; }).devShell
