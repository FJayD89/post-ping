{
  description = "Post devshell";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
  };

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          rustc
        ];

        env = {
          showmsg = "scripts/showmsg.py sandbox/msg sandbox/tolr";
          notif = "$(scripts/notif.py sandbox/msg sandbox/tolr)";
        };

        shellHook = ''
          echo "Entered dev shell"
          PS1="post-dev $notif $PS1"
        '';
      };
    };
}
