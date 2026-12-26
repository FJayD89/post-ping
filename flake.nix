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
        packages =
          with pkgs;
          [
            rustc
          ]
          ++ [
            # (pkgs.writeShellScriptBin "showmsg" ''
            #   $scrpath/showmsg.py $msgpath $tolrpath
            # '')
            (pkgs.writeShellScriptBin "init-notif" ''
              scripts/notif.py $1/msg $1/tolr
            '')
          ];

        env = {
          # showmsg = "scripts/showmsg.py sandbox/msg sandbox/tolr";
          # notif = "$(scripts/showmsg.py $PROJECT_ROOT/sandbox/msg $PROJECT_ROOT/sandbox/tolr)";
        };

        shellHook = ''
          echo "Entered dev shell"
          msgpath=$(realpath sandbox/msg)
          tolrpath=$(realpath sandbox/tolr)
          scrpath=$(realpath scripts)
          motif="\$($scrpath/notif.py $msgpath $tolrpath)"
          showmsg="$scrpath/showmsg.py $msgpath $tolrpath"
          # PS1="post-dev $notif $PS1"
          PS1="post-dev $PS1"
        '';

      };
    };
}
