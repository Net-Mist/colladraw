{ pkgs, ... }:
{
  # Used to find the project root
  projectRootFile = "flake.nix";

  # Python
  programs.ruff.check = true;
  programs.ruff.format = true;

  # Nix
  programs.nixfmt.enable = true;

  # # Rust
  programs.rustfmt.enable = true;

  # Docker
  # TODO

  # Javascript
  # TODO
}
