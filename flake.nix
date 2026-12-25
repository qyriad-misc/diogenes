{
	inputs = {
		# Not flake inputs in the evaluation sense: the flake only locks the
		# revisions, and evaluation goes through plain `import` so that
		# default.nix, shell.nix and the flake cannot drift apart.
		nixpkgs = {
			url = "github:NixOS/nixpkgs/nixos-unstable";
			flake = false;
		};

		# For a KWin that composites without a GPU, and for the oldest Qt the
		# KDE frontend supports; see default.nix.
		# Do not move this past 26.05.
		nixpkgs-kwin-qpainter = {
			url = "github:NixOS/nixpkgs/nixos-26.05";
			flake = false;
		};
	};

	outputs = {
		self,
		nixpkgs,
		nixpkgs-kwin-qpainter,
	}: let
		lib = import (nixpkgs + "/lib");

		# The Linux frontends are what this shell is for. macOS and Windows
		# have their own toolchains and do not go through Nix.
		systems = [
			"x86_64-linux"
			"aarch64-linux"
		];

		importFor = system: path: import path {
			inherit system;
			config = import ./nix/nixpkgs-config.nix;
			overlays = [ ];
		};

		perSystem = system: import ./default.nix {
			pkgs = importFor system nixpkgs;
			pkgsWithQPainterKWin = importFor system nixpkgs-kwin-qpainter;
		};

	in {
		devShells = lib.genAttrs systems (system: {
			default = (perSystem system).devShell;
			# The oldest Qt the KDE frontend supports: `nix develop .#kde-floor`.
			kde-floor = (perSystem system).kdeFloorShell;
		});
	};
}
