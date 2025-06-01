{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-25.05";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, fenix, nixpkgs }:
    let
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
      target = "wasm32-unknown-unknown";
      rust_toolchain = with fenix.packages.x86_64-linux; combine [
        minimal.cargo
        minimal.rustc
        targets.${target}.latest.rust-std
      ];
    in
    {
      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = [
          pkgs.just
          rust_toolchain
          pkgs.spacetimedb
        ];
        shellHook = ''
        '';
      };
    };
}
