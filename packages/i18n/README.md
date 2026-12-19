# @repo/i18n

Shared locale resolution and message catalog helpers for Slatepencil clients. It is a small
TypeScript package consumed as source by the web portal and mobile app.

## Exports

- `SOURCE_LOCALE` — `"en-IN"`, the fallback locale.
- `resolveLocale(preferred)` — returns the first BCP 47 tag in `preferred` that `Intl` recognises,
  otherwise `SOURCE_LOCALE`. Invalid tags are skipped.
- `intlConfig(preferences)` — resolves a locale and returns `{ locale, defaultLocale, messages }`.
  The only bundled catalog today is `src/locales/en.json`; add new locales to the map in
  `src/config.ts`.

## Commands

Run from this directory or with `--filter @repo/i18n`:

```sh
pnpm run test        # vitest run (locale resolution tests)
pnpm run check-types # tsc --noEmit
pnpm run lint        # eslint . --max-warnings 0
```

## Files

```
src/index.ts       public exports
src/locale.ts      resolveLocale and SOURCE_LOCALE
src/config.ts      intlConfig and catalog map
src/locales/en.json English messages
src/locale.test.ts tests
```
