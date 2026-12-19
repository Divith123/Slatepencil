# Launch checklist evidence — 19 December 2026

This is the 100-point editorial checklist from the open-source review applied to Slatepencil's first
public prerelease, `v0.1.0-alpha.1`, at the single root commit on `main` (tag `v0.1.0-alpha.1`).
Five points are awarded per completed check and zero for pending checks. The review's stop rule
applies: any unresolved rights or personal-data problem would block the release; none is known for
this snapshot.

Checked on macOS 27.4 (arm64) with Node.js 26.13.1, pnpm 12.23.0, Rust 1.100.0, PostgreSQL 18 and
Chromium via Playwright. Remote checks were made signed out.

**Score: 85 / 100** — 17 checks complete; checks 08, 17 and 20 remain pending. Check 08 needs a
second person to try the portal guide, check 17 lacks a project-monitored confidential conduct
channel, and check 20 needs three independent rehearsals. No perfect score is claimed, and wider
announcement should wait for those reader rehearsals and a confirmed conduct route.

## Before changing visibility — 25 / 25

- [x] **01. Right to publish and root license (5).** The founder chose and published the project
      under the MIT License, `Copyright (c) 2024-present Byonedot`, recorded in
      [docs/decisions.md](../decisions.md) D1. This is a founder decision, not independent legal
      advice; any ownership question outside the repository record should still get qualified
      review.
- [x] **02. Metadata, notices and redistribution evidence (5).** `LICENSE`, package `license: "MIT"`
      fields, [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md), the saved texts under
      `docs/licenses/`, the ODbL reference-data notice and the bundled `page-mascot` license agree.
      The obsolete or unattributed image files were removed (mobile sample avatars/posts, web
      member covers, web auth background).
- [x] **03. History, author details, logs and attachments (5).** Public `main` is one root commit
      authored and committed with the GitHub noreply identity; no other public branches or tags
      existed before the prerelease tag, no forks existed, and the old Actions runs were deleted.
      The separate `beta` line is not published. Local-only backups were kept
      outside the repository.
- [x] **04. Examples, images and fixtures (5).** The public register was captured from a local
      disposable database with an invented school, 60 invented students and synthetic attendance.
      The fixtures contain only synthetic `example.test`, `example.com`, `school.example` and
      similar addresses; deleted assets were reviewed before removal. No real student, family or
      staff records are included.
- [x] **05. Branch, scope, owner and support limits (5).** `main` is the only maintained branch; the
      early-release scope is in [README.md](../../README.md),
      [docs/status.md](../status.md) and [SUPPORT.md](../../SUPPORT.md), and ownership/review
      boundaries are in [MAINTAINERS.md](../../MAINTAINERS.md).

## Documentation — 20 / 25

- [x] **06. README leads with purpose and next step (5).** The README starts with the school
      problem, founder note, honest status, the no-database public-site preview and only then the
      repository map and contribution path.
- [x] **07. Fresh checkout reaches the site on port 3001 (5).** A fresh clone of the public
      repository installed with `pnpm install --frozen-lockfile`, and `pnpm --filter site dev`
      served the page on <http://localhost:3001> using only the README steps.
- [ ] **08. A second person follows the portal guide to a fictional register (0, pending).** The
      guide was rehearsed end to end locally on a fresh cluster: sign-up, six-digit code from the
      loopback inbox, verification, sign-in, onboarding and the Classes screen. No second person
      outside this work has yet followed the guide unaided, so the check remains pending.
- [x] **09. App guides describe Slatepencil (5).** The web, API, site, mobile, desktop and shared
      package READMEs describe the current project, commands and ports. No starter promotions,
      donation links or stale framework setup instructions remain.
- [x] **10. Status distinctions (5).** [docs/status.md](../status.md) separates **Released**,
      **Demonstrated**, **Source present** and **Planned**, states that the mobile app's Browse,
      Approvals and Insights screens are `Unavailable` placeholders, and records that the SQLCipher
      release items 1–7 are **NOT RUN**.

## Public experience — 25 / 25

- [x] **11. GitHub About and portal separation (5).** GitHub's description tells the project story
      and its homepage opens <https://www.slatepencil.byonedot.in>; the portal is separately
      labelled **Sign in** and links to `https://slatepencil.byonedot.in/login`. Signed-out
      repository access was checked. Secret scanning and push protection are enabled.
- [x] **12. Live site serves the reviewed `main` build (5).** `slatepencil-site` was rebuilt from
      the reviewed tree with the production public URLs and deployed to Cloudflare Pages. Signed-out
      checks at <https://www.slatepencil.byonedot.in> confirmed the new title, description,
      canonical URL, Open Graph image, one H1, one founder letter and one register image with its
      exact caption and alt text. The 404 page and `robots.txt`, `llms.txt`, `llms-full.txt` and
      sitemap were also checked live.
- [x] **13. Founder approval and no adoption claims (5).** The personal copy is the exact letter
      reviewed and approved for this launch. It makes no school-adoption, endorsement, customer or
      partnership claim.
- [x] **14. Claims match evidence (5).** Pricing, trial, support, version, AI and integration
      wording across the site, README, `SUPPORT.md`, status page, `llms.txt`, `llms-full.txt` and
      issue templates matches the current source, which is an early MIT-licensed prerelease with no
      hosted trial, demo account or response-time promise.
- [x] **15. Responsive, accessible and preview checks (5).** The built site passed 81 automated
      browser checks: axe reports zero WCAG A/AA or best-practice violations on desktop and at
      390 px, no horizontal overflow at 1280, 640 (200% zoom), 390 or 320 px, 200% text zoom,
      visible keyboard focus and skip link, 44 px touch targets, reduced-motion handling, images-off
      alt text, no-JS rendering, no cookies, no analytics and no executable script beyond JSON-LD.
      The 1200×630 Open Graph card and metadata were inspected.

## Participation and release — 15 / 25

- [x] **16. Signed-out code, license, issue chooser and scoped task (5).** With the repository
      public, the code and `LICENSE` are readable signed out, the issue form definitions and three
      small scoped issues are publicly visible, and GitHub redirects a signed-out visitor to sign
      in before opening the new-issue chooser (the site states that a GitHub account is needed to
      post). The open tasks are setup guide on another operating system (`good first issue`),
      register terminology with an educator (`help wanted`) and the story at phone width and
      keyboard zoom (`good first issue`).
- [ ] **17. Conduct and security routes (0, pending).** Private vulnerability reporting is enabled
      and usable at `https://github.com/Divith123/Slatepencil/security/advisories/new`. Conduct
      concerns can use GitHub's Report abuse form. Both are distinct from public support, and their
      limits are stated in [SECURITY.md](../../SECURITY.md) and
      [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md): there is no invented project email, the
      Report abuse form goes to GitHub Trust & Safety rather than directly to the maintainer, and
      responses are best effort. No project-monitored confidential conduct channel is verified, so
      this check remains pending; a confirmed route or a policy decision accepting GitHub-only
      handling is still needed.
- [x] **18. Maintenance policy, PR template and working checks (5).**
      [MAINTAINERS.md](../../MAINTAINERS.md), [SUPPORT.md](../../SUPPORT.md), the small pull request
      template and [CONTRIBUTING.md](../../CONTRIBUTING.md) are present. `.github/workflows/ci.yml`
      is configured for `main` and pull requests with read-only permissions, pinned actions and no
      secrets, and the same commands were run locally for this commit with passing results. The
      GitHub-hosted run for this commit did not start: GitHub reports the account is locked due to
      a billing issue, so no hosted CI pass is claimed. Hosted-runner availability and the Rust and
      PostgreSQL local checks are documented as exceptions.
- [x] **19. Dated prerelease with limits and setup links (5).** GitHub prerelease `v0.1.0-alpha.1`
      is dated 19 December 2026 and points at this commit; [CHANGELOG.md](../../CHANGELOG.md) lists
      what is included, what was demonstrated and what was not verified, linking setup, status,
      contribution and support docs. The live site uses the same early-release status.
- [ ] **20. Three independent reader rehearsals (0, pending).** No educator, developer or potential
      maintainer outside this work has yet tried the three rehearsal questions in the review
      without coaching. The paths and prompts are still published, and the wider launch post should
      wait until these are done or their absence is accepted.

## Verification record

- **Rust workspace:** `cargo nextest run --workspace --all-features --locked` passed all 720 tests
  against PostgreSQL 18; doc tests passed. The mail parity tests map the deliberate current mail
  palette back to the frozen fixtures without changing any text, link or layout, and are documented
  in `apps/api/parity/README.md`.
- **JavaScript and front door:** web 895 tests (83 files), mobile 65 tests plus 2 Node tooling
  tests, UI 62 tests, i18n 2 tests and auth-host 140 passed (4 skipped) with no failures. Front-door
  proxy/worker tests and package passed. `pnpm check`, type checks, generator checks, design token,
  boundary, vocabulary and secret checks passed.
- **Local setup and browser rehearsal:** disposable PostgreSQL from `scripts/dev-db.sh`, loopback
  mail capture from `scripts/dev-mail.mjs`; fictional account `review.flow...@fictional.test`
  created, code read from the local inbox log, email verified, signed in and onboarded to the
  Classes screen. The earlier demo workspace `Aster Vale Public School` contains only invented
  data.
- **Deployment:** both Cloudflare Pages projects were built from this tree with
  `PUBLIC_SITE_URL=https://www.slatepencil.byonedot.in`, `PUBLIC_APP_URL=https://slatepencil.byonedot.in`
  and an empty `VITE_WORKSPACE_DOMAIN` and deployed with `wrangler pages deploy ... --branch main`.
  The portal keeps `noindex, nofollow`; the public site is the only indexable surface.
- **GitHub-hosted CI runner:** the push-triggered run for this commit did not start a job step.
  GitHub's annotation says the job was not started because the account is locked due to a billing
  issue. No hosted CI pass is claimed; the local runs recorded above cover the same fast checks.
  Rust and PostgreSQL tests are also local-only.
- **Not done:** no signed iOS/Android build was tested for SQLCipher; the Tauri desktop shell was
  not opened in this check; no independent human reader rehearsals have happened yet; no
  project-monitored confidential conduct channel is verified (GitHub Report abuse goes to GitHub
  Trust & Safety); hosted GitHub Actions did not run because of the account billing lock, and CI
  does not run Rust or PostgreSQL tests. These are recorded in [docs/status.md](../status.md) and
  the changelog rather than hidden.
