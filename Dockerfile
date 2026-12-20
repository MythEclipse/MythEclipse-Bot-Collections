# Production is a Rust release binary shipped to the VPS as a plain systemd
# service (deploy/booster-role.service + deploy/dcbot-web.service, installed by
# scripts/deploy-direct.sh). This image is a working container build kept as a
# fallback, so it stays correct rather than stale.
#
# The image runs the bot by default (`migrate --force` then `discord:gateway`,
# the same sequence the units run). Pass `serve` to run the HTTP + Inertia
# dashboard instead — see the CMD comment at the bottom.
#
# Run `migrate` before the service starts: the binary selects on columns the
# migrations introduce. The launcher below sets APP_BASE_PATH, because the
# framework resolves public/, resources/ and storage/ against it and a container
# must set it explicitly.

# ─── Build ────────────────────────────────────────────────────────────────────
FROM rust:1-bookworm AS builder

WORKDIR /usr/src/app

# Manifests first: this layer is cached until a lockfile changes, so a source edit
# does not re-resolve the dependency tree.
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY database ./database

# `--locked` refuses to update Cargo.lock, so the binary is built from exactly the
# dependency versions that were committed and tested.
RUN cargo build --release --locked

# ─── Dashboard ────────────────────────────────────────────────────────────────
FROM node:24-bookworm-slim AS web

WORKDIR /usr/src/app

# `ci` rather than `install`: it refuses to update the lockfile.
COPY package.json package-lock.json ./
RUN npm ci

COPY public ./public
COPY resources ./resources
COPY vite.config.ts tsconfig.json ./
RUN npm run build

# ─── Runtime ──────────────────────────────────────────────────────────────────
FROM debian:bookworm-slim AS runner

# `ca-certificates` is required, not cosmetic: the binary talks to discord.com
# over TLS, and without a trust store every outbound request fails.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /opt/booster-role

COPY --from=builder /usr/src/app/target/release/booster-role ./booster-role
COPY --from=builder /usr/src/app/database ./database
# The built assets go to public/, which is where the framework looks.
COPY --from=web /usr/src/app/public ./public
COPY --from=web /usr/src/app/resources ./resources

# The launcher sets APP_BASE_PATH because nothing else will: the framework
# resolves public/, resources/ and storage/ against it.
RUN printf '%s\n' \
    '#!/bin/sh' \
    'set -eu' \
    'export APP_BASE_PATH="${APP_BASE_PATH:-/opt/booster-role}"' \
    'exec /opt/booster-role/booster-role "$@"' \
    > /opt/booster-role/bin-booster-role \
    && chmod +x /opt/booster-role/bin-booster-role \
    && mkdir -p /opt/booster-role/storage/framework/{cache,sessions,views} \
    && useradd --system --home /var/lib/booster-role --shell /usr/sbin/nologin booster-role \
    && chown -R booster-role:booster-role /opt/booster-role /var/lib/booster-role

USER booster-role
WORKDIR /var/lib/booster-role

# Run the bot. The dashboard listens on PORT (default 4025) when started with
# `serve` instead: `docker run ... <image> serve`.
CMD ["sh", "-c", "/opt/booster-role/booster-role migrate --force && exec /opt/booster-role/booster-role discord:gateway"]
ENTRYPOINT ["/opt/booster-role/bin-booster-role"]
