# `default.nix`, but with the Nixpkgs revisions that flake.lock pins, for
# commands that do not speak flakes: `nix-shell use-flake.nix -A devShell`,
# `nix-build use-flake.nix -A devShell`.
let
	lock = builtins.fromJSON (builtins.readFile ./flake.lock);

	locked = input: import (builtins.fetchTree lock.nodes.${input}.locked) {
		config = import ./nix/nixpkgs-config.nix;
		overlays = [ ];
	};

in import ./default.nix {
	pkgs = locked "nixpkgs";
	pkgsWithQPainterKWin = locked "nixpkgs-kwin-qpainter";
}
