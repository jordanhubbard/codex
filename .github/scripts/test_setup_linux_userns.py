import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import textwrap
import unittest


HELPER = Path(__file__).with_name("setup_linux_userns.sh")
KEY = "kernel.apparmor_restrict_unprivileged_userns"
MOCK_SYSCTL = r"""
import json, os, signal, sys
from pathlib import Path
state_path = Path(os.environ["FIXTURE_STATE"])
state = json.loads(state_path.read_text())
args = sys.argv[1:]
with open(os.environ["FIXTURE_LOG"], "a") as log:
    log.write(json.dumps(args) + "\n")
key = "kernel.apparmor_restrict_unprivileged_userns"
if args == ["-a"]:
    signal.signal(signal.SIGPIPE, signal.SIG_DFL)
    print(key + " = " + str(state["apparmor"]))
    for _ in range(4096):
        print("kernel.fixture_noise = " + "x" * 1024)
elif args == ["-n", key]:
    if os.environ.get("FIXTURE_KEY_PRESENT") == "0":
        sys.exit(1)
    print(state["apparmor"])
elif args == ["-w", "kernel.unprivileged_userns_clone=1"]:
    if os.environ.get("FIXTURE_FAIL_CLONE") == "1":
        sys.exit(7)
    state["clone"] = 1
    state_path.write_text(json.dumps(state))
elif args == ["-w", key + "=0"]:
    if os.environ.get("FIXTURE_FAIL_SETTING") == "1":
        sys.exit(8)
    state["apparmor"] = 0
    state_path.write_text(json.dumps(state))
else:
    sys.exit(9)
"""


class SetupLinuxUsernsTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        root = Path(self.directory.name)
        self.state = root / "state.json"
        self.state.write_text(json.dumps({"clone": 0, "apparmor": 1}))
        self.log = root / "calls.jsonl"
        self.log.touch()
        binary = root / "bin"
        binary.mkdir()
        sudo = binary / "sudo"
        sudo.write_text('#!/bin/sh\nexec "$@"\n')
        sudo.chmod(0o700)
        sysctl = binary / "sysctl"
        sysctl.write_text(f"#!{sys.executable}\n" + textwrap.dedent(MOCK_SYSCTL))
        sysctl.chmod(0o700)
        self.env = {
            "PATH": str(binary) + os.pathsep + os.defpath,
            "FIXTURE_STATE": str(self.state),
            "FIXTURE_LOG": str(self.log),
        }

    def run_helper(self):
        return subprocess.run(
            ["bash", str(HELPER)], env=self.env, capture_output=True, text=True, timeout=10
        )

    def calls(self):
        return [json.loads(line) for line in self.log.read_text().splitlines()]

    def test_early_exit_inventory_pipeline_silently_skips_present_key(self):
        original = f"""
set -euo pipefail
sudo sysctl -w kernel.unprivileged_userns_clone=1
if sudo sysctl -a 2>/dev/null | grep -q '^{KEY}'; then
  sudo sysctl -w {KEY}=0
fi
"""
        result = subprocess.run(
            ["bash", "-c", original], env=self.env, capture_output=True, text=True, timeout=10
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(self.state.read_text()), {"clone": 1, "apparmor": 1})
        self.assertEqual(self.calls()[-1], ["-a"])

    def test_present_key_uses_bounded_probe_and_applies_original_prerequisite(self):
        result = self.run_helper()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(self.state.read_text()), {"clone": 1, "apparmor": 0})
        self.assertEqual(
            self.calls(),
            [["-w", "kernel.unprivileged_userns_clone=1"], ["-n", KEY], ["-w", KEY + "=0"]],
        )

    def test_composite_step_finds_helper_outside_repository_working_directory(self):
        action = HELPER.parents[1] / "actions" / "setup-ci" / "action.yml"
        step = action.read_text().split(
            "- name: Enable unprivileged user namespaces (Linux)", 1
        )[1].split("\n    - ", 1)[0]
        command = re.search(r"(?m)^\s+run:\s+(.+)$", step)
        self.assertIsNotNone(command)
        env = dict(self.env, GITHUB_WORKSPACE=str(HELPER.parents[2].resolve()))
        result = subprocess.run(
            ["bash", "-c", command.group(1)],
            cwd=self.directory.name,
            env=env,
            capture_output=True,
            text=True,
            timeout=10,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(self.state.read_text()), {"clone": 1, "apparmor": 0})

    def test_absent_key_preserves_kernel_without_optional_setting(self):
        self.env["FIXTURE_KEY_PRESENT"] = "0"
        result = self.run_helper()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(self.state.read_text()), {"clone": 1, "apparmor": 1})
        self.assertEqual(self.calls()[-1], ["-n", KEY])

    def test_clone_failure_stops_before_optional_setting(self):
        self.env["FIXTURE_FAIL_CLONE"] = "1"
        self.assertEqual(self.run_helper().returncode, 7)
        self.assertEqual(self.calls(), [["-w", "kernel.unprivileged_userns_clone=1"]])

    def test_setting_failure_remains_a_failed_prerequisite(self):
        self.env["FIXTURE_FAIL_SETTING"] = "1"
        self.assertEqual(self.run_helper().returncode, 8)
        self.assertEqual(json.loads(self.state.read_text()), {"clone": 1, "apparmor": 1})


if __name__ == "__main__":
    unittest.main()
