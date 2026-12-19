# auth-host

better-auth on its own: the sign-in host. It serves the `/api/auth/*` endpoints — email and
password, emailed codes, password reset, two-step verification, passkeys, Google, Apple and
Microsoft, enterprise SSO, the session cookie cache and the rate limits — on the shared PostgreSQL
database, and signs the session cookie with the same `BETTER_AUTH_SECRET`. The Rust API recognises
that cookie (`apps/api/crates/authz/src/cookie.rs`), looks the session up in the same `session`
table, and proxies `/api/auth/*` to this process.

Rust also exposes the sign-in metadata as `GET /v1/meta/auth` (and `GET /api/meta/auth`). The Node
handler lives under `apps/api`, binds a private Unix socket (reached through a shared volume in
production), and manages only authentication.

## Run

```sh
cp .env.example .env # from the repository root
pnpm dev:api        # starts Rust and its sign-in handler
```

The process stops at start-up, naming the variable, when the configuration is wrong
(`src/config.ts`). The root `.env` supplies the same `BETTER_AUTH_SECRET` to both processes.
`AUTH_DATABASE_URL` can give sign-in separate credentials for the same database.

## Routes

| Route                     | Answer                                                           |
| ------------------------- | ---------------------------------------------------------------- |
| `GET`, `POST /api/auth/*` | better-auth                                                      |
| `GET /api/meta/auth`      | private provider metadata exposed by Rust as `GET /v1/meta/auth` |
| `GET /health`             | the process is up                                                |
| `GET /ready`              | the database answers (503 when it does not)                      |

Everything else is a 404. Origins are checked before better-auth sees a request (`BETTER_AUTH_TRUSTED_ORIGINS`
and `WEB_URL`, plus any localhost page outside production). The client address better-auth rate
limits on is the socket's, or the `X-Forwarded-For` hop behind a proxy listed in `TRUSTED_PROXIES`.

## Mail

Everything goes through the `Mailer` interface (`src/mail/types.ts`). The default is the log mailer:
nothing is delivered and the line carries a masked recipient and a size, never a code or a link.
`EMAIL_DRIVER=smtp` or `resend` sends for real, and production refuses the log driver. The tests have
no transport at all: they read what the mailer was handed.

## Tests

```sh
pnpm --filter auth-host run test
```

PostgreSQL 18 is needed: each test file that touches the database starts its own throw-away cluster
(`initdb` and `pg_ctl` from `SLATEPENCIL_PG_BIN`, default `/opt/homebrew/opt/postgresql@18/bin`) in a
temporary directory, on 127.0.0.1 and a free port, applies
`apps/api/crates/persistence/migrations/0001_legacy_baseline.sql`, and removes it afterwards. The Redis test
runs when a `redis-server` is installed (`SLATEPENCIL_REDIS_SERVER`, default `/opt/homebrew/bin`).

The cookie this process issues is checked against the Rust reader by
`apps/api/parity/gen/auth-cookie.ts` (writes `apps/api/parity/fixtures/auth_cookie.json`) and
`apps/api/crates/authz/tests/parity_auth_cookie.rs`.

`../parity/fixtures/auth_mail.json` is a frozen record of what the earlier API's templates produced. It is
not regenerated: with that API removed it is the only statement of the old wording. The sign-in mail's
colours follow the design tokens, so the file records the colours as the tokens currently give them.
