#!/usr/bin/env bash
# The browser audit of the built site: axe, keyboard and the live demo under the production
# content security policy, in the Playwright image. It builds the same dist `just ci` builds
# (the cached target volume makes that quick), then runs site/audit/audit.mjs against it.
set -euo pipefail

# Same digest as tokito-site's audit. package-lock.json pins playwright to 1.63.0 exactly, so keep
# this tag in step with it.
PLAYWRIGHT_IMAGE="mcr.microsoft.com/playwright:v1.63.0-noble@sha256:eff16c30e6f3f4af0a03fa4b706120d5e9b0891c344a27d64559aff5900a4a27"

mkdir -p ci-out
# The agent has PrivateTmp, so Docker cannot bind its /tmp.
site_export="$(mktemp -d "$PWD/ci-out/site-export.XXXXXXXX")"
trap 'rm -rf -- "$site_export"' EXIT
SITE_EXPORT_DIR="$site_export" "$(dirname "$0")/run-in-image.sh" site-dist

echo "--- :whale: pulling ${PLAYWRIGHT_IMAGE}"
docker pull "$PLAYWRIGHT_IMAGE"

mkdir -p ci-out/site-audit

echo "--- :mag: audit the built site"
# --user 0:0 is deliberate under rootless Docker; see run-in-image.sh. The site copy is read-only.
status=0
docker run --rm --user 0:0 \
  --volume "$site_export:/site-export:ro" \
  --volume "$PWD:/work" \
  --volume "tokito-ui-site-npm-cache:/root/.npm" \
  --env "PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1" \
  --workdir /work/site/audit \
  "$PLAYWRIGHT_IMAGE" \
  bash -euo pipefail -c '
    npm ci
    node audit.mjs /site-export/dist /work/ci-out/site-audit
  ' || status=$?

# The screenshots are most useful when the audit fails, so upload them either way.
buildkite-agent artifact upload "ci-out/site-audit/*"
exit "$status"
