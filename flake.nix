{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-25.05";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    treefmt-nix.url = "github:numtide/treefmt-nix";
  };

  outputs =
    {
      self,
      fenix,
      nixpkgs,
      treefmt-nix,
      systems,
    }:
    let
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
      eachSystem = f: nixpkgs.lib.genAttrs (import systems) (system: f nixpkgs.legacyPackages.${system});
      treefmtEval = eachSystem (pkgs: treefmt-nix.lib.evalModule pkgs ./nix/treefmt.nix);
      rust_wasm_toolchain =
        with fenix.packages.x86_64-linux;
        combine [
          minimal.cargo
          minimal.rustc
          targets.wasm32-unknown-unknown.latest.rust-std
        ];
      rust_toolchain = fenix.packages.x86_64-linux.stable.toolchain;
      # diffusers_main = import ./nix/diffusers_main.nix { pkgs = pkgs; };
      packageOverrides = self: super: {
        torchao = self.callPackage ./nix/torchao.nix { };
        torch = super.torch-bin; # to benefit from GPU without compilation
        torchvision = super.torchvision-bin; # to benefit from GPU without compilation
        diffusers = self.callPackage ./nix/diffusers_main.nix { };
        bitsandbytes = self.callPackage ./nix/bitsandbytes.nix { };
      };
      python = pkgs.python312.override {
        inherit packageOverrides;
        self = python;
      };

      pythonWithPackages = python.withPackages (
        python-pkgs: with python-pkgs; [
          tqdm
          torch
          torchvision
          opencv4
          einops

          # needed for BiRefNet training code, more specifically
          # https://kornia.readthedocs.io/en/stable/filters.html#kornia.filters.laplacian
          kornia

          # Torch IMage Models
          # https://huggingface.co/docs/timm/index
          timm
          transformers

          # Webserver
          fastapi
          uvicorn
          python-multipart
          coloredlogs
          httpx
          diffusers
          torchao
          protobuf6
          accelerate
          peft
          sentencepiece
          bitsandbytes
        ]
      );
      # spacetimedb_110 = pkgs.callPackage ./spacetime.nix { };
    in
    {
      # for `nix fmt`
      formatter = eachSystem (pkgs: treefmtEval.${pkgs.system}.config.build.wrapper);

      # for `nix flake check`
      checks = eachSystem (pkgs: {
        formatting = treefmtEval.${pkgs.system}.config.build.check self;
      });

      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = [
          rust_toolchain
          pkgs.just
          # spacetimedb_110
          pkgs.spacetimedb # 1.1.2
          pkgs.pnpm
          pythonWithPackages
        ];
        shellHook = ''
          export LOG_LEVEL=info
          export DATABASE_URL=sqlite://test_db.sqlite
        '';
      };
    };
}
