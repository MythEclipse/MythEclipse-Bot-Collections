#!/usr/bin/env bash
#
# Direct systemd deploy for booster-role (no Nix, no container).
#
# .github/workflows/deploy.yml scps THIS file plus the release artifact tarball
# out of the commit being deployed and runs it on the VPS as:
#
#     bash /tmp/booster-role-deploy.sh <git-sha> <artifact-tarball>
#
# The script is shipped from the checkout (never read from the running payload)
# so the deploy logic always matches the commit that is being released.
#
# Why a tarball and not a clone: the runner already built the release binary and
# the frontend from the exact tree that passed fmt + clippy + tests, so what
# lands on the box is byte-identical to what was verified, and the deploy does
# not need a Rust or Node toolchain on the VPS at all.
#
# The artifact contains: `booster-role` (release binary), `public/` (built
# assets), `resources/views/` (the Inertia root view), `database/migrations/`,
# `deploy/*.service`.
#
# Flow:
#   1. extract the artifact into $RELEASES_DIR/<sha>
#   2. sanity-check the tree BEFORE touching $CURRENT (binary, assets, views,
#      migrations, units)
#   3. install both units shipped by this checkout
#   4. run `migrate --force` against the new release (idempotent; the bot also
#      runs the encryption backfill on boot)
#   5. swap the tree into place: current -> current.previous, release -> current
#   6. restart both units
#   7. health: the bot has no inbound listener, so its health is a steady
#      systemd state; dcbot-web answers GET /api/health and GET /up
#   8. on failure: restore current.previous, restart both, re-check
#   9. prune leftover release dirs (never the active one)
#
# Overrides (defaults are the production values):
#   RELEASES_DIR CURRENT UNIT WEB_UNIT WEB_PORT KEEP_RELEASES SKIP_RESTART=1
#
# Failure modes that are safe by construction: an unpack or sanity-check failure
# happens before the swap, so $CURRENT is never touched and the running service
# keeps its old code.
set -Eeuo pipefail

RELEASES_DIR="${RELEASES_DIR:-/opt/booster-role/releases}"
CURRENT="${CURRENT:-/opt/booster-role/current}"
PREV="${CURRENT}.previous"
UNIT="${UNIT:-booster-role}"
WEB_UNIT="${WEB_UNIT:-dcbot-web}"
WEB_PORT="${WEB_PORT:-4025}"
KEEP_RELEASES="${KEEP_RELEASES:-5}"
SKIP_RESTART="${SKIP_RESTART:-0}"

log()  { printf '[deploy] %s\n' "$*"; }
die()  { printf '[deploy] ERROR: %s\n' "$*" >&2; exit 1; }

SHA="${1:-}"
TARBALL="${2:-}"
[ -n "$SHA" ] || die "usage: $0 <git-sha> <artifact-tarball>"
[ -n "$TARBALL" ] && [ -f "$TARBALL" ] || die "artifact tarball not found: ${TARBALL:-<none>}"

# ── privileges ─────────────────────────────────────────────────────────────
# Writes under /opt/booster-role and systemctl need root when the deploy user
# is not root itself; use passwordless sudo when available, plain commands otherwise.
as_root() {
  if [ "$(id -u)" -eq 0 ]; then
    "$@"
  elif sudo -n true 2>/dev/null; then
    sudo -n "$@"
  elif command -v sudo >/dev/null 2>&1; then
    sudo "$@"
  else
    "$@"
  fi
}

command -v tar  >/dev/null 2>&1 || die "tar not found on PATH"
command -v curl >/dev/null 2>&1 || die "curl not found on PATH (used for the web health probe)"
log "user $(id -un)"

# ── state captured before we touch anything ────────────────────────────────
[ -e "$CURRENT" ] || die "$CURRENT does not exist — refusing to bootstrap over it"
CURRENT_OWNER="$(stat -c '%u:%g' "$CURRENT" 2>/dev/null || true)"
ACTIVATED=0

rollback() {
  # Deliberately defensive: never let rollback itself abort the script.
  set +e
  trap - ERR
  log "ROLLING BACK"
  if [ -e "$PREV" ] && [ ! -e "$CURRENT" ]; then
    log "restoring $CURRENT from $PREV"
    as_root mv "$PREV" "$CURRENT"
  elif [ -e "$PREV" ] && [ -e "$CURRENT" ]; then
    # current holds the bad release; drop it and put the old one back
    log "replacing $CURRENT with $PREV"
    as_root rm -rf "$CURRENT"
    as_root mv "$PREV" "$CURRENT"
  else
    log "no previous release to restore (nothing to roll back to)"
  fi
  if [ "$SKIP_RESTART" != "1" ]; then
    as_root systemctl restart "$UNIT"
    as_root systemctl restart "$WEB_UNIT"
    health_check || log "WARNING: service still unhealthy after rollback"
    web_health || log "WARNING: $WEB_UNIT still unhealthy after rollback"
  fi
}

on_error() {
  local rc="$1" line="$2"
  log "step failed at line $line (exit $rc)"
  if [ "$ACTIVATED" = "1" ]; then
    rollback
  fi
  exit "$rc"
}
trap 'on_error $LINENO' ERR

# The bot makes no inbound listener (Discord is outbound), so health is
# `systemctl is-active` held steady across a restart window. The unit has
# Restart=always RestartSec=5: a process that dies on startup flips back to
# `activating` every 5s, which resets the consecutive-active counter, so six
# consecutive seconds of `active` cannot be faked by a crash loop.
health_check() {
  local i active=0
  log "health-check $UNIT (waiting for 6 consecutive seconds of active)"
  for i in $(seq 1 30); do
    if systemctl is-failed --quiet "$UNIT"; then
      log "$UNIT is in failed state"
      return 1
    fi
    if systemctl is-active --quiet "$UNIT"; then
      active=$((active + 1))
      [ "$active" -ge 6 ] && return 0
    else
      active=0
    fi
    sleep 1
  done
  return 1
}

dump_journal() {
  printf '\n=== %s journal ===\n' "$UNIT"
  journalctl -u "$UNIT" -n 60 --no-pager || true
  printf '=== %s status ===\n' "$UNIT"
  systemctl status "$UNIT" --no-pager -l || true
  printf '\n=== %s journal ===\n' "$WEB_UNIT"
  journalctl -u "$WEB_UNIT" -n 60 --no-pager || true
  printf '=== %s status ===\n' "$WEB_UNIT"
  systemctl status "$WEB_UNIT" --no-pager -l || true
}

# dcbot-web DOES have an inbound listener, so it is probed for real. /api/health
# is the same endpoint the CI verification step hits; /up is the framework's own
# health route.
web_health() {
  local i
  log "health-check $WEB_UNIT (GET /api/health and /up on 127.0.0.1:${WEB_PORT})"
  for i in $(seq 1 20); do
    if systemctl is-failed --quiet "$WEB_UNIT"; then
      log "$WEB_UNIT is in failed state"
      return 1
    fi
    if curl -fsS -m 2 "http://127.0.0.1:${WEB_PORT}/api/health" >/dev/null 2>&1 \
      && curl -fsS -m 2 "http://127.0.0.1:${WEB_PORT}/up" >/dev/null 2>&1; then
      return 0
    fi
    sleep 1
  done
  return 1
}

# ── 1. unpack the release ──────────────────────────────────────────────────
RELEASE_DIR="${RELEASES_DIR}/${SHA}"
if [ ! -d "$RELEASES_DIR" ]; then
  as_root mkdir -p "$RELEASES_DIR"
fi
if [ ! -w "$RELEASES_DIR" ]; then
  as_root chown "$(id -u):$(id -g)" "$RELEASES_DIR"
fi
if [ -e "$RELEASE_DIR" ]; then
  log "replacing leftover $RELEASE_DIR"
  as_root rm -rf "$RELEASE_DIR"
fi
mkdir -p "$RELEASE_DIR"
log "unpacking $(basename "$TARBALL") -> $RELEASE_DIR"
tar -xzf "$TARBALL" -C "$RELEASE_DIR"

# Carry runtime env across (not tracked by git, so a fresh release has none).
if [ -f "$CURRENT/.env" ] && [ ! -f "$RELEASE_DIR/.env" ]; then
  cp "$CURRENT/.env" "$RELEASE_DIR/.env"
  log "copied .env from the live tree"
fi

# Match the owner of the tree we are replacing so the deploy does not leave a
# root-owned payload behind for whoever edits it next (best effort).
if [ -n "$CURRENT_OWNER" ] && [ "$CURRENT_OWNER" != "$(id -u):$(id -g)" ]; then
  as_root chown -R "$CURRENT_OWNER" "$RELEASE_DIR" || log "WARNING: could not chown release"
fi

# ── 2. sanity-check before anything is swapped ─────────────────────────────
# Every path here is what the units or the framework read. Failing here means
# $CURRENT is still the live tree and the services were never disturbed.
[ -x "$RELEASE_DIR/booster-role" ] || \
  die "release binary booster-role missing or not executable — the artifact is not a booster-role build"
[ -f "$RELEASE_DIR/public/build/manifest.json" ] || \
  die "public/build/manifest.json missing — the dashboard would render without assets"
for asset in favicon.ico site.webmanifest brand/logo-mark-64.png brand/badge-gmw.png brand/badge-booster-role.png; do
  [ -f "$RELEASE_DIR/public/$asset" ] || \
    die "public/$asset missing — logos, favicons and the PWA manifest would 404"
done
[ -f "$RELEASE_DIR/resources/views/app.html" ] || \
  die "resources/views/app.html missing — every Inertia page would 500"
[ -d "$RELEASE_DIR/database/migrations" ] || \
  die "database/migrations missing — the binary cannot migrate"
[ -f "$RELEASE_DIR/deploy/${UNIT}.service" ] || \
  die "deploy/${UNIT}.service missing — cannot install the bot unit"
[ -f "$RELEASE_DIR/deploy/${WEB_UNIT}.service" ] || \
  die "deploy/${WEB_UNIT}.service missing — cannot install the web unit"

# ── 3. install the shipped units ───────────────────────────────────────────
as_root install -m 0644 "$RELEASE_DIR/deploy/${UNIT}.service" "/etc/systemd/system/${UNIT}.service"
as_root install -m 0644 "$RELEASE_DIR/deploy/${WEB_UNIT}.service" "/etc/systemd/system/${WEB_UNIT}.service"
as_root systemctl daemon-reload
as_root systemctl enable "$UNIT" "$WEB_UNIT" >/dev/null 2>&1 || log "WARNING: could not enable units"
log "installed ${UNIT}.service and ${WEB_UNIT}.service"

# ── 3b. migrate the database before the new code starts ────────────────────
# The binary is run from inside the release dir so it finds .env and its
# database/migrations. The deploy carries the dcbot-web secret set, which holds
# DATABASE_URL and APP_KEY; the bot unit's own set is only visible to bws-exec.
if [ "$SKIP_RESTART" != "1" ]; then
  log "running database migrations from $RELEASE_DIR"
  (
    cd "$RELEASE_DIR"
    APP_BASE_PATH="$RELEASE_DIR" bws-exec dcbot-web "$RELEASE_DIR/booster-role" migrate --force
  ) || die "migrate failed — refusing to activate a release whose schema did not apply"
fi

# ── 4. activate ────────────────────────────────────────────────────────────
log "activating $RELEASE_DIR"
if [ -e "$PREV" ]; then
  as_root rm -rf "$PREV"
fi
as_root mv "$CURRENT" "$PREV"
if ! as_root mv "$RELEASE_DIR" "$CURRENT"; then
  as_root mv "$PREV" "$CURRENT"
  die "could not activate $RELEASE_DIR"
fi
[ -x "$CURRENT/booster-role" ] || die "$CURRENT is not the release tree"
ACTIVATED=1

# ── 5. restart ─────────────────────────────────────────────────────────────
if [ "$SKIP_RESTART" = "1" ]; then
  log "SKIP_RESTART=1 — not restarting $UNIT or $WEB_UNIT"
else
  log "restarting $UNIT"
  as_root systemctl restart "$UNIT"
  # The web unit is started for the first time on a fresh box, where it was only
  # enabled above; `restart` on an inactive unit starts it just the same.
  log "restarting $WEB_UNIT"
  as_root systemctl restart "$WEB_UNIT"
fi

# ── 6. health check ────────────────────────────────────────────────────────
if [ "$SKIP_RESTART" = "1" ] || { health_check && web_health; }; then
  ACTIVATED=0
  log "healthy — deploy of ${SHA:0:7} complete"
else
  dump_journal
  # `die` below would skip the ERR trap (plain exit), so roll back explicitly.
  rollback
  die "health check failed after deploying ${SHA:0:7}"
fi

# ── 7. prune leftover release dirs ─────────────────────────────────────────
kept=0
while IFS= read -r dir; do
  [ -n "$dir" ] || continue
  [ "$dir" = "$RELEASE_DIR" ] && continue
  kept=$((kept + 1))
  if [ "$kept" -gt "$KEEP_RELEASES" ]; then
    log "pruning old release $(basename "$dir")"
    as_root rm -rf "$dir"
  fi
done < <(ls -1dt "$RELEASES_DIR"/*/ 2>/dev/null || true)

log "done: $CURRENT (${SHA:0:7}), rollback target $PREV"
