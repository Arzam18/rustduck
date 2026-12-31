#!/usr/bin/env python3
"""python3 scripts/test_workflow_step.py: the ladder steps that anchor-build-test.yml runs can be read."""
import os
import subprocess
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
LADDER = os.path.join(HERE, "..", ".github", "workflows", "ccrl-ladder.yml")


def get(name, *rest):
    return subprocess.run([sys.executable, "-I", os.path.join(HERE, "workflow_step.py"), LADDER, name, *rest],
                          capture_output=True, text=True)


class Steps(unittest.TestCase):
    def test_build_step(self):
        r = get("Build $[[ matrix.name ]]")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue(r.stdout.startswith("git clone"))
        self.assertIn("grep bestmove", r.stdout)
        self.assertNotIn("Fetch fastchess", r.stdout)

    def test_play_step_needs_its_expression(self):
        name = "Play $[[ needs.plan.outputs.rounds ]] rounds at $[[ steps.profile.outputs.tc ]]"
        self.assertNotEqual(get(name).returncode, 0)
        self.assertEqual(get(name, "--set", "matrix.shard=0").returncode, 0)

    def test_unknown_step(self):
        self.assertNotEqual(get("No such step").returncode, 0)


if __name__ == "__main__":
    unittest.main()
