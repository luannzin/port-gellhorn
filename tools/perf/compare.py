#!/usr/bin/env python3
"""Create a paired benchmark manifest and compare per-frame CSV captures. Stdlib only."""
import argparse
import csv
import json
import math
from pathlib import Path
import statistics

SCENARIOS = ("room", "prologue", "transition")


def percentile(values, q):
    ordered = sorted(values)
    position = (len(ordered) - 1) * q
    lo = math.floor(position)
    hi = math.ceil(position)
    return ordered[lo] + (ordered[hi] - ordered[lo]) * (position - lo)


def initialize(destination):
    destination.mkdir(parents=True, exist_ok=True)
    manifest = destination / "manifest.json"
    if manifest.exists():
        raise ValueError(f"refusing to overwrite {manifest}")
    runs = []
    for scenario in SCENARIOS:
        (destination / scenario).mkdir(exist_ok=True)
        for pair in range(1, 6):
            order = ("baseline", "candidate") if pair % 2 else ("candidate", "baseline")
            for variant in order:
                runs.append({"scenario": scenario, "pair": pair, "variant": variant,
                             "csv": f"{scenario}/{pair:02d}-{variant}.csv",
                             "process_id": None, "swap_chain": None,
                             "visual_ok": None, "notes": ""})
    data = {"version": 1, "duration_seconds": 60, "skip_seconds": 0,
            "frame_column": "MsBetweenPresents",
            "environment": {"hardware": "", "driver": "", "game_build": "",
                            "baseline_sha256": "", "candidate_sha256": "",
                            "settings": "", "scene_instructions": dict.fromkeys(SCENARIOS, "")},
            "runs": runs}
    manifest.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    return manifest


def read_frames(path, column, duration_seconds, skip_seconds=0, process_id=None, swap_chain=None):
    """Use complete frame intervals within the requested window; never average FPS rows."""
    values = []
    with path.open(newline="", encoding="utf-8-sig") as stream:
        reader = csv.DictReader(stream)
        if not reader.fieldnames or column not in reader.fieldnames:
            raise ValueError(f"{path}: missing per-frame column {column!r}")
        if process_id is not None and "ProcessID" not in reader.fieldnames:
            raise ValueError(f"{path}: ProcessID required for process filtering")
        if swap_chain is not None and "SwapChainAddress" not in reader.fieldnames:
            raise ValueError(f"{path}: SwapChainAddress required for swap-chain filtering")
        seen = set()
        chains = set()
        for row_number, row in enumerate(reader, 2):
            pid = row.get("ProcessID")
            if process_id is not None and pid != str(process_id):
                continue
            chain = row.get("SwapChainAddress")
            if swap_chain is not None and chain != str(swap_chain):
                continue
            if pid is not None:
                seen.add(pid)
                if len(seen) > 1:
                    raise ValueError(f"{path}: multiple processes; set process_id in manifest")
            if chain is not None:
                chains.add(chain)
                if len(chains) > 1:
                    raise ValueError(f"{path}: multiple swap chains; set swap_chain in manifest")
            try:
                value = float(row[column])
            except (ValueError, TypeError) as error:
                raise ValueError(f"{path}:{row_number}: invalid frame interval") from error
            # PresentMon can report no preceding interval on the first row.
            if value == 0 and not values:
                continue
            if not math.isfinite(value) or value <= 0:
                raise ValueError(f"{path}:{row_number}: interval must be positive and finite")
            values.append(value)
    limit = (skip_seconds + duration_seconds) * 1000
    if sum(values) < limit:
        raise ValueError(f"{path}: capture shorter than requested window ({limit / 1000:g}s)")
    elapsed = 0.0
    kept = []
    for value in values:
        start = elapsed
        elapsed += value
        if start >= skip_seconds * 1000 and elapsed <= limit:
            kept.append(value)
        if elapsed >= limit:
            break
    if not kept:
        raise ValueError(f"{path}: no complete frames in window")
    return kept


def summarize(values):
    return {"frames": len(values), "median_ms": statistics.median(values),
            "p99_ms": percentile(values, .99), "fps": 1000 * len(values) / sum(values)}


def compare(path):
    manifest = json.loads(path.read_text(encoding="utf-8"))
    if manifest["version"] != 1:
        raise ValueError("unsupported manifest version")
    duration = manifest["duration_seconds"]
    skip = manifest["skip_seconds"]
    if not math.isfinite(duration) or duration < 60 or not math.isfinite(skip) or skip < 0:
        raise ValueError("duration must be at least 60 seconds and skip must be nonnegative")
    groups = {}
    for run in manifest["runs"]:
        scenario, pair, variant = run["scenario"], run["pair"], run["variant"]
        if scenario not in SCENARIOS or pair not in range(1, 6) or variant not in ("baseline", "candidate"):
            raise ValueError("invalid scenario, pair or variant")
        key = (scenario, pair)
        variants = groups.setdefault(key, {})
        if variant in variants:
            raise ValueError(f"duplicate run: {key} {variant}")
        values = read_frames(path.parent / run["csv"], manifest["frame_column"],
                             duration, skip, run.get("process_id"), run.get("swap_chain"))
        variants[variant] = (summarize(values), run.get("visual_ok") is True)
    expected = {(scene, pair) for scene in SCENARIOS for pair in range(1, 6)}
    if set(groups) != expected or any(set(v) != {"baseline", "candidate"} for v in groups.values()):
        raise ValueError("need five complete baseline/candidate pairs for each scenario")
    scenes = {}
    for scenario in SCENARIOS:
        pairs = [groups[(scenario, i)] for i in range(1, 6)]
        results = {}
        for metric in ("median_ms", "p99_ms"):
            baseline = [p["baseline"][0][metric] for p in pairs]
            candidate = [p["candidate"][0][metric] for p in pairs]
            gains = [100 * (a - b) / a for a, b in zip(baseline, candidate)]
            # Conservative observed spread, not a confidence interval.
            center = statistics.median(baseline)
            spread = 100 * (max(baseline) - min(baseline)) / center
            results[metric] = {"baseline": center, "candidate": statistics.median(candidate),
                               "paired_gain_percent": gains,
                               "median_gain_percent": statistics.median(gains),
                               "baseline_spread_percent": spread,
                               "repeatable_gain": min(gains) >= 3 and statistics.median(gains) > spread}
        results["visual_checked"] = all(ok for p in pairs for _, ok in p.values())
        results["fps"] = {v: statistics.median(p[v][0]["fps"] for p in pairs)
                          for v in ("baseline", "candidate")}
        scenes[scenario] = results
    env = manifest.get("environment", {})
    metadata_complete = all(env.get(k) for k in ("hardware", "driver", "game_build",
                            "baseline_sha256", "candidate_sha256", "settings")) and all(
                            env.get("scene_instructions", {}).get(s) for s in SCENARIOS)
    gain = any(s[m]["repeatable_gain"] for s in scenes.values() for m in ("median_ms", "p99_ms"))
    no_regression = all(min(s[m]["paired_gain_percent"]) > -3
                        for s in scenes.values() for m in ("median_ms", "p99_ms"))
    return {"scenarios": scenes, "metadata_complete": metadata_complete,
            "eligible_for_review": metadata_complete and gain and no_regression
                                   and all(s["visual_checked"] for s in scenes.values()),
            "note": "Observed paired results, not statistical significance. Review memory, GPU timings and correctness separately."}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("init").add_argument("directory", type=Path)
    sub.add_parser("compare").add_argument("manifest", type=Path)
    args = parser.parse_args()
    try:
        if args.command == "init":
            print(initialize(args.directory))
        else:
            print(json.dumps(compare(args.manifest), indent=2, allow_nan=False))
    except (ValueError, KeyError, TypeError, OSError) as error:
        parser.exit(1, f"error: {error}\n")


if __name__ == "__main__":
    main()
