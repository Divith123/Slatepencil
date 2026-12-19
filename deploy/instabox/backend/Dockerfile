# syntax=docker/dockerfile:1
# The backend image: the Rust services and the Better Auth host, built from the same commit.
FROM rust:1.100.0-bookworm AS rust-build
WORKDIR /build/api
ENV CARGO_TERM_COLOR=never
COPY apps/api/Cargo.toml apps/api/Cargo.lock ./
COPY apps/api/crates ./crates
COPY apps/api/services ./services
RUN cargo build --locked --profile deploy -p api -p worker -p maintenance --bins

FROM node:26.13.1-bookworm-slim AS auth-build
WORKDIR /build
ENV CI=1
RUN npm install --global pnpm@12.23.0
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml .npmrc ./
COPY patches ./patches
COPY apps/api/auth/package.json ./apps/api/auth/package.json
COPY packages/ui/package.json ./packages/ui/package.json
COPY packages/typescript-config ./packages/typescript-config
RUN pnpm --filter 'auth-host...' install --frozen-lockfile
COPY apps/api/auth ./apps/api/auth
COPY apps/api/crates/domain-core/src/password-policy.json ./apps/api/crates/domain-core/src/
RUN pnpm --filter auth-host run build \
    && pnpm --filter auth-host --prod deploy /out/auth

FROM debian:bookworm-slim AS backend
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && install -d -o 1000 -g 1000 /run/slatepencil/socket
COPY --from=rust-build /build/api/target/deploy/api /build/api/target/deploy/migrate \
    /build/api/target/deploy/worker /build/api/target/deploy/maintenance /usr/local/bin/
USER 1000:1000
CMD ["api"]

FROM node:26.13.1-bookworm-slim AS auth
RUN install -d -o 1000 -g 1000 /run/slatepencil/socket
WORKDIR /app/apps/api/auth
COPY --from=auth-build /out/auth/node_modules ./node_modules
COPY --from=auth-build /build/apps/api/auth/package.json ./package.json
COPY --from=auth-build /build/apps/api/auth/dist ./dist
COPY --from=auth-build /build/apps/api/auth/certs ./certs
COPY --from=auth-build /build/apps/api/crates/domain-core/src/password-policy.json \
    /app/apps/api/crates/domain-core/src/
USER 1000:1000
CMD ["sh", "-c", "rm -f -- \"$SLATEPENCIL_AUTH_SOCKET\" && exec node dist/main.js"]
