# Local setup

This guide takes a fresh checkout to a running Slatepencil portal and API on your own computer,
using fictional records only. It was rehearsed on macOS 27.4 (arm64) on 19 December 2026 through
sign-up, email verification, sign-in, institution onboarding and the Classes screen. Linux and
Windows were not yet tested.

Never point these steps at a shared, staging or production database. Use made-up names, email
addresses and records throughout.

## What you need

| Tool       | Version                                       | Notes                                                                                             |
| ---------- | --------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| Git        | Any current release                           |                                                                                                   |
| Node.js    | 26.13.1 (`.node-version`), or `>=24.22.3 <25` | The workspace engine range excludes Node 25 and 27.                                               |
| pnpm       | 12.23.0                                       | Enabled through Corepack or installed directly (`packageManager` pins the version).               |
| Rust       | 1.100.0                                       | `apps/api/rust-toolchain.toml` selects the pinned toolchain when you use `rustup`.                |
| PostgreSQL | 18                                            | `initdb`, `pg_ctl` and `psql` must be available. `scripts/dev-db.sh` creates a throwaway cluster. |
| OpenSSL    | Any current release                           | Used to generate the local database certificates and a secret.                                    |

`pnpm-workspace.yaml` sets `minimumReleaseAge: 4320`, so pnpm only installs package versions
published at least three days before the install date. The committed `pnpm-lock.yaml` is what makes
installs reproducible; do not edit it by hand.

## 1. Install dependencies

From the repository root:

```sh
git clone https://github.com/Divith123/Slatepencil.git
cd Slatepencil
pnpm install --frozen-lockfile
```

You can skip PostgreSQL, Rust and the portal for a first look at the public website:

```sh
pnpm --filter site dev
```

Open <http://localhost:3001>. The page needs no database or account and uses no client-side
JavaScript. Stop it with <kbd>Ctrl</kbd>+<kbd>C</kbd>. Everything below is for the school portal
and API.

## 2. Start a disposable PostgreSQL 18 database

The helper script initialises a fresh cluster under `/tmp/slatepencil-local-pg`, enables TLS with a
self-signed CA and server certificate for `127.0.0.1` and `localhost`, creates the owner role
`slate_owner` and runtime role `slate_app`, creates the `slatepencil` database and prints the lines
to put in the root `.env`:

```sh
scripts/dev-db.sh start
```

It prints values like these (the port and path depend on what you pass):

```text
DATABASE_URL=postgres://slate_app:local_app_only@127.0.0.1:55432/slatepencil?sslmode=verify-full&sslrootcert=/tmp/slatepencil-local-pg/certs/ca.crt
AUTH_DATABASE_URL=postgres://slate_app:local_app_only@127.0.0.1:55432/slatepencil
OWNER_DATABASE_URL=postgres://slate_owner:local_owner_only@127.0.0.1:55432/slatepencil?sslmode=verify-full&sslrootcert=/tmp/slatepencil-local-pg/certs/ca.crt
DATABASE_CA_FILE=/tmp/slatepencil-local-pg/certs/ca.crt
```

If PostgreSQL 18 is not found automatically, set `SLATEPENCIL_PG_BIN` to its `bin` directory, for
example `SLATEPENCIL_PG_BIN=/opt/homebrew/opt/postgresql@18/bin scripts/dev-db.sh start`. You can
choose another directory and port with `scripts/dev-db.sh start /tmp/my-db 55433`; stop it later
with `scripts/dev-db.sh stop /tmp/my-db`.

The runtime API connects as `slate_app` (no schema ownership); migrations use the owner role
`slate_owner`. The passwords above are fixed local-development placeholders for a loopback-only,
throwaway cluster. Never reuse them anywhere else.

## 3. Configure `.env`

Copy the example file and edit it:

```sh
cp .env.example .env
openssl rand -base64 32        # use the output as BETTER_AUTH_SECRET
```

Set these values in `.env`:

- `BETTER_AUTH_SECRET`: at least 32 characters; the Rust API and sign-in host must share it.
- `DATABASE_URL`, `AUTH_DATABASE_URL` and `DATABASE_CA_FILE`: the values printed by
  `scripts/dev-db.sh start`.
- `OWNER_DATABASE_URL`: the owner URL printed by `scripts/dev-db.sh`, used only for migrations.
- `SLATEPENCIL_ALLOWED_ORIGINS=http://localhost:3000`: already set in `.env.example`. Vite's dev
  proxy forwards `/v1` requests to the Rust API with a different `Host` header, so the API's
  cross-site write check needs the portal origin allowed for cookie-authenticated writes such as
  saving your institution during onboarding.
- `SMTP_*` and `EMAIL_DRIVER`: step 5 below.

The defaults from `.env.example` already match local development: portal on
`http://localhost:3000`, API on `127.0.0.1:4100`, `EMAIL_DRIVER=log`, `VITE_WORKSPACE_DOMAIN=localhost`.
`.env` is ignored by Git. Never commit it or paste its contents into an issue.

## 4. Apply database migrations

From `apps/api`, run the migration binary with the owner URL printed by `scripts/dev-db.sh`:

```sh
cd apps/api
DATABASE_URL='postgres://slate_owner:local_owner_only@127.0.0.1:55432/slatepencil?sslmode=verify-full&sslrootcert=/tmp/slatepencil-local-pg/certs/ca.crt' cargo run --locked -p api --bin migrate
```

The first run applies migrations `0001`–`0006`; a later run prints that the migrations are up to
date. Add `-- --status` to list what is applied and pending without changing anything. Return to
the repository root afterwards.

## 5. Capture local sign-up and password-reset email

The default `EMAIL_DRIVER=log` deliberately prints only a redacted line with a masked recipient and
size. It never prints verification codes or reset links. To read those messages locally, run the
loopback-only SMTP inbox in its own terminal:

```sh
node scripts/dev-mail.mjs
```

It listens on `127.0.0.1:1025`, accepts any SMTP username and password, prints each message's
recipient, subject and plain-text body to that terminal, and sends nothing anywhere else. In
`.env`, switch to SMTP and point it at the inbox:

```dotenv
EMAIL_DRIVER=smtp
SMTP_HOST=127.0.0.1
SMTP_PORT=1025
SMTP_SECURE=false
SMTP_USER=dev
SMTP_PASS=dev
```

Leave the inbox running while you use the portal. The sign-up verification code is six digits and
expires after five minutes. When you are done, stop the script with <kbd>Ctrl</kbd>+<kbd>C</kbd>
and switch `EMAIL_DRIVER` back to `log` if you no longer need it.

## 6. Run the portal, API and sign-in host

From the repository root, with the database running, run:

```sh
pnpm dev
```

This starts three processes through Turbo: Vite on <http://localhost:3000>, the Rust API on
`127.0.0.1:4100`, and the Node sign-in host (Better Auth) on a private Unix socket under `/tmp`.
Check the API from another terminal:

```sh
curl http://127.0.0.1:4100/health   # {"status":"ok"}
curl http://127.0.0.1:4100/ready    # {"status":"ok"} when the database answers
```

`pnpm dev:api` alone runs the Rust API and sign-in host; `pnpm dev:web` alone runs Vite when the
API is already running. `pnpm dev` is the normal path.

## 7. Create a fictional account and institution

Open <http://localhost:3000/signup> and use invented details, for example:

- full name: `Mira Fictional`
- email: `mira@fictional.test` (use an address you do not own; the local inbox receives nothing)
- password: at least 10 characters, stored only in the local database

Agree to the terms, select **Sign up**, and watch the `node scripts/dev-mail.mjs` terminal for the
six-digit code. Enter it on the verification screen, then continue to sign in with the same email
and password.

The onboarding flow then asks for:

1. **Where you are based** — choose a country; postal code and street address are optional.
2. **What type of institution** — for example School, then School (primary and secondary).
3. **Name your institution** — name, code and workspace address, e.g. `Juniper Fictional School`,
   `JFS-001`, `juniper-fictional-school`; the workspace address shows
   `juniper-fictional-school.localhost`.
4. **Who manages it** — the admin contact is required; other fields are optional.
5. **Defaults** — language, currency, date format, time zone, working days, start and end time.
6. **Branding** — optional; leave empty to use the institution logo slot defaults.
7. **Choose your plan** — the Free plan is available without a trial; select **Continue with Free**.
8. **Ready** — select **Continue** to save the workspace.
9. **Setup** — choose **I'm setting up from scratch** to land on the Classes screen.

The local workspace is saved in the local database; no real school data is involved.

## 8. Stop and clean up

Stop `pnpm dev` and the dev-mail script with <kbd>Ctrl</kbd>+<kbd>C</kbd>, then stop and remove the
disposable database if you want a clean slate:

```sh
scripts/dev-db.sh stop
rm -rf /tmp/slatepencil-local-pg
```

Remove `.env` as well if you want to discard the local secret and database URLs. Deleting the
database directory deletes the fictional data; nothing on the network is affected.

## Checks and tests

Run the checks that match your change; see [CONTRIBUTING.md](../CONTRIBUTING.md) for the table.
The main entry points are:

```sh
pnpm check       # lint, format check, types, Rust fmt/clippy/doc, client paths, secrets, tree
pnpm test        # Turbo tests
pnpm build       # Turbo builds
pnpm verify      # check, then test, then build
```

Rust tests need PostgreSQL 18 binaries (`SLATEPENCIL_PG_BIN`) and optionally Redis
(`SLATEPENCIL_REDIS_SERVER`); the Rust and auth-host test suites start their own throwaway
databases. Rust tooling: `cargo fmt`, `cargo clippy`, `cargo doc` and `cargo nextest` are run from
`apps/api` via `pnpm --filter api run check` and `pnpm --filter api run test`.

## Troubleshooting

| Symptom                                                            | Fix                                                                                                                                                      |
| ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `That request did not come from this site.` when saving onboarding | Add `SLATEPENCIL_ALLOWED_ORIGINS=http://localhost:3000` to `.env` and restart `pnpm dev`.                                                                |
| No verification code appears                                       | `EMAIL_DRIVER=log` never prints codes. Run `node scripts/dev-mail.mjs` and set the `EMAIL_DRIVER=smtp` and `SMTP_*` values from step 5.                  |
| `BETTER_AUTH_SECRET` must be at least 32 characters                | Generate one with `openssl rand -base64 32` and use the same value for the API and sign-in host.                                                         |
| Database certificate or TLS error                                  | Use the exact URLs printed by `scripts/dev-db.sh` (including `sslmode=verify-full&sslrootcert=...`) and keep `DATABASE_CA_FILE` pointing at `ca.crt`.    |
| Port 3000, 4100 or 1025 already in use                             | Stop the process using it, or set `SLATEPENCIL_WEB_PORT` / `SLATEPENCIL_API_BIND` (plus `SLATEPENCIL_ALLOWED_ORIGINS`) and choose another dev-mail port. |
| `pnpm install` fails because a package is too new                  | `minimumReleaseAge: 4320` rejects releases younger than three days. Wait for a release to age or use the committed lockfile.                             |
| Missing `initdb`/`pg_ctl`                                          | Set `SLATEPENCIL_PG_BIN` to your PostgreSQL 18 `bin` directory.                                                                                          |
| Onboarding status returns to an earlier step                       | A saved draft is loaded from the database. Check the API terminal and `/tmp` logs for the failing request; clear the local database to start over.       |

## What this guide does not cover

- The Expo mobile app needs a native development build and device setup; see
  [apps/mobile/README.md](../apps/mobile/README.md). The SQLCipher release checklist in
  `apps/mobile/docs/sqlcipher-release-check.md` has not been run.
- The Tauri desktop shell opens the portal; see [apps/desktop/README.md](../apps/desktop/README.md).
- Hosted deployment on Instabox machines and Cloudflare Pages is described in
  [deploy/README.md](../deploy/README.md) and
  [deploy/instabox/frontdoor/README.md](../deploy/instabox/frontdoor/README.md).
