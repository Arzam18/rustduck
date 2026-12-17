import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import runner_budget as rb  # noqa: E402


def job(name, status):
    return {"name": name, "status": status}


class WaveTests(unittest.TestCase):
    def test_full_width_when_free(self):
        self.assertEqual(rb.size_wave(18, 6, 18), (18, 6))
        self.assertEqual(rb.size_wave(18, 6, 30), (18, 6))

    def test_shrinks_and_stretches_rounds(self):
        # 12 free: 18 x 6 = 108 pairs -> 12 shards x 9 rounds (108 pairs)
        self.assertEqual(rb.size_wave(18, 6, 12), (12, 9))
        # 7 free: 108 pairs would need 16 rounds; capped at 2x -> 12 (84 pairs)
        self.assertEqual(rb.size_wave(18, 6, 7), (7, 6 * rb.MAX_STRETCH))

    def test_floor_and_stretch_cap(self):
        shards, rounds = rb.size_wave(18, 6, 1)
        self.assertEqual(shards, rb.MIN_SHARDS)
        self.assertEqual(rounds, 6 * rb.MAX_STRETCH)

    def test_never_fewer_rounds(self):
        self.assertEqual(rb.size_wave(4, 10, 2), (4, 10))


class WidthTests(unittest.TestCase):
    def test_counts_unfinished_jobs(self):
        jobs = [job("plan", "completed"), job("shard 0", "in_progress"), job("shard 1", "queued"),
                job("shard 2", "completed"), job("merge", "queued")]
        self.assertEqual(rb.run_width("spsa.yml", jobs), 3)

    def test_declared_before_matrix_expands(self):
        self.assertEqual(rb.run_width("spsa.yml", [job("plan", "in_progress")]), rb.DECLARED["spsa.yml"])
        self.assertEqual(rb.run_width("other.yml", [job("plan", "in_progress")]), 1)

    def test_run_without_jobs_holds_nothing(self):
        self.assertEqual(rb.run_width("sprt.yml", []), 0)

    def test_held_by_others_skips_self_and_reserved(self):
        runs = [{"id": 1, "path": ".github/workflows/spsa.yml", "status": "in_progress"},
                {"id": 2, "path": ".github/workflows/sprt.yml", "status": "in_progress"},
                {"id": 3, "path": ".github/workflows/queue.yml", "status": "in_progress"},
                {"id": 4, "path": ".github/workflows/datagen.yml", "status": "in_progress"}]
        jobs = {1: [job("shard %d" % i, "in_progress") for i in range(12)],
                2: [job("shard 0", "in_progress")], 3: [job("run", "in_progress")],
                4: [job("shard 0", "in_progress")]}
        used, who = rb.held_by_others(runs, jobs.get, exclude_run=2)
        self.assertEqual(used, 12)
        self.assertEqual(len(who), 1)


if __name__ == "__main__":
    unittest.main()
