{
  description = "rust-comp: local diff viewer with Tauri + React";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [
        "x86_64-linux"
        "aarch64-darwin"
      ];

      imports = [ inputs.treefmt-nix.flakeModule ];

      perSystem =
        { lib, pkgs, ... }:
        let
          nodejs = pkgs.nodejs_26;

          linuxBuildInputs = with pkgs; [
            webkitgtk_4_1
            gtk3
            libsoup_3
            glib-networking
            openssl
            librsvg
          ];

          darwinBuildInputs = with pkgs; [
            apple-sdk_14
            openssl
          ];
        in
        {
          devShells.default = pkgs.mkShell {
            packages =
              with pkgs;
              [
                rustc
                cargo
                rust-analyzer
                rustfmt
                clippy
                nodejs
                pnpm
              ]
              ++ lib.optionals stdenv.hostPlatform.isLinux [ pkg-config ];

            buildInputs = if pkgs.stdenv.hostPlatform.isLinux then linuxBuildInputs else darwinBuildInputs;

            shellHook = lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
              export GIO_EXTRA_MODULES="${pkgs.glib-networking}/lib/gio/modules''${GIO_EXTRA_MODULES:+:$GIO_EXTRA_MODULES}"
              export XDG_DATA_DIRS="$GSETTINGS_SCHEMAS_PATH''${XDG_DATA_DIRS:+:$XDG_DATA_DIRS}"
              export LD_LIBRARY_PATH="${lib.makeLibraryPath [ pkgs.xz ]}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
            '';
          };

          treefmt = {
            projectRootFile = "flake.nix";
            programs = {
              nixfmt.enable = true;
              rustfmt = {
                enable = true;
                edition = "2021";
              };
              prettier.enable = true;
            };
            settings.global.excludes = [
              "pnpm-lock.yaml"
              "src-tauri/gen/*"
            ];
          };
        };
    };
}
