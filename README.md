# Slatepencil

Open-source school management software for admissions, attendance, timetables and fees.

[Why I built it](https://www.slatepencil.byonedot.in/) · [Local setup](docs/getting-started.md) · [Contribute](CONTRIBUTING.md) · [License](LICENSE)

![Class registers with counts for students present, absent, late and on leave](docs/images/attendance.png)

_A sample attendance register in Slatepencil. All names and records are fictional._

Slatepencil began as my independent project to explore a better way to build educational
management software. I'm opening the code so developers can learn from it, educators can improve
it and institutions can adapt it to their needs. — Divith Selvam

## Where things stand

This is an early public release for evaluation and contribution. Use fictional records for
testing. Review the deployment and privacy requirements of your institution before considering
real data.

- The web portal and Rust API are the main development targets.
- The Expo mobile app has real sign-in, SQLCipher-encrypted local storage, an outbox and sync, and
  working Today and Me screens. Browse, Approvals and Insights are placeholder screens.
- The [status page](docs/status.md) separates demonstrated workflows from source-present areas
  and future plans. The wider [module backlog](docs/product/ROADMAP.md) is not a delivery promise.

## Preview the public website

Use Git, Node.js 26.13.1 (`.node-version`; the workspace accepts Node `>=24.22.3 <25` or
`>=26.13.1 <27`) and pnpm 12.23.0. From a terminal, run

```sh
git clone https://github.com/Divith123/Slatepencil.git
cd Slatepencil
pnpm install --frozen-lockfile
pnpm --filter site dev
```

Open <http://localhost:3001>. You should see the project story and an example register. This starts
the public website only; it needs no database or portal account. `pnpm-workspace.yaml` pins
`minimumReleaseAge: 4320`, so pnpm only installs package versions published at least three days
earlier than the install date.

To work on the school portal, follow the [local setup guide](docs/getting-started.md). It covers
the Rust toolchain, PostgreSQL 18 with local TLS certificates, migrations, fictional records and
the tested commands.

## Find your way around

| Folder                                                   | What lives here                                                             |
| -------------------------------------------------------- | --------------------------------------------------------------------------- |
| [apps/web](apps/web)                                     | React 19 + Vite portal with TanStack Router and Query                       |
| [apps/api](apps/api)                                     | Rust API workspace (Axum, SQLx, PostgreSQL), migrations and contract checks |
| [apps/api/auth](apps/api/auth)                           | Node sign-in host running Better Auth on the same database                  |
| [apps/site](apps/site)                                   | Static Astro 7 public website                                               |
| [apps/mobile](apps/mobile)                               | Expo / React Native app with encrypted local storage                        |
| [apps/desktop](apps/desktop)                             | Tauri 2 desktop shell for the portal                                        |
| [packages/ui](packages/ui)                               | Design tokens, native CSS, Base UI components and icons                     |
| [packages/i18n](packages/i18n)                           | Shared locale resolution and ICU message catalogs                           |
| [packages/typescript-config](packages/typescript-config) | Shared TypeScript configuration                                             |

See [how the project fits together](docs/architecture.md), the [styling guide](docs/design/css.md)
and the [design guide](DESIGN.md). `tree.md` is a generated file listing; refresh it with
`pnpm tree` and check it with `pnpm tree:check`.

## Help with one school day

**Teachers and office staff** — [Tell us about one task](https://github.com/Divith123/Slatepencil/issues/new/choose)
you have to do twice. Use made-up examples only: public issues are visible to everyone, so do not
include student, staff or institutional records, account details or documents.

**Developers and writers** — Try the setup guide, improve a confusing label or pick a
[first issue](https://github.com/Divith123/Slatepencil/labels/good%20first%20issue). Read the
[contribution guide](CONTRIBUTING.md) before starting a larger change, and run the checks for the
area you touched.

I maintain Slatepencil in the time I have alongside my career. Reviews may take time. I cannot
promise a response date or a release schedule. If you need a change sooner, the license lets you
maintain your own fork.

## Responsible participation

Follow the [code of conduct](CODE_OF_CONDUCT.md). Use the
[private security reporting instructions](SECURITY.md) for sensitive concerns. Keep real student,
family and staff data out of issues, pull requests and demos. For general questions and support
boundaries, see [SUPPORT.md](SUPPORT.md); for who decides and merges, see
[MAINTAINERS.md](MAINTAINERS.md).

## License

Slatepencil is released under the [MIT License](LICENSE), Copyright (c) 2024-present Byonedot.
Commercial use is allowed. Third-party assets, fonts, icons, data and skills keep their own terms,
listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
