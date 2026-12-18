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
        subprocess.run(["bash", SCRIPT, "site"], env=env, cwd=ROOT, check=True, capture_output=True)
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


class TargetVolume(unittest.TestCase):
    def target(self, name):
        args = docker_arguments({"BUILDKITE_PIPELINE_SLUG": "ui", "BUILDKITE_AGENT_NAME": name})
        return next(arg for arg in args if arg.endswith(":/work/target"))

    def test_cache_is_stable_and_isolated_by_agent(self):
        first = self.target("linux-1")
        self.assertEqual(first, self.target("linux-1"))
        self.assertNotEqual(first, self.target("linux-2"))
        self.assertRegex(self.target("linux:1 /runner"), r"^tokito-target-ui-[0-9a-f]{16}:/work/target$")

    def test_site_steps_keep_the_dist_after_target_eviction(self):
        for step in ("site-audit.sh", "site-release.sh"):
            with self.subTest(step=step), tempfile.TemporaryDirectory() as tmp:
                # Stop at the read-only mount, before any publication step.
                for name, body in {
                    "docker": r"""set -eu
printf "%s\n" "$@" >> mounts
for arg in "$@"; do
    case "$arg" in
        *:/site-export)
            export_dir=${arg%:/site-export}
            mkdir -p target/site-out/dist
            echo built >target/site-out/dist/index.html
            # Exercise the copy command from the container, then simulate GC.
            copy=$(printf '%s\n' "$@" | sed -n '/^    cp -R /p' | sed "s|/work/target|target|g;s|/site-export|$export_dir|g")
            test -n "$copy"
            sh -ec "$copy"
            rm -rf target
            ;;
        *:/site-export:ro)
            test ! -d target
            test "$(cat "${arg%:/site-export:ro}/dist/index.html")" = built
            exit 42
            ;;
    esac
done""",
                    "git": "echo 123",
                    "buildkite-agent": "exit 0",
                }.items():
                    path = os.path.join(tmp, name)
                    with open(path, "w") as handle:
                        handle.write("#!/bin/sh\n" + body + "\n")
                    os.chmod(path, 0o755)
                os.makedirs(os.path.join(tmp, "site/src"))
                with open(os.path.join(tmp, "site/Cargo.toml"), "w") as handle:
                    handle.write('version = "1.0.0"\n')
                with open(os.path.join(tmp, "site/src/config.rs"), "w") as handle:
                    handle.write('pub const LIB_REF: &str = "master";\n')
                env = {"PATH": tmp + os.pathsep + os.environ["PATH"], "CI_IMAGE": "test",
                       "BUILDKITE_AGENT_NAME": "linux-1", "BUILDKITE_PIPELINE_SLUG": "ui",
                       "BUILDKITE_TAG": "site-v1.0.0"}
                result = subprocess.run(["bash", os.path.join(os.path.dirname(SCRIPT), step)],
                                        cwd=tmp, env=env, capture_output=True)
                self.assertEqual(result.returncode, 42, result.stderr)
                with open(os.path.join(tmp, "mounts")) as handle:
                    mounts = handle.read().splitlines()
                target = self.target("linux-1")
                self.assertIn(target, mounts)
                export = next(arg for arg in mounts if arg.endswith(":/site-export"))
                self.assertTrue(export.startswith(os.path.join(tmp, "ci-out", "site-export.")))
                self.assertIn(export + ":ro", mounts)
                self.assertFalse(os.path.exists(export.removesuffix(":/site-export")))
                self.assertFalse(any(arg.startswith("tokito-target-") and arg.endswith(":ro") for arg in mounts))

    def test_local_volume_stays_compatible(self):
        self.assertEqual(self.target(""), "tokito-target-ui:/work/target")

    def test_buildkite_without_agent_fails_closed(self):
        with self.assertRaises(subprocess.CalledProcessError):
            docker_arguments({"BUILDKITE": "true"})


if __name__ == "__main__":
    unittest.main()
