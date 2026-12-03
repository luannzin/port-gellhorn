# Performance experiments

These tools compare real frame intervals. They do not start the game, download a capture tool, change saves or
claim a game FPS gain from a CPU microbenchmark. The engine remains pinned to the commit in `setup.ps1`.

## Build and validate

Prepare `base/` with `setup.ps1` on Windows. If it already contains the previous patch, the setup script cannot
apply a changed patch over it: preserve any local engine edits, reverse the previous patch with `git apply -R`,
then apply the new patch. Alternatively use a fresh checkout of the pinned commit. Do not reset a working tree
containing edits you want to keep.

From `base/`, with the project's Rust toolchain and Visual Studio C++ tools:

```powershell
cargo test --locked -p victory-gpu card_index::tests
cargo test --locked -p victory-gpu --features diagnostics perf_probes::tests
cargo test --locked -p victory-gpu --features diagnostics
cargo build --locked --release -p victory
cargo build --locked --profile diag -p victory --features diagnostics
```

Tests requiring a device can skip when no suitable device is available. A CI pass is not RX 7600 validation.
From `launcher/`, run `cargo test --locked` as well, including the preset/script integration test when `base/`
is available. This work does not change the preset or the shader translator, so it does not itself invalidate
translated shaders; warm any missing pipelines before measuring.

## Lookup experiment

`VICTORY_CARD_INDEX=1` enables the new identity lookup; `0` or unset uses the original scan. It works in release
and diagnostic builds, is read once at startup and requires a restart to change. The index is used only with
at least 256 declared entries and a declared × looked product of at least 131,072. Smaller cases keep scanning.
Scratch capacity is reused per thread, with no shared lock and no retained `Arc` owners.

Compare the same new binary with the switch off and on first. This isolates the lookup from other code and
compiler changes. Record the binary hash and both sets of variables in the manifest. Do not enable it in the
shipping preset until the game measurements pass.

From the repository root, a standalone CPU benchmark needs no Cargo dependencies:

```powershell
rustc --edition 2024 -O tools/perf/card-index-bench.rs -o perf-runs/card-index-bench.exe
./perf-runs/card-index-bench.exe > perf-runs/card-index.csv
```

Create `perf-runs/` first using the next command. The benchmark includes building/clearing the reused table,
queries with hits, misses and mixtures, and small-list fallback. It uses synthetic aligned identities, not a
captured game workload. Its ratios are lookup costs, not FPS predictions or proof of a crossover on another CPU.

## Paired game measurements

From the repository root, with Python 3.10 or newer:

```powershell
python tools/perf/compare.py init perf-runs
```

The manifest schedules five alternating baseline/candidate pairs for each of three scenarios. Fill in hardware,
driver, game build, binary SHA-256 values, exact settings and scene instructions. Each run names its expected CSV.
Capture at least 60 seconds of per-frame intervals with an external tool such as PresentMon, starting at the same
point after warm-up. Import existing captures; these scripts do not invoke PresentMon or depend on its CLI version.

Use the same Series S profile, 1280×720 rendering, 1920×1080 output, camera, save and background workload. For
performance comparisons, disable frame generation and the game's and driver's frame caps in both variants. From
`base/`, an example using the existing launch script is:

```powershell
./scripts/play-rx7600.ps1 -Build release -Exe 'D:\game\game_scarlett_master.exe' -Log -More @{
    VICTORY_CARD_INDEX = '0'
    VICTORY_FSR_FRAMEGEN = '0'
    VICTORY_FRAME_INTERVAL_MS = '0'
    VICTORY_TITLE_FPS = 'off'
}
```

Repeat with `VICTORY_CARD_INDEX = '1'`. Retain the other launch arguments used for the baseline. Check the startup
log to confirm the effective resolution, frame generation and caps. Capture only gameplay, not menus or warm-up.

- `room`: stand at a fixed save position and camera; record both in the manifest.
- `prologue`: restart from the same point and measure the same 60-second cutscene segment.
- `transition`: repeat the same route and trigger, including the load; restore the same starting state each run.

The CSV must have one positive millisecond interval per real game frame. The default column is
`MsBetweenPresents`; change `frame_column` for another exporter, such as a normalized `frame_ms` column. Do not
provide sampled FPS, generated-frame/display intervals, multiple swap chains mixed together or one-second log
averages. Set `process_id` and `swap_chain` for each run if the CSV includes other processes or swap chains.
An initial zero interval is ignored; other invalid intervals fail validation. `skip_seconds` can exclude a
known warm-up prefix, but every capture must still cover the complete requested window.

Record submission CPU time, GPU time, RAM and VRAM separately in each run's `notes`, together with device errors
and capture-tool version. Use the existing engine logs for memory and submission counters. Take GPU timestamps
in a separate diagnostic run: do not compare a heavily instrumented run against a plain release run.

Set `visual_ok` to `true` only after checking characters, animation, skin/clothing, lighting, audio and transitions.
Leave it null when unreviewed and use false on a defect. Finally:

```powershell
python tools/perf/compare.py compare perf-runs/manifest.json > perf-runs/comparison.json
python -m unittest discover -s tools/perf -v
```

The report gives median and p99 frame time, aggregate real FPS and paired improvements per scenario. Its
`eligible_for_review` flag requires complete metadata and visual review, at least one repeatable ≥3% improvement
exceeding the reference runs' observed spread, and no ≥3% regression in any pair's median or p99. This is a
conservative screening rule, not a confidence interval or automatic approval. Review memory, GPU timings and
correctness separately; collect more pairs before promoting a borderline result. The current tool intentionally
requires exactly five complete pairs; additional batches should use a new manifest.

## Find the next bottleneck

In a separate diagnostic run, set `VICTORY_PERF_PROBES=1`. It is off by default and compiled out of release.
The once-per-second `perf_probe` lines report calls, cumulative CPU milliseconds per presented game frame,
maximum call duration, and items per frame. These are approximate counter snapshots across worker threads;
nested metrics overlap and their times must not be added together as frame time.

| Probe | Meaning |
|---|---|
| `texture_table_wait`, `texture_table_held` | Wait and hold time of table walks, including residency sweeps |
| `texture_wait`, `texture_held` | Wait and hold time of the per-resource `hosted_with` lock |
| `texture_create` | CPU creation path inside `hosted_with`, nested in the resource hold time |
| `allocator_wait`, `allocator_held` | Shared allocator pool lock, on take and return |
| `allocator_scan` | CPU search time; items counts entries examined before finding a reusable allocator |
| `clamp_single_record` | CPU command-recording duration; items counts argument records requested |
| `clamp_batch_record` | CPU Dispatch-call duration; items counts thread groups, not active jobs or GPU time |

The existing write-watch log already reports kernel query cost and expensive ranges. The existing
`VICTORY_GPU_TIMING=1` gives actual GPU command timings but can greatly perturb the frame rate.

Only proceed with synchronization changes after these measurements:

1. Texture creation: distinguish the per-resource mutex from the global table held by the sweep. Moving creation
   outside one lock does not release the other. Establish lifetime and invalidation rules before introducing
   reservations or releasing either lock.
2. Write watch: the kernel answer buffer is already thread-local and reused; the submission already shares
   answers through `ask_once` and its journal. Preserve generation, reset and write-notification semantics.
3. Allocators: change reclamation only if scan/lock costs matter; reference ownership currently prevents a reset
   while commands still use the allocator.
4. Clamps: besides sanitizing arguments, they charge a mutable per-command-list budget. Equal source bytes alone
   do not make two checks interchangeable. Prove budget behavior as well as buffer dependencies before caching.

After accepting an optimization, validate again with the normal cap and frame generation. Record successful and
discarded experiments in `RESEARCH.md`; do not include game captures, saves or local paths in commits.
