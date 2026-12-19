# Slatepencil mobile

Expo SDK 58 / React Native 0.88 app for iOS and Android, in `apps/mobile`.

## What is real and what is not

- **Real:** sign-in through Better Auth's Expo client; a session gate that refuses to show school
  data when secure storage is unavailable; an expo-sqlite database built with SQLCipher
  (`useSQLCipher: true`, and the app throws `EncryptionUnavailableError` unless `PRAGMA
cipher_version` succeeds); an encrypted cache, outbox and sync engine (`src/data/`,
  `src/data/sync/`, `src/navigation/tabs.ts`); a working **Today** screen (task buckets, fee and
  register glance cards, upcoming deadlines from sync) and **Me** screen (profile, institution,
  sync status, pending/uncertain/rejected operations, location capability, sign out).
- **Placeholders:** **Browse**, **Approvals** and **Insights** are `Unavailable` screens
  (`src/app/browse.tsx`, `approvals.tsx`, `insights.tsx`). They are not working modules.
- **Not verified:** the signed-device SQLCipher release checklist in
  [docs/sqlcipher-release-check.md](docs/sqlcipher-release-check.md) has **NOT** been run. The
  Vitest suite uses a fake database; it is not evidence of encryption. No signed iOS or Android
  release build is claimed.

The outbox policy in `src/data/policy.ts` allows offline intents only for attendance marking,
notice acknowledgement, homework drafts, applicant checklists, leave drafts and gate evidence, and
never queues money, payroll, refunds, published grades, scholarships, safeguarding or medical
records. Cached views are `attendance.roster`, `notices` and `guardian.children`. The server
re-checks everything on replay.

## Run in development

Slatepencil uses SQLCipher in the native binary, so **Expo Go is not supported**. You need a
native development build from `pnpm --filter mobile ios` (Xcode) or `pnpm --filter mobile android`
(Android Studio). Those toolchains were not exercised for this release check.

Set the local API target in the root `.env`:

```dotenv
EXPO_PUBLIC_API_URL=http://127.0.0.1:4100
```

From the repository root, after following [docs/getting-started.md](../../docs/getting-started.md):

```sh
pnpm dev:mobile
```

This starts Expo and the local API/sign-in host together with `SLATEPENCIL_DEV_API_ONLY=1`. If the
backend is already running, use `pnpm --filter mobile dev` (or `start`). Open the Expo URL with the
Slatepencil development build. In development the app talks to the Metro server's address, and
Metro proxies `/ready`, `/v1/*`, `/api/auth/*` and `/reference/*` from the device to
`EXPO_PUBLIC_API_URL` on the computer. On a physical device, use the same network as the computer
and check the connection by opening `http://<expo-host>:8081/ready`.

Release builds require `EXPO_PUBLIC_API_URL` to be an HTTPS origin as seen from the device; plain
HTTP is rejected outside development.

## Screens and files

```
src/app/index.tsx       Today: task buckets, glance cards, deadlines (uses sync data)
src/app/me.tsx          Me: account, sync status, pending operations, sign out
src/app/browse.tsx      Unavailable placeholder
src/app/approvals.tsx   Unavailable placeholder
src/app/insights.tsx    Unavailable placeholder
src/app/_layout.tsx     session/encryption gate, fonts, providers and tab bar
src/data/               policy, SQLCipher database, outbox, sync engine, attachments
src/session/            Better Auth client and session provider
src/theme/              generated palette, spacing, type scale, fonts
src/icons/generated.ts  Remix Icon components generated from the remixicon dev dependency
app.json                Expo config, permissions (camera, location, notifications, Face ID)
```

`app.json` declares camera (QR checks for gate and library), when-in-use location (institution
check-in; no background location), notifications and Face ID for sensitive screens. Those
permission flows have not been device-verified for this release.

## Commands

```sh
pnpm --filter mobile run test         # vitest run + node --test tooling/dev-api-proxy.test.cjs
pnpm --filter mobile run check-types  # tsc --noEmit
pnpm --filter mobile run lint         # eslint
pnpm --filter mobile run icons        # regenerate Remix Icon components
pnpm --filter mobile run icons:check  # verify generated icons are current
pnpm --filter mobile run palette      # regenerate theme palette from design tokens
pnpm --filter mobile run palette:check
```

Icons are generated from Remix Icon; see [docs/licenses/remix-icon-license.txt](../../docs/licenses/remix-icon-license.txt)
and [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md) for the license text and provenance.
