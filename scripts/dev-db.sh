#!/usr/bin/env bash
# Starts a disposable local PostgreSQL 18 cluster for Slatepencil with TLS enabled and prints the
# values to put in the root .env. Never point this at a shared or production database.
#
#   scripts/dev-db.sh start [directory] [port]
#   scripts/dev-db.sh stop  [directory]
#
# Defaults: directory /tmp/slatepencil-local-pg, port 55432.
# Set SLATEPENCIL_PG_BIN if PostgreSQL 18's bin directory is not found by pg_config.
set -euo pipefail

command="${1:-start}"
dir="${2:-/tmp/slatepencil-local-pg}"
port="${3:-55432}"

pg_bin="${SLATEPENCIL_PG_BIN:-}"
if [ -z "$pg_bin" ]; then
  if command -v pg_config >/dev/null 2>&1; then
    pg_bin="$(pg_config --bindir)"
  else
    pg_bin="/opt/homebrew/opt/postgresql@18/bin"
  fi
fi

for tool in initdb pg_ctl psql openssl; do
  if [ "$tool" = "openssl" ]; then
    command -v "$tool" >/dev/null 2>&1 || {
      echo "openssl is required" >&2
      exit 1
    }
  elif [ ! -x "$pg_bin/$tool" ]; then
    echo "Missing $tool in $pg_bin. Set SLATEPENCIL_PG_BIN to your PostgreSQL 18 bin directory." >&2
    exit 1
  fi
done

if [ "$command" = "stop" ]; then
  "$pg_bin/pg_ctl" -D "$dir/data" stop -m fast -w
  exit 0
fi

if [ "$command" != "start" ]; then
  echo "usage: $0 start [directory] [port] | stop [directory]" >&2
  exit 2
fi

if [ ! -f "$dir/data/PG_VERSION" ]; then
  mkdir -p "$dir/certs" "$dir/run"
  chmod 700 "$dir/certs"
  openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -sha256 \
    -subj "/CN=Slatepencil Local Dev CA" \
    -keyout "$dir/certs/ca.key" -out "$dir/certs/ca.crt" 2>/dev/null
  openssl req -new -newkey rsa:2048 -nodes -sha256 -subj "/CN=127.0.0.1" \
    -keyout "$dir/certs/server.key" -out "$dir/certs/server.csr" 2>/dev/null
  printf 'subjectAltName=IP:127.0.0.1,DNS:localhost\nextendedKeyUsage=serverAuth\n' \
    > "$dir/certs/server.ext"
  openssl x509 -req -in "$dir/certs/server.csr" -CA "$dir/certs/ca.crt" \
    -CAkey "$dir/certs/ca.key" -CAcreateserial -out "$dir/certs/server.crt" \
    -days 3650 -sha256 -extfile "$dir/certs/server.ext" 2>/dev/null
  chmod 600 "$dir/certs/ca.key" "$dir/certs/server.key"
  "$pg_bin/initdb" -D "$dir/data" -U slate_owner --auth-local=trust \
    --auth-host=scram-sha-256 --encoding=UTF8 --locale=C >/dev/null
fi

if ! "$pg_bin/pg_ctl" -D "$dir/data" status >/dev/null 2>&1; then
  "$pg_bin/pg_ctl" -D "$dir/data" -l "$dir/postgres.log" \
    -o "-p $port -k $dir/run -h 127.0.0.1 -c ssl=on -c ssl_cert_file=$dir/certs/server.crt -c ssl_key_file=$dir/certs/server.key" \
    start -w >/dev/null
fi

"$pg_bin/psql" -h "$dir/run" -p "$port" -U slate_owner -d postgres -v ON_ERROR_STOP=1 -q <<'SQL'
ALTER ROLE slate_owner PASSWORD 'local_owner_only';
DO $do$
BEGIN
  IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'slate_app') THEN
    CREATE ROLE slate_app LOGIN PASSWORD 'local_app_only';
  END IF;
END
$do$;
SELECT 'CREATE DATABASE slatepencil OWNER slate_owner'
WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = 'slatepencil')\gexec
SQL

"$pg_bin/psql" -h "$dir/run" -p "$port" -U slate_owner -d slatepencil -v ON_ERROR_STOP=1 -q <<'SQL'
GRANT USAGE ON SCHEMA public TO slate_app;
ALTER DEFAULT PRIVILEGES FOR ROLE slate_owner IN SCHEMA public
  GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO slate_app;
ALTER DEFAULT PRIVILEGES FOR ROLE slate_owner IN SCHEMA public
  GRANT USAGE, SELECT ON SEQUENCES TO slate_app;
ALTER DEFAULT PRIVILEGES FOR ROLE slate_owner IN SCHEMA public
  GRANT EXECUTE ON FUNCTIONS TO slate_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO slate_app;
GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO slate_app;
SQL

ca="$dir/certs/ca.crt"
echo "PostgreSQL 18 is running on 127.0.0.1:$port (disposable local cluster in $dir)."
echo "Add these lines to the root .env:"
echo
echo "DATABASE_URL=postgres://slate_app:local_app_only@127.0.0.1:$port/slatepencil?sslmode=verify-full&sslrootcert=$ca"
echo "AUTH_DATABASE_URL=postgres://slate_app:local_app_only@127.0.0.1:$port/slatepencil"
echo "OWNER_DATABASE_URL=postgres://slate_owner:local_owner_only@127.0.0.1:$port/slatepencil?sslmode=verify-full&sslrootcert=$ca"
echo "DATABASE_CA_FILE=$ca"
