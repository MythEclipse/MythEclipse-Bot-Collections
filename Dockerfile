# syntax=docker/dockerfile:1
# Single-stage runtime image for the prebuilt static musl `booster-role`
# binary produced by .github/workflows/release.yml. The build context is
# staged by that workflow as:
#
#   Dockerfile
#   amd64/booster-role    (x86_64-unknown-linux-musl)
#   arm64/booster-role    (aarch64-unknown-linux-musl)
#   public/               (static assets + Vite build)
#   resources/views/      (Inertia root view)
#   database/migrations/  (migrations for `migrate --force`)
#
# buildx sets TARGETARCH per platform (amd64 / arm64), so the same Dockerfile
# produces both linux/amd64 and linux/arm64 images from native musl binaries,
# with no Rust or Node toolchain inside Docker.
ARG APP_VERSION=unknown

FROM alpine:3.21 AS runtime
ARG APP_VERSION
ARG TARGETARCH

LABEL org.opencontainers.image.title="booster-role" \
      org.opencontainers.image.version="${APP_VERSION}"

# ca-certificates is required: the bot talks to discord.com over TLS.
# alpine's busybox provides adduser/addgroup and wget (used by HEALTHCHECK).
RUN apk add --no-cache ca-certificates \
    && addgroup -S booster-role \
    && adduser -S -G booster-role -h /opt/booster-role -s /sbin/nologin booster-role \
    && mkdir -p /opt/booster-role/storage/framework/cache \
               /opt/booster-role/storage/framework/sessions \
               /opt/booster-role/storage/framework/views \
               /var/lib/booster-role

WORKDIR /opt/booster-role

COPY ${TARGETARCH}/booster-role /opt/booster-role/booster-role
COPY public /opt/booster-role/public
COPY resources/views /opt/booster-role/resources/views
COPY database/migrations /opt/booster-role/database/migrations

RUN chmod 0755 /opt/booster-role/booster-role \
    && chown -R booster-role:booster-role /opt/booster-role /var/lib/booster-role

# APP_BASE_PATH is how the framework resolves public/, resources/ and storage/.
# SERVER_PORT (and PORT for backwards compatibility) selects the web listener.
ENV APP_BASE_PATH=/opt/booster-role \
    APP_ENV=production \
    SERVER_PORT=4025 \
    PORT=4025

USER booster-role
EXPOSE 4025
VOLUME ["/var/lib/booster-role"]

# Default command runs the HTTP + Inertia dashboard, which serves GET /up.
# Run `migrate --force` once before starting (`docker run --rm <image>
# migrate --force`) so the schema matches the binary. To run the Discord
# gateway bot instead, pass `discord:gateway` as the command (that mode has
# no inbound HTTP listener; disable the healthcheck for it).
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
    CMD ["wget", "-q", "-O", "/dev/null", "http://127.0.0.1:4025/up"]

ENTRYPOINT ["/opt/booster-role/booster-role"]
