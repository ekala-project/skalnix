{
  description = "Skalnix - A Nix-based game library manager";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    treefmt-nix.url = "github:numtide/treefmt-nix";
    treefmt-nix.inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
      treefmt-nix,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
          ];
        };

        nativeBuildInputs = with pkgs; [
          rustToolchain
          pkg-config
        ];

        buildInputs = with pkgs; [
          # iced dependencies
          fontconfig
          freetype
          expat

          # Vulkan support
          vulkan-loader
          vulkan-headers

          # Wayland/X11
          wayland
          wayland-protocols
          libxkbcommon
          libx11
          libxcursor
          libxi
          libxrandr

          # SQLite
          sqlite

          # For running Nix commands
          nix
        ];

      in
      {
        legacyPackages = pkgs;

        devShells.default = pkgs.mkShell {
          inherit buildInputs nativeBuildInputs;

          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath buildInputs;

          shellHook = ''
            echo "🎮 Skalnix development environment"
            echo "Rust version: $(rustc --version)"
            echo "Cargo version: $(cargo --version)"
            echo ""
            echo "Quick start:"
            echo "  cargo build    - Build the project"
            echo "  cargo run      - Run Skalnix"
            echo "  cargo test     - Run tests"
            echo "  cargo clippy   - Lint code"
          '';
        };

        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "skalnix";
          version = "0.1.0";

          src = ./.;

          cargoLock = {
            lockFile = ./Cargo.lock;
          };

          inherit nativeBuildInputs buildInputs;

          meta = with pkgs.lib; {
            description = "A Nix-based game library manager";
            homepage = "https://github.com/ekala-project/skalnix";
            license = licenses.mit;
            maintainers = [ ];
            platforms = platforms.linux;
          };
        };

        apps.default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/skalnix";
        };

        formatter =
          let
            fmt = treefmt-nix.lib.evalModule pkgs {
              programs.rustfmt.enable = true;
              programs.nixfmt.enable = true;
            };
          in
          fmt.config.build.wrapper;
      }
    );
}
