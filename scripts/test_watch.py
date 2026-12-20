#!/usr/bin/env python3
"""Tests for scripts/watch.py (stdlib unittest; run: python3 scripts/test_watch.py)."""
import contextlib
import io
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import watch  # noqa: E402


def run(*args):
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        rc = watch.main(list(args))
    return rc, buf.getvalue()


class WatchTest(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.f = os.path.join(self.d, "log")

    def write(self, text):
        with open(self.f, "w") as fh:
            fh.write(text)

    def test_done_on_multiline_output(self):
        # The zsh bug: two-line output ("1\nGONE") must still be matched line by line.
        self.write("1\nGONE\nTRAINING_DONE\n")
        rc, out = run("--cmd", f"cat {self.f}", "--done", "TRAINING_DONE", "--every", "0.01")
        self.assertEqual(rc, 0)
        self.assertIn("already at the first check", out)

    def test_fail_wins_over_done(self):
        self.write("arm A FAILED: oom\nTRAINING_DONE\n")
        rc, _ = run("--cmd", f"cat {self.f}", "--done", "TRAINING_DONE", "--every", "0.01")
        self.assertEqual(rc, 1)

    def test_reauth(self):
        rc, _ = run("--cmd", "echo TAILSCALE_REAUTH_NEEDED https://x; exit 2", "--done", "X", "--every", "0.01")
        self.assertEqual(rc, 3)

    def test_stall(self):
        self.write("epoch 1\n")
        rc, out = run("--cmd", f"cat {self.f}", "--done", "DONE$", "--every", "0.01", "--stall-min", "0.001")
        self.assertEqual(rc, 4)
        self.assertIn("STALLED", out)

    def test_done_later(self):
        # The job finishes after the first check: a counter file stands in for progress.
        cnt = os.path.join(self.d, "n")
        cmd = f"n=$(cat {cnt} 2>/dev/null || echo 0); n=$((n+1)); echo $n > {cnt}; [ $n -ge 3 ] && echo ALL_DONE || echo running $n"
        rc, out = run("--cmd", cmd, "--done", "^ALL_DONE$", "--every", "0.01")
        self.assertEqual(rc, 0)
        self.assertNotIn("already at the first check", out)

    def test_check_errors(self):
        rc, _ = run("--cmd", "exit 7", "--done", "X", "--every", "0.01", "--max-errors", "2")
        self.assertEqual(rc, 6)


if __name__ == "__main__":
    unittest.main()
