# `default.nix`, but with the Nixpkgs that flake.lock pins, for commands that
# do not speak flakes: `nix-shell use-flake.nix -A devShell`,
# `nix-build use-flake.nix -A devShell`.
let
	lock = builtins.fromJSON (builtins.readFile ./flake.lock);
	nixpkgs = builtins.fetchTree lock.nodes.nixpkgs.locked;
in import ./default.nix {
	pkgs = import nixpkgs {
		config = import ./nix/nixpkgs-config.nix;
		overlays = [ ];
	};
}
