#!/usr/bin/env bash
# The browser audit of the built site: axe, keyboard and the live demo under the production
# content security policy, in the Playwright image. It builds the same dist `just ci` builds
# (the cached target volume makes that quick), then runs site/audit/audit.mjs against it.
set -euo pipefail
source "$(dirname "$0")/target-volume.sh"

# Same digest as tokito-site's audit. package-lock.json pins playwright to 1.63.0 exactly, so keep
# this tag in step with it.
PLAYWRIGHT_IMAGE="mcr.microsoft.com/playwright:v1.63.0-noble@sha256:eff16c30e6f3f4af0a03fa4b706120d5e9b0891c344a27d64559aff5900a4a27"

"$(dirname "$0")/run-in-image.sh" site-dist

echo "--- :whale: pulling ${PLAYWRIGHT_IMAGE}"
docker pull "$PLAYWRIGHT_IMAGE"

mkdir -p ci-out/site-audit

echo "--- :mag: audit the built site"
# --user 0:0 is deliberate under rootless Docker; see run-in-image.sh. The target volume is
# read-only here: the audit only reads the dist.
status=0
docker run --rm --user 0:0 \
  --volume "${target_volume}:/target:ro" \
  --volume "$PWD:/work" \
  --volume "tokito-ui-site-npm-cache:/root/.npm" \
  --env "PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1" \
  --workdir /work/site/audit \
  "$PLAYWRIGHT_IMAGE" \
  bash -euo pipefail -c '
    npm ci
    node audit.mjs /target/site-out/dist /work/ci-out/site-audit
  ' || status=$?

# The screenshots are most useful when the audit fails, so upload them either way.
buildkite-agent artifact upload "ci-out/site-audit/*"
exit "$status"
