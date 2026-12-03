{
  description = "tmux sidebar listing every Claude Code session with live status";

  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";

  outputs = {
    self,
    nixpkgs,
  }: let
    systems = ["x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin"];
    forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

    pname = "claude-tmux-sidebar";
    inherit ((fromTOML (builtins.readFile ./Cargo.toml)).package) version;
  in {
    packages = forAllSystems (pkgs: rec {
      # The binary alone.
      claude-tmux-sidebar = pkgs.rustPlatform.buildRustPackage {
        inherit pname version;
        src = self;
        cargoLock.lockFile = ./Cargo.lock;
        # Tests spawn tmux and git.
        doCheck = false;
        meta.mainProgram = pname;
      };

      # The tmux plugin, for home-manager's `programs.tmux.plugins`. The binary is
      # linked to where bin/cts and bin/cts-hook look for it, so nothing is
      # downloaded at runtime.
      tmux-plugin = pkgs.tmuxPlugins.mkTmuxPlugin {
        pluginName = pname;
        inherit version;
        src = self;
        rtpFilePath = "sidebar.tmux";
        postInstall = ''
          ln -s ${claude-tmux-sidebar}/bin/${pname} $target/bin/${pname}
        '';
      };

      default = tmux-plugin;
    });

    devShells = forAllSystems (pkgs: {
      default = pkgs.mkShell {
        packages = with pkgs; [cargo rustc clippy rustfmt git tmux];
      };
    });
  };
}
