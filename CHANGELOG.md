# Changelog

Entries are dated in UTC. Versions are project release labels; package manifests keep their own
versions. Only `main` is maintained.

## [0.1.0-alpha.1] — 2026-12-19

First public prerelease, tagged
[`v0.1.0-alpha.1`](https://github.com/Divith123/Slatepencil/releases/tag/v0.1.0-alpha.1) at the
single root commit on `main`. This is an early evaluation release, not a production-ready school
system. Setup is in [docs/getting-started.md](docs/getting-started.md), contribution rules in
[CONTRIBUTING.md](CONTRIBUTING.md), support boundaries in [SUPPORT.md](SUPPORT.md), demonstrated
scope in [docs/status.md](docs/status.md), and the dated checklist evidence in
[docs/launch/checklist-2026-12-19.md](docs/launch/checklist-2026-12-19.md).

### What is included

- **Project and license.** MIT License (`Copyright (c) 2024-present Byonedot`), package metadata
  aligned, and third-party notices for mascots, Remix Icon, Noto fonts, the Expo template,
  reference data and optional agent skills.
- **Public website (`apps/site`).** A static Astro 7 page with the founder letter, one attendance
  register image using fictional records, links to the source and issue chooser, and static
  robots/llms/sitemap metadata. No cookies, analytics or client-side JavaScript.
- **School portal (`apps/web`).** React 19 + Vite 8 portal with TanStack Router/Query, sign-up,
  email verification, sign-in, institution onboarding and workspace screens built on `@repo/ui`.
- **Backend (`apps/api`).** Rust workspace with the Axum API, SQLx migrations `0001`–`0006`,
  PostgreSQL 18, worker, maintenance sweep, OpenAPI output and parity fixtures. The Node sign-in
  host uses Better Auth on the same database.
- **Mobile (`apps/mobile`).** Expo SDK 58 app with real sign-in, SQLCipher-encrypted local storage,
  an outbox and sync engine, and working Today and Me screens.
- **Desktop (`apps/desktop`).** Tauri 2 shell that opens the portal origin.
- **Deployment (`deploy/instabox`).** Docker Compose stack for Instabox machines and the Cloudflare
  Pages worker/proxy for `slatepencil-frontdoor` and `slatepencil-site`.
- **Community and CI files.** Contributing, support, maintainer, security, conduct, issue forms,
  pull request template, this changelog, status and decisions docs, and a GitHub Actions workflow
  for fast checks and builds.

### Demonstrated locally for this prerelease

Checked on macOS 27.4 (arm64) with Node 26.13.1, pnpm 12.23.0, Rust 1.100.0 and PostgreSQL 18 on
19 December 2026:

- Creating a fictional account, reading the six-digit verification code from the loopback dev-mail
  inbox, verifying the email, signing in and completing institution onboarding through the Classes
  screen.
- Viewing the seeded fictional attendance register (three classes, 60 invented students, fictional
  attendance for 2026-12-10 to 2026-12-18) used for the public screenshot.
- Building and previewing the static public site and packaging the front door. Run `pnpm verify`
  and the checks in [CONTRIBUTING.md](CONTRIBUTING.md) for the current state.

### Limitations and not verified

- **No production readiness claim.** Use fictional records only. Review deployment, privacy,
  backup and access requirements before putting real school data anywhere near it.
- **Mobile placeholders.** Browse, Approvals and Insights are `Unavailable` placeholder screens. The
  SQLCipher device release checklist in `apps/mobile/docs/sqlcipher-release-check.md` has **not**
  been run on signed physical iOS or Android builds; unit tests are not evidence of encryption.
- **Desktop shell.** The Tauri shell is source-present and was not exercised on a device in this
  release check.
- **Human review and conduct route.** No independent educator, developer or potential maintainer
  has completed the reader rehearsals described in the review yet. Conduct concerns currently use
  GitHub's Report abuse form (GitHub Trust & Safety) because no project-monitored confidential
  conduct channel exists. See [docs/launch/checklist-2026-12-19.md](docs/launch/checklist-2026-12-19.md)
  and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
- **Hosted deployment.** The public site and portal are served through separate Cloudflare Pages
  projects and Instabox machines. There is no hosted trial, support plan or service-level
  agreement; see [SUPPORT.md](SUPPORT.md).
- **GitHub-hosted CI runner.** `.github/workflows/ci.yml` is included, but the push-triggered run
  for this prerelease did not start because GitHub reported the account locked due to a billing
  issue. The equivalent fast checks were run locally and passed; no hosted CI pass is claimed.
  Rust compile checks and PostgreSQL-backed test suites are documented local checks and are not yet
  part of the fast workflow.
