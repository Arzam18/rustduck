import contextlib
import io
import subprocess
import sys
import unittest
from unittest.mock import patch

from bench import bench
from test_change import check_engine


class ValidationTests(unittest.TestCase):
    def test_bench_fails_on_eof_or_timeout_after_handshake(self):
        for behavior, expected in [
            ("break", "engine closed stdout before bestmove"),
            ("time.sleep(60)", "timeout waiting for bestmove"),
        ]:
            with self.subTest(behavior=behavior):
                engine = [
                    sys.executable, "-u", "-c",
                    "import sys, time\n"
                    "for line in sys.stdin:\n"
                    "    if line == 'uci\\n': print('uciok')\n"
                    "    elif line == 'isready\\n': print('readyok')\n"
                    f"    elif line.startswith('go '): {behavior}\n",
                ]
                with self.assertRaisesRegex(RuntimeError, expected):
                    bench(engine, depth=1, options=[], timeout=1)

    def test_smoke_rejects_printed_failure_even_with_zero_exit(self):
        pattern = r"^info string perfttest summary ([1-9][0-9]*)/\1 passed\b"
        for summary, expected in [("7/8", False), ("8/8", True)]:
            result = subprocess.CompletedProcess([], 0, f"info string perfttest summary {summary} passed\n")
            with self.subTest(summary=summary):
                with patch("test_change.subprocess.run", return_value=result):
                    with contextlib.redirect_stdout(io.StringIO()):
                        if expected:
                            check_engine("perfttest", "perfttest", [pattern])
                        else:
                            with self.assertRaises(SystemExit):
                                check_engine("perfttest", "perfttest", [pattern])


if __name__ == "__main__":
    unittest.main()
