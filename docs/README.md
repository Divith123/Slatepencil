# Slatepencil documentation

Start with the section that matches what you need. The public story lives at
<https://www.slatepencil.byonedot.in>.

## Start here

- [Local setup](getting-started.md) — a fresh checkout to a running portal, API and fictional
  institution on your computer.
- [Contributing](../CONTRIBUTING.md) — where to help, how to send a change and which checks to run.
- [Support](../SUPPORT.md) — where to ask, what is covered and what is not.
- [Maintainers](../MAINTAINERS.md) — who decides, how responsibility is shared and what happens
  during breaks.
- [Security](../SECURITY.md) — private vulnerability reporting.
- [Code of conduct](../CODE_OF_CONDUCT.md) — participation standards, conduct reporting and its
  current limits.

## Current architecture

- [Architecture](architecture.md) — how the Rust API, sign-in host, portal, mobile app, desktop
  shell, static site and front door fit together.
- [API workspace](../apps/api/README.md) — Cargo crates, services, migrations, OpenAPI and parity
  tests.
- [Web portal](../apps/web/README.md), [public site](../apps/site/README.md),
  [mobile app](../apps/mobile/README.md), [desktop shell](../apps/desktop/README.md).
- [Shared UI](../packages/ui/README.md), [i18n](../packages/i18n/README.md) and
  [TypeScript config](../packages/typescript-config/README.md).
- [Deployment](../deploy/README.md) and the
  [Cloudflare Pages front door](../deploy/instabox/frontdoor/README.md).

## Design

- [DESIGN.md](../DESIGN.md) — the product and visual design direction.
- [Styling guide](design/css.md) — native CSS, `--t-*` tokens, component conventions and class
  naming for the portal and shared UI.

## Status, releases and decisions

- [Status](status.md) — what is demonstrated, what exists only in source and what is planned.
- [Roadmap backlog](product/ROADMAP.md) — the 53-area product backlog. It is not a delivery plan.
- [Changelog](../CHANGELOG.md) — dated release notes and limitations.
- [Decisions](decisions.md) — license, public history, mobile scope, reporting routes and CI.
- [Launch checklist evidence, 19 December 2026](launch/checklist-2026-12-19.md) — what was verified
  for the first public prerelease and what remains before wider announcement.
- [Launch post draft](launch-post.md) — suggested announcement copy once the links are public.

## Licenses and provenance

- [Project license](../LICENSE) — MIT, `Copyright (c) 2024-present Byonedot`.
- [Third-party notices](../THIRD_PARTY_NOTICES.md) — bundled artwork, icons, fonts, reference data
  and skills with their sources and terms.
- [License texts](licenses/README.md) — saved third-party license copies.
