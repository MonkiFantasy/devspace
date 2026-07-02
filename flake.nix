{
  description = "devspace demo: reproducible tools for a portable AI-agent development workspace";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
      in
      {
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            rustfmt
            clippy
            git
            vim
            cloudflared
          ];

          shellHook = ''
            echo "devspace shell: ${system}"
            echo "try: cargo run -- init | check | plan"
          '';
        };
      });
}
