# Slatepencil architecture

Slatepencil is a single-repository education ERP. One backend and database serve a React portal, a
Tauri desktop shell and an Expo mobile app, and a small static Astro site introduces the project.

## Layout

| Path                         | Responsibility                                                                                                    |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `apps/api`                   | Cargo workspace for the Rust backend: `crates/*` (domain and infrastructure), `services/{api,worker,maintenance}` |
| `apps/api/auth`              | Node service running Better Auth — email/password, verification, password reset, passkeys, SSO                    |
| `apps/api/parity`            | Frozen fixtures and generators that keep the Rust backend equivalent to the retired API                           |
| `apps/web`                   | React 19 + Vite 8 portal: TanStack Router file routes, TanStack Query, React Intl, `@repo/ui`                     |
| `apps/mobile`                | Expo SDK 58 / React Native 0.88 app with an encrypted offline store, outbox and sync engine                       |
| `apps/desktop`               | Tauri 2 shell that opens the portal                                                                               |
| `apps/site`                  | Static Astro 7 public page (`www.slatepencil.byonedot.in`) and its robots/llms/sitemap files                      |
| `packages/ui`                | `@repo/ui`: design tokens, native CSS, Base UI components and icons                                               |
| `packages/i18n`              | Shared locale resolution and ICU catalog configuration                                                            |
| `packages/typescript-config` | Shared TypeScript compiler settings                                                                               |
| `deploy/instabox`            | Docker Compose stack, auto-deploy scripts and the Cloudflare Pages worker/proxy for the front door                |
| `docs`                       | This file, the CSS guide (`docs/design/css.md`), the module roadmap (`docs/product/ROADMAP.md`) and licenses      |
| `scripts`                    | Repository-wide checks and generators                                                                             |

## Runtime

```
Browser / desktop shell ──▶ https://slatepencil.byonedot.in
                              │ Cloudflare Pages: static app shell
                              │ /api/* /v1/* /ims/* /health /ready ──▶ Instabox machine
                              ▼
                        Caddy :3000 ──▶ Rust API 127.0.0.1:4100 ──▶ PostgreSQL (Aiven, TLS)
                              │              │ Unix socket
                              │              ▼
                              │        Better Auth (Node) ──▶ same PostgreSQL, sessions
                              ▼
                        Caddy :3001 ──▶ apps/site static files
```

- **Web portal.** `apps/web` is a single-page app. In development Vite proxies `/v1`, `/ims`,
  `/reference` and `/api` to the API and waits for it before serving. The built `dist/` is a static
  bundle; in production it is served by Cloudflare Pages from `slatepencil-frontdoor` (the Pages
  project and worker are in `deploy/instabox/frontdoor`). Pages proxies only the API paths and
  health probes to the Instabox machines; missing HTML routes fall back to the app shell, while
  missing files stay 404s. App responses carry `X-Robots-Tag: noindex, nofollow` because the public
  site owns search results.
- **Rust API.** `apps/api/services/api` is an Axum 0.8 service on Tokio with SQLx 0.9 and
  PostgreSQL 18. Domain logic is split across `crates/domain-*`; `crates/persistence` owns the SQLx
  migrations, `crates/authz` checks sessions and permissions, `crates/jobs` defines background
  work, and `crates/integration` handles outbound calls (mail, webhooks, storage, devices).
  `services/worker` drains background jobs and `services/maintenance` runs the hourly retention and
  webhook sweep.
- **Sign-in.** `apps/api/auth` is a Better Auth 1.7 Node process, started by `apps/api/scripts/dev.mjs`
  for `pnpm dev` and by `apps/api` in production over a private Unix socket. It owns the `/api/auth/*`
  endpoints and writes sessions into PostgreSQL. The Rust API reads the same `BETTER_AUTH_SECRET`,
  verifies the session cookie and looks the session up in the `session` table. Email and password
  registration requires email verification; `EMAIL_DRIVER=log` redacts mail outside production, and
  `smtp` or `resend` send it for real.
- **Mobile.** `apps/mobile` uses Expo Router and an expo-sqlite database with SQLCipher. The device
  keeps a bounded encrypted cache plus an operation outbox (`src/data/policy.ts` lists what may be
  queued and what never is); `src/data/sync/engine.ts` uploads operations and downloads changed
  views against the Rust sync module.
- **Desktop.** `apps/desktop` is a Tauri 2 shell that opens the portal origin
  (`SLATEPENCIL_DESKTOP_URL`, HTTPS in release builds). It has its own cookie store and no native
  IPC permission for the remote page.
- **Public site.** `apps/site` is one static Astro page plus `404.astro`.
  `PUBLIC_SITE_URL` and `PUBLIC_APP_URL` configure canonical URLs, the Sign in links and the 404
  action. Cloudflare Pages serves it from `slatepencil-site`; `robots.txt`, `llms.txt`,
  `llms-full.txt`, `sitemap-index.xml` and the Open Graph image are static files in
  `apps/site/public`.

## Data, contracts and checks

- **Database.** Schema changes are new SQLx migrations in
  `apps/api/crates/persistence/migrations/` (currently `0001`–`0006`). Apply them from `apps/api`
  with a table-owner `DATABASE_URL`:
  `cargo run --locked -p api --bin migrate` (`--status` reports pending migrations without changing
  anything). The installer role serves the API (`DATABASE_URL`); the owner role runs migrations
  (`OWNER_DATABASE_URL` in deployment). `AUTH_DATABASE_URL` optionally gives the sign-in host its
  own credentials on the same database.
- **HTTP contract.** Handlers derive the OpenAPI document. After changing routes, regenerate
  `apps/api/services/api/openapi.json` with `pnpm --filter api run openapi` and run
  `pnpm check-clients` to ensure the portal only calls served `/v1/...` paths. Parity tests compare
  Rust behaviour with the frozen fixtures in `apps/api/parity/fixtures/`; regenerate them with
  `pnpm --filter api run parity:gen` and `parity:data` only when the contract intentionally changes.
- **Modules.** `apps/web/src/routes/_workspace` contains the portal screens (dashboard, admissions
  and admission leads, students, staff, classes, curriculum, attendance, timetable, exams,
  questions, report cards, fees, accounting, payroll, scholarships, library, hostel, transport,
  canteen, gate, cards, certificates, notices, messages, forms, requests, homework, calendar, AI,
  my tasks, approvals and settings). `docs/product/ROADMAP.md` lists the full 53-module product
  scope; `apps/api/crates/domain-*` holds the matching backend rules, with some modules still being
  ported from the retired backend.
- **Checks.** `pnpm check` runs ESLint, Prettier, type checks, `cargo fmt`/`clippy`/`rustdoc`,
  route parity, the secrets scan and `tree:check`; `pnpm check-design`, `pnpm check-boundaries`
  and `pnpm check-vocabulary` guard design tokens, package boundaries and copy. `pnpm test` runs
  Turbo tests (Vitest, Rust nextest/doc tests and mobile unit tests). `pnpm verify` runs check,
  test and build in order. See `README.md` for commands and `AGENTS.md` for optional AI-tool guidance.

## Deployment

- **Machines.** Three Instabox machines run the same Docker Compose stack from `origin/main` via
  `launch.sh` and `deploy.sh`, using Aiven PostgreSQL (and optionally Valkey). `Caddyfile` serves the
  portal and API on one origin behind Caddy and exposes the site build on port 3001; nothing on a
  machine holds production data. Details and the migration/rollback behaviour are in
  `deploy/README.md`.
- **Front door.** Cloudflare Pages hosts both public projects: `slatepencil-frontdoor` (apex
  `slatepencil.byonedot.in`) serves the built portal and runs `pages/_worker.js`, which proxies API
  and health paths through `proxy.js` to the machines with a 90-minute rotation; `slatepencil-site`
  (`www.slatepencil.byonedot.in`) serves the static site directly from Cloudflare's edge. Build and
  deploy commands are in `deploy/instabox/frontdoor/README.md`.
- **CI.** GitHub Actions is enabled and `.github/workflows/ci.yml` is configured for pushes to
  `main` and pull requests with `contents: read` and no secrets: reproducible pnpm install, lint,
  format, type checks, `check-clients`, `check-secrets`, `tree:check`,
  design/boundary/vocabulary checks, generated token/icon/palette checks, site and web builds,
  web/mobile/UI/i18n and sign-in host tests, and front-door tests and packaging. The first pushed
  run for this prerelease did not start a job because GitHub reported the account locked due to a
  billing issue; the equivalent commands were run locally and passed. Rust compile checks and
  PostgreSQL-backed suites still run locally as documented in `CONTRIBUTING.md`; they are not yet
  part of the fast CI job.
  `deploy/instabox/frontdoor/pages.workflow.yml` is kept outside `.github/workflows` because the
  repository does not have `CLOUDFLARE_API_TOKEN` or `CLOUDFLARE_ACCOUNT_ID` secrets configured.
  Once those secrets exist, move it to `.github/workflows/pages.yml`; until then, build, package
  and deploy both Pages projects by hand after site or front-door changes, while the Instabox
  machines continue to self-deploy from `origin/main`.
