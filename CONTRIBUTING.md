# Contributing to Slatepencil

Thanks for taking an interest in Slatepencil. You can help without writing code: describe one
school task you have to do twice, improve an instruction, review terminology or point out an
accessibility barrier. Use fictional examples throughout.

For a small correction, open a focused pull request against **main**. For a larger change, start an
issue and wait for agreement on scope before investing the time. Keep changes to the public site
separate from changes to the portal.

Explain what you changed, why it matters to a reader or a school, and what you checked. Include a
before-and-after screenshot for visible changes, using fictional data. Include the source and
redistribution terms for any new asset. Clearly identify anything you could not verify.

Divith reviews changes as time permits. Small, well-explained contributions are easiest to
review, and a proposal may be deferred. You are welcome to maintain your own fork under the
[project license](LICENSE). See [MAINTAINERS.md](MAINTAINERS.md) for who decides and how
responsibility is shared.

## Before you start

- Read [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) and [SUPPORT.md](SUPPORT.md).
- Search existing issues and pull requests so you do not duplicate work.
- Never report a security vulnerability or conduct concern in a public issue. Follow
  [SECURITY.md](SECURITY.md) for vulnerabilities and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) for
  conduct.
- Read [docs/architecture.md](docs/architecture.md), [docs/status.md](docs/status.md),
  [DESIGN.md](DESIGN.md) and [docs/design/css.md](docs/design/css.md) before changing code.
- `AGENTS.md` and the files under `.agents/` are optional guidance for AI coding tools. They are
  not required to contribute, and the contribution guide and checks below are enough on their own.

## Development setup

Follow [docs/getting-started.md](docs/getting-started.md). It covers the pinned toolchain
(Node 26.13.1, pnpm 12.23.0, Rust 1.100.0, PostgreSQL 18), a disposable local database with TLS,
local sign-up email capture, migrations and the portal on <http://localhost:3000>.

Keep private values out of commits: never add `.env` files, database URLs, tokens, local
certificates or `.next`/`dist`/`target` output. Use invented names, email addresses and records in
tests, screenshots and issues.

## Checks for your change

Run the checks that cover your change. A wording-only edit deserves a lighter path than a database
change; `pnpm verify` is available when you want the full sweep.

| Change                                   | Suggested evidence                                                                                                                                                                                                                                                                                                                                                                                                |
| ---------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Documentation only                       | Preview the Markdown, follow changed links, run `pnpm fmt:check` and `pnpm tree:check`. If you added, moved or deleted a file, run `pnpm tree` and review the generated `tree.md` diff.                                                                                                                                                                                                                           |
| Public website (`apps/site`)             | Preview with `pnpm --filter site dev` on <http://localhost:3001>, then run `pnpm --filter site run check-types` and `pnpm --filter site run build`. Attach desktop and phone views (including 320 px width and keyboard/zoom notes for layout changes). Keep the fictional-data caption and informative alt text accurate.                                                                                        |
| Portal, shared UI or other JS code       | Run `pnpm lint`, `pnpm fmt:check`, `pnpm check-types`, `pnpm check-clients`, `pnpm check-secrets`, plus `pnpm check-design`, `pnpm check-boundaries` and `pnpm check-vocabulary` when the change touches styling, package imports or copy. Run the relevant Vitest suites: `pnpm --filter web run test`, `pnpm --filter mobile run test`, `pnpm --filter @repo/ui run test`, `pnpm --filter @repo/i18n run test`. |
| Rust API, sign-in host or migrations     | Run `pnpm --filter api run check` and `pnpm --filter api run test`; for the Node sign-in host run `pnpm --filter auth-host run test`. PostgreSQL 18 binaries must be on `PATH` or in `SLATEPENCIL_PG_BIN`; Redis is optional and found through `SLATEPENCIL_REDIS_SERVER`. Record any prerequisite you could not install.                                                                                         |
| Database schema or query changes         | Add a new numbered migration under `apps/api/crates/persistence/migrations/`; do not edit migrations that may have been applied. Rehearse against a throwaway cluster from `scripts/dev-db.sh start`, never a shared database. Add or update tests in the owning crate.                                                                                                                                           |
| Mobile or desktop shell                  | Run the relevant unit tests and type checks, and state what you could not verify on a device. Device-only checks are listed in `apps/mobile/docs/sqlcipher-release-check.md` and are not covered by unit tests.                                                                                                                                                                                                   |
| Front door (`deploy/instabox/frontdoor`) | Run `npm test` and `npm run package` inside `deploy/instabox/frontdoor` after building `web` and `site` (see [deploy/instabox/frontdoor/README.md](deploy/instabox/frontdoor/README.md)).                                                                                                                                                                                                                         |

### Root commands, accurately

- `pnpm lint` runs ESLint for `scripts` and Turborepo lint tasks.
- `pnpm fmt:check` checks Prettier formatting; `pnpm fmt` writes it.
- `pnpm check-types` runs Turborepo type-check tasks (Rust `cargo check` for `api` and `desktop`,
  TypeScript and Astro checks elsewhere).
- `pnpm check` runs `lint`, `fmt:check`, `check-types`, `pnpm --filter api run check`,
  `check-clients`, `check-secrets` and `tree:check`. It does not run tests or builds.
- `pnpm check-clients` verifies the portal only calls `/v1/...` paths the Rust API serves.
- `pnpm check-secrets` scans tracked files for likely secrets.
- `pnpm check-design`, `pnpm check-boundaries` and `pnpm check-vocabulary` guard design tokens,
  package boundaries and public copy.
- `pnpm test` runs Turborepo tests (`vitest`, Rust nextest/doc tests and the mobile node tests).
- `pnpm build` runs Turborepo builds; `pnpm verify` runs `check`, then `test`, then `build`.
- `pnpm tree` regenerates `tree.md`; `pnpm tree:check` verifies it is current.
- `pnpm --filter api run check` runs the test-registry check, `cargo fmt --check`,
  `cargo clippy -- -D warnings` and `cargo doc` with warnings denied.
- `pnpm --filter site run dev` serves the public site on port 3001. `pnpm --filter site run build`
  needs no database.
- `pnpm dev` starts the portal, API and sign-in host; `pnpm dev:api` runs only the backend pair and
  `pnpm dev:web` only Vite. `pnpm dev:site` runs the public site.

## Pull requests

- Keep changes focused and consistent with the surrounding code. Do not mix unrelated refactors or
  formatting churn into a fix.
- Match project conventions: plain CSS with `--t-*` tokens in the portal, shared components and
  utilities from `@repo/ui` and `packages/i18n`, SQLx migrations for schema changes, and regenerated
  OpenAPI (`pnpm --filter api run openapi`) when HTTP routes change.
- Add or update tests for behaviour you change.
- Update documentation when you change commands, configuration, routes, stack versions or the
  public site's factual claims.
- Use a changeset (`pnpm changeset`) when a change belongs in a package release note.
- Fill in the pull request template: what changes for the reader or contributor, what you verified,
  what you could not verify, and confirmation that examples and images use fictional records with
  no secrets.

## Commits and licensing

- Write clear commit messages that say what changed and why. Maintainers may squash or rebase when
  merging.
- By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).
- Only submit material you have the right to contribute. Third-party code, images, fonts, icons
  and data need their source, version and license recorded in
  [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) or the relevant `docs/licenses/` file.
- Do not commit real student, family or staff records, account details, private school documents
  or someone else's personal information.
