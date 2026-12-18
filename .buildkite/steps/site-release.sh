#!/usr/bin/env bash
# Build the website, package its dist directory into the deployable artefact and attach it to the
# GitHub release for this tag. The tarball is the artefact: the deploy host downloads it, verifies
# its .sha256, extracts it and swaps it in.
set -euo pipefail

: "${BUILDKITE_TAG:?this step only runs on a tag build}"
tag="$BUILDKITE_TAG"
REPO="${SITE_RELEASE_REPO:-TokitoAI/ui}"

if [[ ! "$tag" =~ ^site-v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "refusing to publish a tag that is not site-vMAJOR.MINOR.PATCH: $tag" >&2
  exit 1
fi
version="${tag#site-v}"

# The version in site/Cargo.toml is the site's version, and the tag must say the same thing.
manifest="$(sed -n 's/^version = "\(.*\)"$/\1/p' site/Cargo.toml | head -n 1)"
if [ "$manifest" != "$version" ]; then
  echo "the tag says ${version} but site/Cargo.toml says ${manifest}" >&2
  exit 1
fi

# The site names the library revision it links to in site/src/config.rs. A tag there has to exist,
# or every install line and source link on the page would point at nothing.
lib_ref="$(sed -n 's/^pub const LIB_REF: &str = "\(.*\)";$/\1/p' site/src/config.rs | head -n 1)"
if [ -z "$lib_ref" ]; then
  echo "site/src/config.rs has no LIB_REF" >&2
  exit 1
fi
if [ "$lib_ref" != "master" ] && ! git rev-parse --verify --quiet "refs/tags/${lib_ref}^{commit}" >/dev/null; then
  echo "LIB_REF is the tag ${lib_ref}, which this checkout cannot resolve; refusing to publish links to it" >&2
  exit 1
fi

name="tokito-ui-site-${tag}.tar.gz"
mkdir -p ci-out
rm -f "ci-out/${name}" "ci-out/${name}.sha256"

# Pin the tarball's timestamps to the commit, not to the time of the build, so the same commit
# always gives the same bytes.
SOURCE_DATE_EPOCH="$(git log -1 --format=%ct)"
export SOURCE_DATE_EPOCH

echo "--- :hammer: build and check the site"
# The agent has PrivateTmp, so Docker cannot bind its /tmp.
site_export="$(mktemp -d "$PWD/ci-out/site-export.XXXXXXXX")"
trap 'rm -rf -- "$site_export"' EXIT
SITE_EXPORT_DIR="$site_export" SITE_TAG="$tag" "$(dirname "$0")/run-in-image.sh" site

echo "--- :package: package dist -> ci-out/${name}"
# --user 0:0 is deliberate under rootless Docker; see run-in-image.sh. The site copy is read-only.
docker run --rm --user 0:0 \
  --volume "$site_export:/site-export:ro" \
  --volume "$PWD:/work" \
  --workdir /work \
  --env "SOURCE_DATE_EPOCH=${SOURCE_DATE_EPOCH}" \
  --env "TAR_NAME=${name}" \
  --env "SITE_TAG=${tag}" \
  "${CI_IMAGE:?pipeline.yml sets CI_IMAGE}" \
  bash -euo pipefail -c '
    test -d /site-export/dist || { echo "the build left no dist directory" >&2; exit 1; }
    # release.json names the tag the deploy host expects. A build that lost SITE_TAG says "dev".
    python3 scripts/check-site.py /site-export/dist --expect-tag "${SITE_TAG}"
    # --sort=name fixes the order, --mtime the timestamps, --owner/--group the ownership, --mode
    # the permission bits (no setuid, setgid or sticky), and gzip -n leaves the name and time out
    # of the gzip header.
    tar --sort=name \
        --mtime="@${SOURCE_DATE_EPOCH}" \
        --owner=0 --group=0 --numeric-owner \
        --mode="u+rw,go+r,go-w,a-st" \
        -C /site-export/dist -cf - . \
      | gzip -n -9 > "ci-out/${TAR_NAME}"
    # The deploy host refuses the whole archive for any member that is not a plain file or a
    # directory, or that has a setuid, setgid or sticky bit. Fail here, before anything is published.
    tar -tvzf "ci-out/${TAR_NAME}"
    python3 scripts/check-site-archive.py "ci-out/${TAR_NAME}"
  '

echo "--- :lock: hash ci-out/${name}"
(
  cd ci-out
  sha256sum "$name" > "${name}.sha256"
)
cat "ci-out/${name}.sha256"

# A one-hour GitHub App installation token.
GH_TOKEN="$(/usr/local/bin/tokito-gh-token)"
export GH_TOKEN

echo "--- :ghost: create the GitHub release"
# Idempotent: a retried build does not fail on a release an earlier attempt made. The release is
# not marked latest, because it is the website and not a library release.
if gh release view "$tag" --repo "$REPO" >/dev/null 2>&1; then
  echo "release ${tag} already exists, leaving it alone"
else
  gh release create "$tag" \
    --repo "$REPO" \
    --title "Website ${tag}" \
    --notes "Build of https://ui.tokito.dev. Not a library release." \
    --latest=false
fi

echo "--- :inbox_tray: upload the artefact"
# --clobber: a retried build uploads the same bytes over whatever an earlier attempt left.
gh release upload "$tag" \
  "ci-out/${name}" \
  "ci-out/${name}.sha256" \
  --repo "$REPO" \
  --clobber

echo "--- :white_check_mark: ${tag} published"
