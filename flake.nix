{
  description = "Jacinto: Spanish grammar checker for Neovim";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    flake-parts = {
      url = "github:hercules-ci/flake-parts";
    };

    crane = {
      url = "github:ipetkov/crane";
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
        let
          craneLib = inputs.crane.mkLib pkgs;

          commonArgs = {
            src = ./.;
            strictDeps = true;
            doCheck = false;
          };

          # Build each package's dependencies once. `buildDepsOnly` replaces the
          # workspace sources with stubs, so editing Jacinto's own code reuses
          # the cached dependency artifacts instead of rebuilding them.
          mkJacintoPackage =
            {
              pname,
              version,
              package,
            }:
            let
              args = commonArgs // {
                inherit pname version;
                cargoExtraArgs = "--locked -p ${package}";
              };

              cargoArtifacts = craneLib.buildDepsOnly (
                args
                // {
                  src = craneLib.cleanCargoSource ./.;
                }
              );
            in
            craneLib.buildPackage (args // { inherit cargoArtifacts; });
        in
        {
          packages = {
            jacinto-ls = mkJacintoPackage {
              pname = "jacinto-ls";
              version = "2.7.1";
              package = "jacinto-ls";
            };

            jacinto-cli = mkJacintoPackage {
              pname = "jacinto-cli";
              version = "0.1.0";
              package = "jacinto-cli";
            };

            jacinto-nvim = pkgs.stdenvNoCC.mkDerivation {
              pname = "jacinto-nvim";
              version = "2.7.1";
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
