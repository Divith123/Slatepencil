# syntax=docker/dockerfile:1
# The web and site image: one Caddy container serves the portal on 3000 and the public site on 3001.
FROM node:26.13.1-bookworm-slim AS build
WORKDIR /src
ENV CI=1 NODE_ENV=production TURBO_TELEMETRY_DISABLED=1 DO_NOT_TRACK=1
RUN npm install --global pnpm@12.23.0

# Manifests first, so a source-only change reuses the dependency layer.
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml .npmrc ./
COPY patches ./patches
COPY apps/desktop/package.json ./apps/desktop/package.json
COPY apps/mobile/package.json ./apps/mobile/package.json
COPY apps/site/package.json ./apps/site/package.json
COPY apps/web/package.json ./apps/web/package.json
COPY apps/api/auth/package.json ./apps/api/auth/package.json
COPY packages/i18n/package.json ./packages/i18n/package.json
COPY packages/ui/package.json ./packages/ui/package.json
COPY packages/typescript-config ./packages/typescript-config
RUN pnpm install --frozen-lockfile --filter . --filter web... --filter site...

COPY . .

ARG PUBLIC_SITE_URL=""
ARG PUBLIC_APP_URL=""
ARG VITE_WORKSPACE_DOMAIN=""
ARG VITE_DOCS_URL=""
ARG VITE_SUPPORT_EMAIL=""
ARG VITE_UPGRADE_URL=""
ENV PUBLIC_SITE_URL=$PUBLIC_SITE_URL \
    PUBLIC_APP_URL=$PUBLIC_APP_URL \
    VITE_WORKSPACE_DOMAIN=$VITE_WORKSPACE_DOMAIN \
    VITE_DOCS_URL=$VITE_DOCS_URL \
    VITE_SUPPORT_EMAIL=$VITE_SUPPORT_EMAIL \
    VITE_UPGRADE_URL=$VITE_UPGRADE_URL

RUN pnpm exec turbo run build --filter=web --filter=site

FROM caddy:2
COPY --from=build /src/apps/web/dist /srv/web
COPY --from=build /src/apps/site/dist /srv/site
COPY deploy/instabox/frontend/Caddyfile /etc/caddy/Caddyfile
