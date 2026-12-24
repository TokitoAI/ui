#!/usr/bin/env bash
# Usage:  .buildkite/steps/run-in-image.sh ci
#
# Runs a just recipe inside the pinned CI image against the current checkout.
# The script lives in the checkout because the agents refuse to run a command
# that is not a path in it.
set -euo pipefail
source "$(dirname "$0")/target-volume.sh"

: "${CI_IMAGE:?pipeline.yml must set CI_IMAGE to a digest-pinned image}"

recipe="${1:?a just recipe is required}"
shift || true

# --user 0:0 is deliberate under rootless Docker. Container uid 0 maps to the
# host user that runs the daemon, so files written to the bind-mounted checkout
# belong to that user. A non-zero container uid would map to a subuid that does
# not exist on the host, and the next build's `git clean` would fail on those
# files. It grants no privilege on the host, because the daemon is unprivileged.
docker_args=(
  --rm
  --user 0:0
  --volume "$PWD:/work"
  --workdir /work
)

# The only variables that reach the container are the ones named here. SITE_TAG is the tag a site
# release is built for: without it site-gen writes "dev" into release.json and the deploy host's
# probe rolls the release back.
for name in SITE_TAG; do
  if [ -n "${!name:-}" ]; then
    docker_args+=(--env "${name}=${!name}")
  fi
done

# Keep the cargo registry and the target directory between jobs, so each build
# does not compile every dependency again.
docker_args+=(
  --volume "tokito-cargo-registry:/usr/local/cargo/registry"
  --volume "tokito-cargo-git:/usr/local/cargo/git"
  --volume "${target_volume}:/work/target"
)

# Smaller target caches: keep line tables (backtraces still show file:line) but
# drop full debug info, which is most of a Rust target dir's size. Coverage
# (llvm-cov) instruments separately and doesn't need it. Joel, 2026-12-16.
docker_args+=(
  --env CARGO_PROFILE_DEV_DEBUG=line-tables-only
  --env CARGO_PROFILE_TEST_DEBUG=line-tables-only
)

# The audit and release read their own copy after this container exits.
# The host may reclaim an unmounted Cargo cache at any time.
if [[ -n "${SITE_EXPORT_DIR:-}" ]]; then
  docker_args+=(--volume "$SITE_EXPORT_DIR:/site-export")
fi

exec docker run "${docker_args[@]}" "$CI_IMAGE" bash -euo pipefail -c '
  # The container starts as root for the reason above, gives the cache volumes
  # to an unprivileged user, then runs the build as that user. The build writes
  # to those volumes and to /tmp, never to the checkout.
  BUILD_UID=5000
  useradd -m -u "$BUILD_UID" build 2>/dev/null || true

  chown -R "$BUILD_UID" /work/target /usr/local/cargo/registry /usr/local/cargo/git 2>/dev/null || true

  # --system, not --global: the build runs as a different user than the one
  # writing this config, so it has to land somewhere both can read.
  git config --system --add safe.directory /work

  setpriv --reuid="$BUILD_UID" --regid="$BUILD_UID" --clear-groups \
    env HOME=/home/build \
        PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
        CARGO_HOME=/usr/local/cargo \
        RUSTUP_HOME=/usr/local/rustup \
        CARGO_TERM_COLOR=always \
        RUST_BACKTRACE=1 \
    just "$@"

  # Rootless uid 0 owns the host temporary directory. Only copy the finished
  # site after a successful unprivileged build, while target is still mounted.
  if [[ -d /site-export ]]; then
    cp -R /work/target/site-out/dist /site-export/
  fi
' bash "$recipe" "$@"
