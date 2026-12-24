# `nix-shell` entry point; unlocked like `default.nix`.
# For the Nixpkgs pinned in flake.lock: `nix develop`, or
# `nix-shell use-flake.nix -A devShell`.
{ ... }@args: (import ./default.nix args).devShell
