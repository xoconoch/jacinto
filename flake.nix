{
  description = "Jacinto: Spanish grammar checker for Neovim";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      perSystem =
        { self', pkgs, ... }:
        {
          packages = {
            jacinto-ls = pkgs.rustPlatform.buildRustPackage {
              pname = "jacinto-ls";
              version = "2.6.0";
              src = ./.;
              cargoLock.lockFile = ./Cargo.lock;
              cargoBuildFlags = [
                "-p"
                "jacinto-ls"
              ];
              doCheck = false;
            };

            jacinto-cli = pkgs.rustPlatform.buildRustPackage {
              pname = "jacinto-cli";
              version = "0.1.0";
              src = ./.;
              cargoLock.lockFile = ./Cargo.lock;
              cargoBuildFlags = [
                "-p"
                "jacinto-cli"
              ];
              doCheck = false;
            };

            jacinto-nvim = pkgs.stdenvNoCC.mkDerivation {
              pname = "jacinto-nvim";
              version = "2.6.0";
              src = ./editors/nvim;
              dontBuild = true;
              installPhase = ''
                mkdir -p $out
                cp -r ./* $out/
              '';
            };

            default = self'.packages.jacinto-ls;
          };

          devShells.default = pkgs.mkShell {
            buildInputs = with pkgs; [
              just
              bash
              parallel
              rustup
              gcc
            ];

            shellHook = ''
              echo "Jacinto dev shell: run 'just --list'."
            '';
          };
        };
    };
}
