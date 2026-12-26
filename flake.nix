{
  description = "wallpaper.studio.svg — animated SVG background generator (mood + resolution matching)";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAll (
        pkgs:
        rec {
          wallpaper-studio-svg = pkgs.rustPlatform.buildRustPackage {
            pname = "wallpaper-studio-svg";
            version = "0.1.0";
            # only what the build reads; ./tests holds the goldens `cargo test` checks
            src = pkgs.lib.fileset.toSource {
              root = ./.;
              fileset = pkgs.lib.fileset.unions [
                ./Cargo.toml
                ./Cargo.lock
                ./build.rs
                ./parameters.proto
                ./src
                ./templates
                ./tests
              ];
            };
            cargoLock.lockFile = ./Cargo.lock;
            nativeBuildInputs = [ pkgs.protobuf ];
            PROTOC = "${pkgs.protobuf}/bin/protoc";
          };
          default = wallpaper-studio-svg;
        }
      );

      checks = forAll (pkgs: {
        wallpaper-studio-svg = self.packages.${pkgs.stdenv.hostPlatform.system}.wallpaper-studio-svg;
      });

      apps = forAll (pkgs: rec {
        wallpaper-studio-svg = {
          type = "app";
          program = "${self.packages.${pkgs.stdenv.hostPlatform.system}.wallpaper-studio-svg}/bin/wallpaper-studio-svg";
        };
        default = wallpaper-studio-svg;
      });

      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
          packages = [
            pkgs.cargo
            pkgs.rustc
            pkgs.rustfmt
            pkgs.clippy
            pkgs.protobuf
            # What `make verify` and the hooks call.
            pkgs.cargo-mutants
            pkgs.jq
            pkgs.nodejs
            pkgs.shellcheck
            pkgs.actionlint
            pkgs.check-jsonschema
            pkgs.typos
          ];
          PROTOC = "${pkgs.protobuf}/bin/protoc";
          # Don't point Git at a missing hook when entering from another repo.
          shellHook = ''
            # .githooks/pre-commit re-enters this shell unless it is already in it,
            # which it tells from here: enter from the root of this checkout.
            export HARNESS_DEV_SHELL=$(pwd -P)
            if [ -x .githooks/pre-commit ]; then
              git config core.hooksPath .githooks || true
            fi
          '';
        };
      });
    };
}
