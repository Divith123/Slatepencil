# Instabox deployment

Production runs the **same** Docker Compose stack on three Instabox machines, with Aiven PostgreSQL
and (optionally) Aiven Valkey behind them. Two Cloudflare Pages projects are the public front door:

- `slatepencil-frontdoor` serves the built web portal at `https://slatepencil.byonedot.in`,
  proxies only `/api/*`, `/v1/*`, `/ims/*`, `/health` and `/ready` to a machine (rotating every 90
  minutes), and moves on when a machine is paused or in its free-plan cooldown.
- `slatepencil-site` serves the static public site at `https://www.slatepencil.byonedot.in`
  straight from Cloudflare's edge.

```
friends -> www.slatepencil.byonedot.in  -> Cloudflare Pages (slatepencil-site)   -> static site
friends -> slatepencil.byonedot.in      -> Cloudflare Pages (slatepencil-frontdoor)
                                              | static portal files
                                              | /api/* /v1/* /ims/* /health /ready
                                              v
                              one of three Instabox machines
                                              -> Caddy :3000 (portal + /api proxy) -> Rust API :4100
                                              -> Caddy :3001 (site build)
                                              -> API :4100 -> Aiven PostgreSQL (:5432 TLS)
```

No machine holds production data. Stopping or rebuilding any one of them loses nothing, and the
other two keep serving.

## Layout

```
deploy/instabox/
  compose.yaml      the whole stack: api, auth, worker, maintenance, web
  deploy.sh         builds, migrates, starts, health-checks and rolls back
  env.example       the one env file every machine reads
  backend/          Dockerfile for the Rust binaries and the sign-in host
  frontend/         Dockerfile for the web image and the Caddyfile
  frontdoor/        Cloudflare Pages worker, proxy, headers and packaging script
  shared/           launch.sh, maintenance.sh, install-timers.sh and the systemd units
```

Each machine keeps its secrets and state under `/data/slatepencil/`:

- `env` (mode 600): see `env.example`; the same values on all three; never in git.
- `aiven-ca.pem`: the Aiven project CA, mounted into the containers.
- `maintenance`: a marker on the one machine that runs the hourly maintenance sweep.
- `deploy/`: the last deployed commit, the last failed commit, the image tag, the deploy log, and
  `public` with the machine's published app and site URLs.

## Deploying

The `slate-deploy.timer` runs `launch.sh` every minute. It brings `/data/workspace/slatepencil` to
`origin/main`, then runs `deploy.sh`. That script builds the commit-tagged images, applies
migrations when the migrations changed, starts the containers and health-checks the API, the
sign-in host and the Caddy ports. A failure restores the previous image (or the old systemd
services on the first Docker deploy). A commit that failed is not retried until a newer one
arrives, or until `--force`. After a successful deploy the build cache is pruned to 5 GB, so the
20 GB data disk does not fill up.

By hand, on any machine:

```sh
bash /data/slatepencil/launch.sh --force
```

The first deploy on a machine stops the old systemd services and the old Caddy container, then
leaves them installed but disabled as an emergency fallback. The deploy log is
`/data/slatepencil/deploy/deploy.log`.

The machine with `/data/slatepencil/maintenance` also carries `slate-maintenance.timer`. Every hour
it runs `maintenance.sh`, which starts one `maintenance` container with
`SLATEPENCIL_MAINTENANCE_ONCE=true`, lets it sweep retention and webhook deliveries, and removes it.
`install-timers.sh` installs the timer where the marker is and removes it elsewhere. A deploy pauses
the timer while migrations run, then starts it again.

## The stack

`compose.yaml` runs everything with the host network:

- `api` binds `127.0.0.1:4100`, and reaches the sign-in host through a Unix socket in a shared
  volume.
- `auth` speaks only on that socket and connects to Aiven Postgres and, if enabled, Aiven Valkey.
- `worker` and `maintenance` use the owner database role.
- `web` is Caddy: the portal on 3000, the public site build on 3001. On 3000 it forwards `/v1`,
  `/ims`, `/api`, `/health` and `/ready` to the local API, so the browser sees one origin and the
  session cookie never crosses one. In production the public site is served by the Cloudflare Pages
  `slatepencil-site` project, and the portal shell by `slatepencil-frontdoor`; the worker proxies
  only the API paths and health probes to the machines.

The API and sign-in host use small Aiven pools (2 and 1; the worker 2). A sweep of the retention
and webhook tasks runs every hour on the one machine chosen by the marker file
`/data/slatepencil/maintenance`; it is a one-off container, so its two connections are free between
runs. API 2 + sign-in 1 + worker 2 on each of the three machines is 15, leaving room for the
sweep's 2 and a migration's 2 under Aiven's 20 (17 usable after the superuser reserve). Keep the
sum across all three machines at or below 15 before those short runs.

The API and sign-in host trust only `127.0.0.1` as a proxy: Caddy is the only thing in front of
them. `X-Slate-Host`, set by the front door and honoured by Caddy, carries the address the browser
used, so the API's same-origin check and the sign-in host's links use the public host rather than a
machine's Instabox address.

## Ports and the front door

`deploy.sh` publishes port 3000 and 3001 on the platform and writes their addresses to
`/data/slatepencil/deploy/public`. The Cloudflare Pages worker in `frontdoor/` forwards API traffic
to the published `*.instabox.tech` URLs; if Instabox recreates a machine under a new id, update the
`appOrigins` in `frontdoor/pages/_worker.js` and redeploy the app project. See
`frontdoor/README.md` for the build, package and deploy commands.

## First-time setup

1. Install Docker Engine and the Compose plugin on all three machines.
2. Create `/data/slatepencil/env` from `env.example` (mode 600) with the same values everywhere,
   and copy the Aiven CA to `/data/slatepencil/aiven-ca.pem`.
3. Run `bash deploy/instabox/shared/install-timers.sh` on each machine.
4. Run the deploy command above on each machine once, then deploy the front door as described in
   `frontdoor/README.md` and attach the domains to the two Pages projects.

## Aiven

The database was restored from the data machine's PostgreSQL before its containers were removed.
Migrations run as `slate_owner`; the API and sign-in host use `slate_app`. If the data machine is
ever needed again, its dump is under `/data/slatepencil-data/backup/`; do not delete
`/data/slatepencil/pgdata` until a restore has been tested.
