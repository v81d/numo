{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
  };

  outputs = {nixpkgs, ...}: let
    inherit (nixpkgs) lib;
    forAllSystems = lib.genAttrs lib.systems.flakeExposed;
  in {
    devShells = forAllSystems (
      system: let
        pkgs = nixpkgs.legacyPackages.${system};
      in {
        default = pkgs.mkShell {
          packages = with pkgs; [
            python3
            uv
            pyright
            ruff
            isort

            # mysqlclient
            pkg-config
            mariadb-connector-c
            stdenv.cc

            # database stuff
            mariadb
          ];

          env = lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
            # Python libraries often load native shared objects using dlopen(3).
            # Setting LD_LIBRARY_PATH makes the dynamic library loader aware of libraries without using RPATH for lookup.
            LD_LIBRARY_PATH = lib.makeLibraryPath pkgs.pythonManylinuxPackages.manylinux1;
          };

          shellHook = ''
            unset PYTHONPATH

            uv sync
            . .venv/bin/activate

            export MYSQL_HOME="$PWD/.dev/mariadb"
            export MYSQL_DATADIR="$MYSQL_HOME/data"
            export MYSQL_SOCKET="$MYSQL_HOME/mysql.sock"
            export MYSQL_PORT=3307

            mkdir -p "$MYSQL_HOME"

            if [ ! -d "$MYSQL_DATADIR" ]; then
              echo "Installing development MariaDB database..."
              mariadb-install-db \
                --datadir="$MYSQL_DATADIR" \
                --auth-root-authentication-method=normal
            fi

            if ! mariadb-admin --socket="$MYSQL_SOCKET" ping >/dev/null 2>&1; then
              echo "Starting development MariaDB database..."

              mariadbd \
                --datadir="$MYSQL_DATADIR" \
                --socket="$MYSQL_SOCKET" \
                --port="$MYSQL_PORT" \
                --bind-address=127.0.0.1 \
                --pid-file="$MYSQL_HOME/mysql.pid" \
                --log-error="$MYSQL_HOME/mysql.log" \
                --tmpdir=/tmp \
                --user="$(id -un)" &

              for i in $(seq 1 30); do
                if mariadb-admin --socket="$MYSQL_SOCKET" ping >/dev/null 2>&1; then
                  break
                fi
                sleep 1
              done

              if ! mariadb-admin --socket="$MYSQL_SOCKET" ping >/dev/null 2>&1; then
                echo "Development MariaDB server failed to start after 30 attempts. Check $MYSQL_HOME/mysql.log for more details."
                return 1
              fi
            fi

            echo "Development MariaDB server running on port $MYSQL_PORT."
          '';
        };
      }
    );
  };
}
