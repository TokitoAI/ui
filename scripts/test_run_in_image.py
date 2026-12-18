#!/usr/bin/env python3
"""Self-tests for .buildkite/steps/run-in-image.sh: SITE_TAG has to reach the container, and no other
variable may. The script runs against a stand-in `docker` that records its arguments."""
import os
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SCRIPT = os.path.join(ROOT, ".buildkite", "steps", "run-in-image.sh")


def docker_arguments(extra_env):
    with tempfile.TemporaryDirectory() as tmp:
        record = os.path.join(tmp, "arguments")
        stand_in = os.path.join(tmp, "docker")
        with open(stand_in, "w") as handle:
            handle.write(f'#!/bin/sh\nprintf "%s\\n" "$@" > "{record}"\n')
        os.chmod(stand_in, 0o755)
        env = {"PATH": tmp + os.pathsep + os.environ["PATH"], "CI_IMAGE": "image@sha256:0", **extra_env}
        subprocess.run(["bash", SCRIPT, "site"], env=env, cwd=ROOT, check=True)
        with open(record) as handle:
            return handle.read().splitlines()


class SiteTag(unittest.TestCase):
    def test_the_tag_reaches_the_container(self):
        arguments = docker_arguments({"SITE_TAG": "site-v1.0.0"})
        self.assertIn("SITE_TAG=site-v1.0.0", arguments)
        self.assertEqual(arguments[arguments.index("SITE_TAG=site-v1.0.0") - 1], "--env")

    def test_no_tag_passes_nothing(self):
        arguments = docker_arguments({})
        self.assertFalse([a for a in arguments if a.startswith("SITE_TAG")])

    def test_other_variables_do_not_pass(self):
        arguments = docker_arguments({"SITE_TAG": "site-v1.0.0", "GH_TOKEN": "secret", "BUILDKITE_AGENT_ACCESS_TOKEN": "secret"})
        self.assertFalse([a for a in arguments if "secret" in a])


if __name__ == "__main__":
    unittest.main()
