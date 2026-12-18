#!/usr/bin/env bash
# Bootstrap step: hand the real pipeline to Buildkite.
#
# A committed script rather than an inline `buildkite-agent pipeline upload`,
# because the self-hosted agents run with no-command-eval=true and refuse
# anything that is not a path in the checkout.
#
# pipeline.yml (CI and the site audit) is uploaded on every build. A tag named
# site-vMAJOR.MINOR.PATCH also uploads site-release.yml, which publishes the
# website. Library tags (vX.Y.Z) never publish the website, and any other tag
# publishes nothing.
#
# The tag decision lives here, in a plain shell `case`, and not as an `if:` on
# steps in a checked-in YAML file. A shell test can be printed to the log and
# debugged. A conditional inside Buildkite's YAML engine can silently drop the
# gated steps, which leaves a tag build green with nothing published. So the
# decision is echoed before anything is uploaded and repeated in an annotation
# on the build page.
set -euo pipefail

buildkite-agent pipeline upload .buildkite/pipeline.yml

tag="${BUILDKITE_TAG:-}"
if [[ "$tag" =~ ^site-v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "--- :label: BUILDKITE_TAG=${tag}: uploading the site release pipeline"
  buildkite-agent pipeline upload .buildkite/site-release.yml

  # Best effort. A failed annotation costs nothing but the message.
  buildkite-agent annotate --style info --context "release-decision" <<ANNOTATION || true
**Site tag \`${tag}\`.** The site release pipeline was uploaded: the website
will be built, checked, packaged and attached to the GitHub release for this tag.
ANNOTATION
elif [ -n "$tag" ]; then
  echo "--- :label: BUILDKITE_TAG=${tag} is not a site tag: nothing more to upload"
  buildkite-agent annotate --style info --context "release-decision" <<ANNOTATION || true
Tag \`${tag}\` is not a site tag (\`site-vMAJOR.MINOR.PATCH\`), so nothing was
published. Library tags (\`vX.Y.Z\`) never publish the website.
ANNOTATION
else
  echo "--- :label: no tag on this build: CI only"
  buildkite-agent annotate --style info --context "release-decision" <<ANNOTATION || true
No tag on this build (\`BUILDKITE_TAG\` unset): CI and the site audit only.
ANNOTATION
fi
