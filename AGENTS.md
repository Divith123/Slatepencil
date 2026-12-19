# AGENTS.md

Follow these rules for every task in this repository.

- [`blame-the-intern`](.agents/skills/blame-the-intern/SKILL.md). Read it before any task that reads, writes, changes, reviews, or plans code. When a step points to a file in its `references/` folder, read that file in full.
- [`modern-web-guidance`](.agents/skills/modern-web-guidance/SKILL.md). Read and follow it before any web UI, CSS, or client-side JavaScript work.
- [`DESIGN.md`](DESIGN.md). Read it before any UI work on any platform. Follow its colors, type scale, spacing, shapes, and components.

Use pnpm for workspace scripts. See [the architecture guide](docs/architecture.md) for stack and repository conventions.

Use plain CSS for web styling. Reuse shared components and reference the `--t-*` design tokens. See [the styling guide](docs/design/css.md).

Keep shared locale resolution and ICU catalogs in `packages/i18n`. Web reads browser preferences and mobile reads Expo preferences. English is the source locale.

The backend in `apps/api` uses Rust, Axum, and SQLx with PostgreSQL. For HTTP contract changes, regenerate `apps/api/services/api/openapi.json` with `pnpm --filter api run openapi` and run `pnpm check-clients` against the portal's HTTP client.

Add schema changes as new SQLx migrations in `apps/api/crates/persistence/migrations/`. From `apps/api`, apply them with `cargo run --locked -p api --bin migrate` using a table-owner `DATABASE_URL`. Get the user's approval before applying migrations to shared data.
