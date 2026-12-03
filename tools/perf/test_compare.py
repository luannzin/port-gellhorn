import csv
import json
from pathlib import Path
import tempfile
import unittest

from compare import compare, initialize, percentile, read_frames, summarize


class ComparisonTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)

    def capture(self, name="frames.csv", values=None, pids=None):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("w", newline="", encoding="utf-8") as stream:
            writer = csv.writer(stream)
            writer.writerow(["ProcessID", "MsBetweenPresents"])
            values = values if values is not None else [50] * 1200
            for i, value in enumerate(values):
                writer.writerow([pids[i] if pids else 123, value])
        return path

    def complete_manifest(self, candidate_ms=45):
        path = initialize(self.root)
        data = json.loads(path.read_text())
        for key in data["environment"]:
            if key != "scene_instructions":
                data["environment"][key] = "recorded"
        data["environment"]["scene_instructions"] = dict.fromkeys(("room", "prologue", "transition"), "fixed route")
        for run in data["runs"]:
            ms = 50 if run["variant"] == "baseline" else candidate_ms
            self.capture(run["csv"], [ms] * math_ceil_frames(ms))
            run["visual_ok"] = True
        path.write_text(json.dumps(data))
        return path, data

    def test_schedule_has_five_alternating_pairs_per_scene_and_no_overwrite(self):
        path = initialize(self.root)
        runs = json.loads(path.read_text())["runs"]
        self.assertEqual(len(runs), 30)
        self.assertEqual([r["variant"] for r in runs[:4]], ["baseline", "candidate", "candidate", "baseline"])
        with self.assertRaises(ValueError):
            initialize(self.root)

    def test_p99_detects_stutters_and_fps_is_not_average_instantaneous_fps(self):
        result = summarize([10] * 98 + [100, 200])
        self.assertGreater(result["p99_ms"], 100)
        self.assertEqual(result["fps"], 100000 / 1280)
        self.assertEqual(percentile([10, 20], .5), 15)

    def test_zeros_only_at_start_and_window_skips_warmup(self):
        path = self.capture(values=[0] + [50] * 1220)
        self.assertEqual(len(read_frames(path, "MsBetweenPresents", 60, 1)), 1200)
        path = self.capture(values=[50, 0] + [50] * 1200)
        with self.assertRaises(ValueError):
            read_frames(path, "MsBetweenPresents", 60)

    def test_invalid_short_and_missing_captures_fail(self):
        for values in ([50], [float("nan")] * 1300, [-1] * 1300):
            with self.assertRaises(ValueError):
                read_frames(self.capture(values=values), "MsBetweenPresents", 60)
        with self.assertRaises(ValueError):
            read_frames(self.capture(), "FPS", 60)

    def test_process_filter_is_required_for_mixed_processes(self):
        path = self.capture(values=[50] * 2400, pids=[123, 456] * 1200)
        with self.assertRaises(ValueError):
            read_frames(path, "MsBetweenPresents", 60)
        self.assertEqual(len(read_frames(path, "MsBetweenPresents", 60, process_id=123)), 1200)

    def test_swap_chain_filter_prevents_counting_two_streams_as_one(self):
        path = self.root / "chains.csv"
        with path.open("w", newline="", encoding="utf-8") as stream:
            writer = csv.writer(stream)
            writer.writerow(["ProcessID", "SwapChainAddress", "MsBetweenPresents"])
            for _ in range(1200):
                writer.writerow([123, "0x1", 50])
                writer.writerow([123, "0x2", 10])
        with self.assertRaises(ValueError):
            read_frames(path, "MsBetweenPresents", 60)
        self.assertEqual(len(read_frames(path, "MsBetweenPresents", 60, swap_chain="0x1")), 1200)

    def test_repeatable_gain_requires_visual_review_and_metadata(self):
        path, data = self.complete_manifest()
        result = compare(path)
        self.assertTrue(result["eligible_for_review"])
        data["runs"][0]["visual_ok"] = None
        path.write_text(json.dumps(data))
        self.assertFalse(compare(path)["eligible_for_review"])
        data["runs"][0]["visual_ok"] = True
        data["environment"]["driver"] = ""
        path.write_text(json.dumps(data))
        self.assertFalse(compare(path)["eligible_for_review"])

    def test_small_improvements_do_not_qualify(self):
        path, data = self.complete_manifest(candidate_ms=49.5)
        self.assertFalse(compare(path)["eligible_for_review"])

    def test_one_regression_blocks_otherwise_repeatable_gains(self):
        path, data = self.complete_manifest()
        self.assertTrue(compare(path)["eligible_for_review"])
        run = next(r for r in data["runs"] if r["variant"] == "candidate")
        self.capture(run["csv"], [55] * 1100)
        self.assertFalse(compare(path)["eligible_for_review"])

    def test_reference_variation_is_reported_as_noise_not_significance(self):
        path, data = self.complete_manifest()
        run = next(r for r in data["runs"] if r["variant"] == "baseline")
        self.capture(run["csv"], [60] * 1000)
        room = compare(path)["scenarios"]["room"]["median_ms"]
        self.assertEqual(room["baseline_spread_percent"], 20)
        self.assertFalse(room["repeatable_gain"])

    def test_missing_or_duplicate_pair_is_rejected(self):
        path, data = self.complete_manifest()
        data["runs"].pop()
        path.write_text(json.dumps(data))
        with self.assertRaises(ValueError):
            compare(path)
        data["runs"].append(data["runs"][0])
        path.write_text(json.dumps(data))
        with self.assertRaises(ValueError):
            compare(path)

    def test_invalid_measurement_window_is_rejected(self):
        path = initialize(self.root)
        data = json.loads(path.read_text())
        data["duration_seconds"] = 1
        path.write_text(json.dumps(data))
        with self.assertRaises(ValueError):
            compare(path)


def math_ceil_frames(ms):
    import math
    return math.ceil(60000 / ms)


if __name__ == "__main__":
    unittest.main()
