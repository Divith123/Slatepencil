# web

The Slatepencil portal that staff and guardians sign in to: a React 19 single-page app on Vite 8 with TanStack Router (file routes) and TanStack Query, styled with `@repo/ui`.

```sh
pnpm dev                         # portal on 3000, with the API and sign-in handler
pnpm --filter web run dev         # Vite only, when the Rust API is already running
pnpm --filter web run build      # reference data, route tree, typecheck, vite build -> dist/
pnpm --filter web run test       # Vitest
pnpm --filter web run test:e2e   # Playwright with axe. Set SLATEPENCIL_E2E_URL to use an existing portal.
```

- Routes live in `src/routes`. `page.tsx` is an index route and `layout.tsx` a layout (`tsr.config.json`); folders named `_components` and `_lib`, and files named `error`, `loading`, `not-found`, `*.test.*`, are not routes. `_workspace`, `_auth`, `_shell` are pathless layouts. `pnpm --filter web run routes` regenerates `src/routeTree.gen.ts`.
- A screen's `loader` runs the awaits, permission checks and redirects (`@/lib/nav`'s `redirect` and `notFound`); `src/lib/route/page.tsx` draws what the screen's body returns. Server reads go through `readFromApi` (`src/lib/api/read.ts`), which is TanStack Query's cache; `router.refresh()` clears it and reloads.
- API addresses are `/v1/...`. `pnpm check-clients` lists any the Rust API does not serve. The portal's HTTP client is in `src/lib/api`. Its domain display and form helpers live in `src/lib/domain`.
- The Rust API serves the embedded country, currency and postal catalogues. Refresh the licensed source snapshot explicitly with `pnpm --filter api reference:update`.
- In production Cloudflare Pages (`slatepencil-frontdoor`) serves `dist/` at the apex domain and
  proxies `/api/*`, `/v1/*`, `/ims/*`, `/health` and `/ready` to the Rust API, so the portal and API
  share one origin. The Instabox machines can also serve `dist/` through Caddy with the security
  headers and cross-site write defence in `apps/api/services/api/src/web`.
