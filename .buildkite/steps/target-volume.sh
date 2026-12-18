# Sourced by the build, audit and release scripts. A Buildkite agent runs one
# job at a time. Separate agents share a Docker daemon, so a pipeline-wide
# target would let another checkout replace binaries between Cargo invocations.
target_volume="tokito-target-${BUILDKITE_PIPELINE_SLUG:-local}"
if [[ -n "${BUILDKITE:-}" || -n "${BUILDKITE_AGENT_NAME:-}" ]]; then
  agent="${BUILDKITE_AGENT_NAME:?Buildkite jobs require an agent name}"
  # Hash names so spaces and Docker mount syntax cannot change the volume spec.
  digest="$(printf %s "$agent" | sha256sum)"
  target_volume+="-${digest:0:16}"
fi
