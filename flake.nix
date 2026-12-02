{
  description = "Advent of Code";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
    crane.url = "github:ipetkov/crane";
    self.submodules = true;
  };

  outputs = {
    nixpkgs,
    rust-overlay,
    flake-utils,
    crane,
    ...
  }: let
    allSystems = flake-utils.lib.eachDefaultSystem (
      system: let
        overlays = [rust-overlay.overlays.default];

        pkgs = import nixpkgs {
          inherit system overlays;
        };

        defaultCraneLib = crane.mkLib pkgs;
        craneLib = defaultCraneLib.overrideToolchain (p: p.rust-bin.nightly.latest.default);

        commonArgs = {
          pname = "advent_of_code";
          version = "0.1.0";

          src = ./.;

          strictDeps = true;
          doCheck = false;
        };

        deps-args = {
          cargoArtifacts = craneLib.buildDepsOnly commonArgs;
        };

        crate-args = commonArgs // deps-args;

        advent-of-code-build = craneLib.buildPackage crate-args;
      in {
        devShells.default = pkgs.mkShell {
          buildInputs = [
            (
              pkgs.rust-bin.selectLatestNightlyWith (toolchain:
                toolchain.default.override {
                  extensions = ["rust-src" "rust-analyzer"];
                })
            )
          ];
        };

        packages.default = advent-of-code-build;
      }
    );
  in {
    packages = allSystems.packages;
    devShells = allSystems.devShells;
    hydraJobs.x86_64-linux.default = allSystems.packages.x86_64-linux.default;
  };
}
