# Decisions

Short records of choices that affect contributors and readers. Dates are UTC. If a decision
changes, add a new note with its date rather than silently rewriting history.

## D1 · License: MIT · 19 December 2026

Slatepencil is released under the MIT License, with the copyright line
`Copyright (c) 2024-present Byonedot`. Commercial use, modification and redistribution are allowed
provided the copyright and permission notice are included in copies or substantial portions.
Incoming contributions are accepted under the same license. Third-party assets, fonts, icons,
reference data and optional agent skills keep their own terms, listed in
[THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) and `docs/licenses/`.

## D2 · Public Git history and branches · 19 December 2026

The public repository has one branch, `main`, containing a single root commit. Earlier development
history and the separate `beta` line were not published; the single commit removes personal author
metadata and unreviewed assets while keeping the reviewed tree. Future changes should use focused
commits and pull requests. Rewriting public history again is reserved for concrete privacy, rights
or security problems. Tags and releases point to reviewed commits.

## D3 · No public demo account or live-data demos · 19 December 2026

The public website does not publish demo credentials or a demo sign-in flow. The register image and
all examples use fictional records from a disposable local database. Live production data must not
be mutated for screenshots, tests, issue reproductions or demos. Contributors should use the local
setup in [getting-started.md](getting-started.md) and the loopback dev-mail inbox.

## D4 · One public site, one private portal · 19 December 2026

- `https://www.slatepencil.byonedot.in` is the static public page, served by Cloudflare Pages
  project `slatepencil-site`. It is the only search-indexable surface and links to the founder
  letter, source code, issue chooser and license.
- `https://slatepencil.byonedot.in` is the portal login entry, served by Cloudflare Pages project
  `slatepencil-frontdoor` and proxying only API and health paths to the Instabox machines. App
  responses carry `noindex, nofollow`.
- The site states the project is fully open source under MIT and commercial use is allowed. It
  makes no trial, pricing, support-response or adoption claims.

## D5 · Mobile scope stated plainly · 19 December 2026

The Expo app is not a mock-data prototype. It has real sign-in, SQLCipher-encrypted local storage,
an outbox and sync engine, and working Today and Me screens. Browse, Approvals and Insights are
`Unavailable` placeholder screens. The signed-device SQLCipher release checklist in
`apps/mobile/docs/sqlcipher-release-check.md` has not been run, and unit tests against a fake
database are not presented as evidence of encryption. See [status.md](status.md).

## D6 · Community and private reporting routes · 19 December 2026

- Security vulnerabilities go through GitHub private vulnerability reporting:
  <https://github.com/Divith123/Slatepencil/security/advisories/new>. Do not open public issues
  with vulnerability details.
- Conduct concerns use GitHub's [Report abuse](https://github.com/contact/report-abuse) form. It
  requires a GitHub account, goes to GitHub Trust & Safety rather than directly to the maintainer,
  and may not share the reporter's identity with the maintainer. No project-specific confidential
  conduct email exists; none is invented in the docs. The limits and conflicts handling are stated
  in [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) and recorded in
  [docs/launch/checklist-2026-12-19.md](launch/checklist-2026-12-19.md).
- Ordinary help uses issues and discussions as described in [SUPPORT.md](../SUPPORT.md). There is
  no promised response time, release schedule, trial or support plan.

## D7 · CI without deployment secrets · 19 December 2026

`.github/workflows/ci.yml` is configured for pushes to `main` and pull requests with
`contents: read`, no steps that use repository secrets, and actions pinned to full commit SHAs
(checkout credentials are not persisted): reproducible pnpm install, formatting/lint/type checks,
secret and tree checks, web/mobile/UI/i18n/sign-in host tests, site and web builds, and front-door
tests/package. The push-triggered run for the first public prerelease did not start because GitHub
reported the account locked due to a billing issue; the same commands were run locally and passed,
and hosted CI remains a documented exception until the billing lock is resolved. Rust compile
checks and PostgreSQL-backed tests need extra toolchains/services and stay documented local checks
until a dedicated CI job is verified. The Pages deploy job lives at `deploy/instabox/frontdoor/pages.workflow.yml` and is not
in `.github/workflows` because repository secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`
are not configured. Instabox machines continue to self-deploy from `origin/main`.

## D8 · Local development helpers · 19 December 2026

`scripts/dev-db.sh` creates a disposable PostgreSQL 18 cluster on loopback with TLS, separate
owner/runtime roles and fixed local-only passwords. `scripts/dev-mail.mjs` listens on loopback SMTP
port 1025, accepts dummy credentials and prints decoded mail; it never delivers anywhere. The log
mail driver stays the default and never prints codes or links. `SLATEPENCIL_ALLOWED_ORIGINS=http://localhost:3000`
is set in `.env.example` because the Vite proxy reaches the Rust API with a different `Host` header,
which the API's cross-site write check otherwise rejects. These helpers are only for local
development and are never pointed at shared or production resources.
