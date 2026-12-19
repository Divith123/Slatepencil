# site

The public Slatepencil page at `https://www.slatepencil.byonedot.in`: one static Astro 7 letter page with no client-side JavaScript and no React.

```sh
pnpm --filter site run dev        # port 3001
pnpm --filter site run build      # static dist/ with sitemap-index.xml
pnpm --filter site run check-types
```

- `src/pages/index.astro` renders the founder letter, one attendance register figure
  (`public/product/attendance.png`, with a WebP source) and the public calls to action.
- `src/layouts/Base.astro` holds the page title, description, canonical URL, Open Graph/Twitter metadata and the skip link; `src/pages/404.astro` is the only other page.
- The header puts the Slatepencil brand on the left and **View on GitHub** plus a quieter **Sign in** link on the right. **Sign in** and the 404 action point at `PUBLIC_APP_URL` (`/login`); **Explore the source code** points at the GitHub repository and **Contribute to Slatepencil** opens the public issue chooser.
- The letter and its image caption use only fictional data. Keep the caption, alt text and the issue-form warning when recapturing or editing the figure.
- The page sets no cookies and runs no analytics. The footer links License (MIT), Contributing and Security and states the privacy facts for the page.
- `PUBLIC_SITE_URL` names where the site lives (production fallback `https://www.slatepencil.byonedot.in`); `PUBLIC_APP_URL` names the portal origin (production fallback `https://slatepencil.byonedot.in`). Local development falls back to `http://localhost:3001` and `http://localhost:3000`.
- `public/robots.txt`, `public/llms.txt` and `public/llms-full.txt` describe the page for search and answer engines. `public/brand/og.png` is the 1200×630 social card.
- The site is hosted in its own Cloudflare Pages project (`slatepencil-site`); the app is served by `slatepencil-frontdoor` at the apex domain. `docs/status.md` and the repository README describe the wider project.
