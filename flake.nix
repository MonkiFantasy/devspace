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
            # Route A: Nix provides the base runtime/tools.
            # App-level npm CLIs stay in apps/*.toml for this demo.
            cargo
            rustc
            rustfmt
            clippy
            git
            vim
            nodejs_22
            fastfetch
            starship
            nixpkgs-fmt
            # cloudflared can be enabled after checking package availability on the target VPS.
            # cloudflared
          ];

          shellHook = ''
            if command -v starship >/dev/null 2>&1; then
              eval "$(starship init bash)"
            fi

            echo "devspace shell: ${system}"
            echo "try: cargo run -- init | check | plan"
          '';
        };
      });
}
