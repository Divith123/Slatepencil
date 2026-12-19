# Slatepencil API

Rust backend workspace plus the Node sign-in host that runs alongside it. It is the API behind the
web portal, mobile app and desktop shell, and it shares one PostgreSQL 18 database with the Better
Auth sign-in host.

## Requirements

- Rust **1.100.0** (`apps/api/rust-toolchain.toml`; `rustup` selects it automatically). `cargo
nextest` is needed for `pnpm --filter api run test`.
- PostgreSQL **18** binaries for migrations and database-backed tests. Put them on `PATH` or set
  `SLATEPENCIL_PG_BIN` (for example `/opt/homebrew/opt/postgresql@18/bin`).
- Optional Redis for the sign-in host's rate-limit/session tests: set `SLATEPENCIL_REDIS_SERVER` to
  the directory containing `redis-server` (or have it on `PATH`).
- Node.js 26.13.1 and pnpm 12.23.0 for the workspace scripts and the sign-in host build.
- A root `.env` as described in [docs/getting-started.md](../../docs/getting-started.md).

## Layout

| Path                   | Responsibility                                                                                                                                                                                                                                                 |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `crates/`              | Domain and infrastructure crates: `api-contract`, `authz`, `bench-kernel`, `domain-academic`, `domain-campus`, `domain-core`, `domain-finance`, `domain-institution`, `domain-operations`, `integration`, `jobs`, `observability`, `parity-kit`, `persistence` |
| `services/api`         | Axum HTTP service, SQLx migrations (`crates/persistence/migrations`), OpenAPI document and binaries (`migrate`, `openapi`, `ledger_backfill`)                                                                                                                  |
| `services/worker`      | Drains background jobs defined in `crates/jobs`.                                                                                                                                                                                                               |
| `services/maintenance` | One-off retention and webhook sweep.                                                                                                                                                                                                                           |
| `auth/`                | `auth-host`, a Node process running Better Auth 1.7 (email/password, email verification, password reset, passkeys, SSO) on a private Unix socket in development and production. See [auth/README.md](auth/README.md).                                          |
| `parity/`              | Frozen fixtures and generators that compare the Rust API with the retired backend. Do not regenerate them unless the contract intentionally changes.                                                                                                           |
| `scripts/`             | `dev.mjs` launcher, route-parity check, test-registry check and reference-data refresh.                                                                                                                                                                        |

## Run locally

From the repository root, after following [docs/getting-started.md](../../docs/getting-started.md)
and applying migrations:

```sh
pnpm dev          # portal + Rust API (127.0.0.1:4100) + sign-in host
pnpm dev:api      # only the Rust API and sign-in host
```

`pnpm --filter api run dev` starts the Rust API and builds/spawns the auth host. It requires
`DATABASE_URL` and `BETTER_AUTH_SECRET` in the root `.env` (or exported). Check the service:

```sh
curl http://127.0.0.1:4100/health   # {"status":"ok"}
curl http://127.0.0.1:4100/ready    # {"status":"ok"} when PostgreSQL answers
```

Routes belong under `/v1/...`; `/api/auth/*` and `/api/meta/auth` are proxied to or served for the
sign-in host; `/reference/*` serves the bundled country, currency, phone-code and postal
catalogues.

## Database and migrations

Migrations are append-only SQL files in `crates/persistence/migrations/` (`0001`–`0006` today). The
API connects as the runtime role (`DATABASE_URL`, `slate_app` in local development), which does not
own the schema. Apply migrations with the owner URL printed by `scripts/dev-db.sh`:

```sh
cd apps/api
DATABASE_URL='postgres://slate_owner:...@127.0.0.1:55432/slatepencil?sslmode=verify-full&sslrootcert=...' \
  cargo run --locked -p api --bin migrate
# or add: -- --status   to list applied and pending migrations without changing anything
```

`AUTH_DATABASE_URL` can give the sign-in host separate credentials for the same database (a plain
`postgres://` URL in local development). Never use shared or production databases for development
or tests.

## Checks and tests

```sh
pnpm --filter api run check    # test-registry check, cargo fmt --check, clippy -D warnings, rustdoc -D warnings
pnpm --filter api run test     # cargo nextest --workspace --all-features --locked --no-fail-fast + doc tests
pnpm --filter api run audit    # cargo audit && cargo deny check
pnpm --filter api run routes   # route-table parity check
pnpm --filter api run openapi  # regenerate services/api/openapi.json after route/contract changes
pnpm check-clients             # from the root: every portal /v1 path is served by this API
```

Database-backed Rust tests start throwaway PostgreSQL 18 clusters on loopback from
`SLATEPENCIL_PG_BIN` (or `PATH`), apply migrations and remove them afterwards. Set
`SLATEPENCIL_REDIS_SERVER` if you want Redis-backed sign-in tests to run; they are skipped when no
`redis-server` is available. Node auth-host tests:

```sh
pnpm --filter auth-host run test
```

`pnpm --filter api run parity:gen` and `parity:data` rewrite frozen fixtures and are for intentional
contract changes only. `pnpm --filter api run reference:update` refreshes the bundled
`@countrystatecity` data; keep `services/api/src/reference/data/NOTICE.txt` with it.

## Boundaries

- `apps/api` owns HTTP handlers, domain rules, persistence and background jobs. The portal talks
  only to `/v1/...` (and `/api/auth/*` for sign-in).
- The Node `auth/` host owns Better Auth endpoints and sessions; the Rust `authz` crate verifies
  the shared session cookie and reads the same `session` table.
- Sync endpoints support the mobile outbox; see [apps/mobile/README.md](../mobile/README.md) for
  what is real and what is a placeholder.
- No secrets, real school data or live database URLs belong in tests, fixtures, issues or commits.
