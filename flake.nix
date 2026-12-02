{
  description = "anicli-es - CLI para ver anime en español (Rust)";
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };
  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };

      anicli-es = pkgs.rustPlatform.buildRustPackage {
        pname = "anicli-es";
        version = "2.0.0";
        src = ./.;

        cargoLock.lockFile = ./Cargo.lock;

        nativeBuildInputs = [ pkgs.makeWrapper ];

        postInstall = ''
          wrapProgram $out/bin/anicli-es \
            --prefix PATH : ${pkgs.lib.makeBinPath [ pkgs.mpv pkgs.yt-dlp ]}
        '';
      };
    in
    {
      packages.${system} = {
        default = anicli-es;
        anicli-es = anicli-es;
      };

      devShells.${system}.default = pkgs.mkShell {
        buildInputs = [
          pkgs.cargo
          pkgs.rustc
          pkgs.clippy
          pkgs.rustfmt
          pkgs.mpv
          pkgs.yt-dlp
          pkgs.rofi
          pkgs.libnotify
        ];
      };
    };
}
