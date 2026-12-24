{
	inputs = {
		# Not a flake input in the evaluation sense: the flake only locks the
		# revision, and evaluation goes through plain `import` so that
		# default.nix, shell.nix and the flake cannot drift apart.
		nixpkgs = {
			url = "github:NixOS/nixpkgs/nixos-unstable";
			flake = false;
		};
	};

	outputs = {
		self,
		nixpkgs,
	}: let
		lib = import (nixpkgs + "/lib");

		# The Linux frontends are what this shell is for. macOS and Windows
		# have their own toolchains and do not go through Nix.
		systems = [
			"x86_64-linux"
			"aarch64-linux"
		];

		perSystem = system: import ./default.nix {
			pkgs = import nixpkgs {
				inherit system;
				config = import ./nix/nixpkgs-config.nix;
				overlays = [ ];
			};
		};

	in {
		devShells = lib.genAttrs systems (system: {
			default = (perSystem system).devShell;
		});
	};
}
