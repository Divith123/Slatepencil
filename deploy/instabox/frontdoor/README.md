# Slatepencil front door

`https://slatepencil.byonedot.in` and `https://www.slatepencil.byonedot.in` are served by two
Cloudflare Pages projects. The app's static bundle and the public site come from Cloudflare's edge;
only API calls and health probes go to one of the three Instabox machines.

Instabox does not host custom domains: its edge routes by the `Host` header, so a CNAME straight to a
machine URL returns 404. The Pages projects terminate TLS for our names and forward API traffic to
the published `instabox.tech` URLs. See <https://instabox.sh/docs/access/custom-domains>.

## Live

- App project: `slatepencil-frontdoor` (Cloudflare account `Ninja`), preview
  `https://slatepencil-frontdoor.pages.dev`
- Site project: `slatepencil-site`, preview `https://slatepencil-site.pages.dev`
- Apex and API: `https://slatepencil.byonedot.in`
- Public site: `https://www.slatepencil.byonedot.in`
- DNS: CNAMEs at Vercel DNS (`byonedot.in`) point the apex at
  `slatepencil-frontdoor.pages.dev` and `www` at `slatepencil-site.pages.dev`.
- The machine URLs live in `pages/_worker.js`; they stay the same across pause/resume. If Instabox
  recreates a machine under a new id, update them and redeploy.

## How it routes

- The app project contains the built `apps/web/dist` files, `_worker.js`, and the shared `proxy.js`.
  `env.ASSETS` serves every static file; the worker serves the SPA shell for HTML navigation to
  routes such as `/login`, and returns the real 404 for missing files and hashed assets so a broken
  build or crawler miss is visible instead of being masked. Only extensionless paths fall back to
  `/index.html`.
- The app is private to its users, not a search result: `apps/web/public/robots.txt` disallows
  crawling, `apps/web/index.html` has a `noindex` meta tag, and `pages/_headers` plus the worker
  fallback send `X-Robots-Tag: noindex, nofollow` on app responses. The public site is the only
  indexable surface.
- Only `/api/*`, `/v1/*`, `/ims/*`, `/health`, and `/ready` are proxied. `proxy.js` picks a machine by
  a 90-minute rotation, retries the next machine on 409/502/503 or a network failure, and returns a
  "starting" page when all three are unavailable.
- The site project contains the built `apps/site/dist` files and no function: the page, `robots.txt`, `llms.txt`, `llms-full.txt`, `sitemap-index.xml` and `og.png`. Pages
  serves it directly, so a first visit does not cross the Pacific for every image.
- The worker passes the public host in `X-Slate-Host` and `X-Forwarded-Host`, so Caddy and the API
  see the address the browser used.
- `fetch` decodes the origin's body, so `content-encoding` and `content-length` are dropped before
  the response is returned. Cloudflare compresses for the browser. Forwarding the origin's encoding
  made the page blank.
- `_headers` carries the CSP and the security headers the Caddy front end used to add, immutable
  caching for hashed assets, and `X-Robots-Tag` for the app. The site's `_headers` caches the
  static files ( `/_astro/*`, `/brand/*`, sitemap, robots and llms text).

## Build and deploy

Build the app and site with the production public addresses, assemble both output directories, then
deploy each project. `scripts/load-public-env.mjs` keeps exported values over a developer's local
`.env`; the explicit empty `VITE_WORKSPACE_DOMAIN` keeps a local `localhost` workspace domain out
of the production bundle (set a real workspace domain only if that deployment actually serves
workspace subdomains):

```sh
PUBLIC_SITE_URL=https://www.slatepencil.byonedot.in \
PUBLIC_APP_URL=https://slatepencil.byonedot.in \
VITE_WORKSPACE_DOMAIN= \
pnpm exec turbo run build --filter=web --filter=site --force
cd deploy/instabox/frontdoor
npm test
npm run package
wrangler pages deploy dist/app --project-name slatepencil-frontdoor --branch main
wrangler pages deploy dist/site --project-name slatepencil-site --branch main
```

`npm test` runs the proxy tests and the Pages worker tests. `npm run package` copies `apps/web/dist`
and `apps/site/dist` into `dist/app` and `dist/site`, adds the worker, proxy, and header files, and
rewrites the worker's import for the deployment directory. The `dist` directory is ignored by git.

The first deploy of a new Pages project needs the project to exist. Create it with the Cloudflare API
(or `wrangler pages project create --force` on the older Pages path), then attach the custom domain
and create the CNAME at Vercel DNS:

```sh
# once, with a Cloudflare API token:
curl -X POST "https://api.cloudflare.com/client/v4/accounts/$CLOUDFLARE_ACCOUNT_ID/pages/projects/slatepencil-site/domains" \
  -H "Authorization: Bearer $CLOUDFLARE_API_TOKEN" -H "Content-Type: application/json" \
  -d '{"name":"www.slatepencil.byonedot.in"}'

# then at Vercel DNS:
vercel dns add byonedot.in www.slatepencil CNAME slatepencil-site.pages.dev
```

Cloudflare issues the certificate for the name (the zone's CAA already allows `pki.goog`).

## CI/CD

The machines still self-deploy from `origin/main` through `slate-deploy.timer`. Pages needs a
separate publish because it serves the static build, not the machines' `/srv/web`.

`pages.workflow.yml` is the ready-made GitHub Actions job: it builds the app and site, runs the front
door tests, packages both directories, and deploys the two Pages projects on a push to `main`. It is
not in `.github/workflows` because the repository secrets `CLOUDFLARE_API_TOKEN` and
`CLOUDFLARE_ACCOUNT_ID` are not configured. The `.github/workflows/ci.yml` fast-check workflow is
also currently blocked from starting by a GitHub billing lock on the account (see
`docs/status.md`); resolve that before relying on hosted runs. Once the secrets exist, move the file
to `.github/workflows/pages.yml` and add the secrets.

Until then, run the build and deploy commands above by hand after a frontend or site change so Pages
and the machines stay on the same build.

## Notes

- Cloudflare Pages Functions allow a much larger request body than the old Vercel Hobby 4 MB limit;
  the proxy accepts up to 20 MB, which covers the 16 MB bulk import.
- The old Vercel project is retired and no longer has the custom domains. The `byonedot.in` DNS zone
  stays on Vercel because it also carries the mail records.
