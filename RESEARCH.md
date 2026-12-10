# Research notes: GTA VI console-to-PC layer on an RX 7600

Checked on 2026-12-01. Projects in this space appear and disappear daily, so re-check
status before relying on any line here.

## 1. Goal

Run our own Xbox Series X|S dump of GTA VI on this PC through a compatibility layer, and
make it as stable and as fast as this hardware allows.

- **Base:** [ReTerryDavis/ReVIctory](https://github.com/ReTerryDavis/ReVIctory), in `base/`.
- **Reference:** [lobomfz/VIctory-xmem](https://github.com/lobomfz/VIctory-xmem), in `reference/xmem/`.

## 2. Target machine (measured 2026-12-01)

| Part | Value | Why it matters |
|---|---|---|
| GPU | AMD Radeon RX 7600, 8 GB, RDNA3, driver 32.0.31041.1004 (32.0.32029.2010 since 2026-12-05) | Native wave64 and mesh shaders, so the GPU qualifies. 8 GB forces the Series S profile. FSR 4 is RDNA4 only, so use FSR 3.1. |
| GPU link | PCIe 3.0 x8 to the CPU | The card reports Gen4 x8, but that is the link to AMD's switch on the card; Xeon E5 v4 root ports are Gen3. About 7.9 GB/s, so every CPU-to-GPU copy is expensive. |
| BAR | 256 MB window at `0xE0000000`, no Resizable BAR; since 2026-12-05 Resizable BAR on, 8 GB | All VRAM CPU-visible to the driver, but no D3D12 GPU upload heaps on Windows 10 (see section 11). |
| CPU | Intel Xeon E5-2680 v4, 14 cores / 28 threads, AVX2 | Meets the AVX2 requirement. Single-thread speed is weak (see 5.4). |
| RAM | 16 GB (15.8 GB usable) | ReVIctory asks for 32 GB minimum and recommends 64 GB. |
| Page file | `C:\pagefile.sys`, 6,798 MB | Commit limit is about 22.6 GB, but a run commits about 30 GB (see 5.2). |
| OS | Windows 10 Pro 22H2, build 19045 | The built-in D3D12 runtime stops at Shader Model 6.5 (see 5.1). |
| Board | HUANANZHI X99-QD4 | No Resizable BAR option in the stock BIOS. |
| Other | Parsec Virtual Display Adapter | A second display adapter; see 5.5. |

## 3. Landscape (portwatch-vi.xyz tracker and GitHub, 2026-12-01)

- The tracker's top builds are all gone, removed by DMCA (HTTP 451) or GitHub ToS takedowns
  between Nov 25 and Dec 1: VIctory (Marvisak), VIctory-NVIDIA, Belobug, DexNom, AvatarManz
  and victory-fork.
- Take-Two's notice [2026-12-01-take-two-6](https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-6.md)
  disabled Marvisak/VIctory and its whole fork network (about 2.7k repositories). It also
  listed copies that were not GitHub forks, by URL. Earlier, on Nov 24, the Leonida network
  (3,007 repositories) was removed.
- Many tracker entries are copies, empty repositories or self-reported claims.

| Repository | Built on | Platform | Best reported result | Status |
|---|---|---|---|---|
| ReTerryDavis/ReVIctory | VIctory, through fxceless and the 7900 XTX fork | Windows, D3D12 | 25–30 fps while driving, Series X profile, on an RX 9070 XT 16 GB, Ryzen 9 9950X3D and 64 GB RAM (self-reported 2026-11-29) | Public, last push 2026-11-30, 388 stars. **Our base.** |
| lobomfz/VIctory-xmem | VIctory | Linux only: Wine, vkd3d-proton and a patched Mesa/RADV | About 44 fps at 1080p, Series X profile, ray tracing off, on an RX 9070 XT and Ryzen 9 5950X (self-reported 2026-11-27) | Public and very active (pull requests merged 2026-12-01), 814 stars. **Our reference.** |
| xcl-dev/xcl | Its own code; lists VIctory in THIRD_PARTY | Windows, D3D12 | GTA VI world visible at about 5 fps; use the `amd-dev` branch on AMD | Public, 8,955 stars. Fallback: a general-purpose layer that handles the Agility SDK on Windows 10. |
| WarmMilkCodes/crimson-layer | VIctory (earlier XCL) | Windows | Prologue at 2–5 fps on an RX 6600 XT 8 GB in Series S mode | Public, 0 stars. The closest hardware match; good notes for 8 GB cards. |
| Marvisak/VIctory and its forks | – | – | – | Removed 2026-12-01; cannot be forked. |
| ProjectLeonida/mandy ("Leonida Continued") | VIctory and its forks, as `d3d12/` | Windows, D3D12 | 16–18 fps standing on an RTX 4060 Ti 16 GB, Ryzen 5 7600X and 32 GB; 14–16 fps walking downtown on an RX 6800 (Series X profile, its own numbers of 2026-11-29 and 30) | Public, 4,458 stars on 2026-12-02 (seen on trendshift.io). Worth reading for `LEONIDA_INDEX_HEAP_SPANS` (the heap's buffer spans kept indexed as slots change: about 5 ms a frame walking on the RX 6800), motion blur off by default, and the game's 30 fps cap lifted. |

## 4. Why ReVIctory is the base

- It runs natively on Windows with D3D12, and this PC runs Windows 10 with no Linux and no WSL.
- It is the most complete version on Windows:
  - a launcher, the Series S profile, and FSR 3.1 with frame generation;
  - the `-Safe` fallback and a software page table for streaming;
  - a VRAM policy driven by the budget Windows reports: evict above 85%, load up to 93%,
    and fewer mip levels above 89%;
  - the F3 HUD and F1 menu, a diag build, and frame capture with replay.
- It blocks committing game data in two ways: `.gitignore`, and `.githooks/pre-commit`,
  which runs `cargo xtask policy` (see `docs/asset-policy.md`).
- It ships the AMD FidelityFX 2.4.0 DLLs (MIT license) in `bin/fidelityfx-2.4.0`.
- It detects the Windows 10 runtime problem and logs it clearly (see 5.1).

## 5. Blockers on this PC (fix before the first run)

### 5.1 Windows 10 D3D12 runtime: no pipelines at all

Verified in source:

- `crates/victory-gpu/src/pipeline/host.rs` (`runtime_refuses`): "Windows 10's in-box runtime
  stops at shader model 6.5 and refuses the directly indexed heap flags with 'Unsupported
  bit-flag set', so every host pipeline is refused there."
- `crates/victory-gpu/src/host.rs` logs the same thing at device creation (upstream issue #168).

ReVIctory does not load the Agility SDK itself. Its source has no `D3D12SDKVersion` or
`D3D12SDKPath` export and does not use `ID3D12SDKConfiguration`.

Options:

1. **Load the Agility SDK from `victory.exe`.** Export `D3D12SDKVersion` and `D3D12SDKPath`
   from the exe and place `D3D12Core.dll` in a `D3D12\` folder next to it, or use
   `ID3D12SDKConfiguration1::CreateDeviceFactory`. XCL already runs this way on Windows 10
   22H2 (KB5029331 or later); see its README.
2. **Upgrade to Windows 11.**

Option 1 is our first code change.

### 5.2 Memory commit

The commit limit is 16 GB of RAM plus the 6.8 GB page file, about 22.6 GB. ReVIctory says
"each copy of the game commits about 30 GB", and crimson-layer measured about 35 GB for a run
in the world.

- **Stopgap:** a fixed page file of about 48 GB on an SSD (System Properties → Advanced →
  Performance → Virtual memory).
- **Real fix:** 32 GB of RAM or more.

### 5.3 8 GB of VRAM

- The Series S profile is mandatory. Crimson-layer reports that Series X mode on 8 GB cards
  loses the GPU within seconds of the world starting.
- In Series S mode, crimson-layer also lost the GPU with the console's own upscaler, so use
  the PC upscaler: `-Fsr3 performance`.

### 5.4 CPU (estimate, not measured)

ReVIctory's submit thread takes 25–35 ms per frame on a 9950X3D. Broadwell-EP single-thread
speed is roughly 2–2.5 times slower, so expect 60–80 ms. That limits us to about 12–16 fps
until the submit thread's work is cut or spread across threads. Expect the CPU to be the limit.

### 5.5 Adapter selection

The Parsec Virtual Display Adapter is a second display adapter. If the wrong one is used, set
`VICTORY_D3D12_ADAPTER=AMD`.

### 5.6 Long paths

Windows' 260-character path limit broke the first clone into this deep folder. Both clones use
`core.longpaths=true`. For builds, keep the cargo output short, for example
`CARGO_TARGET_DIR=C:\vt` (crimson-layer's README: a deep path breaks one dependency's build),
or move the project to a short folder.

## 6. Why xmem is a reference, not a base

- **Its speed comes from a driver feature.**
  - `patches/mesa.patch` (75 KB) adds about 1,400 lines to RADV's amdgpu winsys.
  - It creates a private Vulkan structure, `VkMemoryAliasInfoRADV` (sType `1000999001`,
    header `src/amd/vulkan/radv_um.h`).
  - That structure maps a GPU buffer's pages at the game's own CPU addresses. CPU and GPU
    then share one copy, like the console's unified memory, and the driver moves pages
    between VRAM and system RAM.
- **xmem's GPU crate is built on that feature.** `crates/victory-gpu/src/um.rs` (1,868 lines)
  and `um/residency.rs` are called from 189 places in 20 files. There is no path without the
  patched driver; `VICTORY_PAGES=0` still uses it.
- **Windows has no equivalent.** AMD's Windows driver is closed, and neither D3D12 nor Vulkan
  on Windows can place GPU memory at a chosen CPU address. The closest options don't fit:
  - `ID3D12Device3::OpenExistingHeapFromAddress1`: the GPU reads system RAM over PCIe, which
    is slow on our PCIe 3.0 x8 link.
  - GPU upload heaps: these need Resizable BAR and Windows 11; we have the first since 2026-12-05, not the second.
- **The other patches are also for the Linux/Wine stack only:**
  - `vkd3d.patch`: descriptor copies, and it always allows large descriptor heaps (upstream
    only allows them with Resizable BAR);
  - `vkd3d.dxil-spirv.patch`: ray-tracing opcodes;
  - `wine.patch`: the wineserver looks up memory views in a tree instead of a list.
- **Even on Linux, this PC weakens the trick:** no Resizable BAR, and PCIe 3.0 x8 has about
  1/8 of the bandwidth of the test system's PCIe 5.0 x16.

## 7. What to take from xmem

The two histories have diverged; both rewrote `victory-gpu` (ReVIctory 160k lines, xmem 112k),
so we port these by hand, not by cherry-picking commits. Checked in code on 2026-12-01:

| Idea | Location in xmem | Needs the patched driver? | Already in ReVIctory? |
|---|---|---|---|
| `DOM_LOADS` shader pass (bit 128; `VICTORY_SHADER_OPT=191` is the default 63 plus 128) | `crates/victory-shader/src/emit/bitcode/opt.rs` | No | No. ReVIctory has `VICTORY_SHADER_OPT`, but not this pass. |
| Move occupied texture blocks out under VRAM pressure (`VICTORY_POOL_MOVE`) | `crates/victory-gpu/src/resource.rs` | No | No |
| Share GPU-written mip levels with placed views (`VICTORY_PLACED_COPIED`, `VICTORY_KEEP_GPU_WRITTEN`) | `crates/victory-gpu/src/list.rs`, `resource.rs` | No | No |
| Compare an Xbox frame with a recording (`victory replay compare-xbox`) | `apps/victory/src/replay.rs` | No | No. ReVIctory has replay, but not this comparison. |
| Adaptive paging budget from migration time and present intervals (`VICTORY_PAGE_ADAPTIVE`) | `crates/victory-gpu/src/um/residency.rs` | Yes. Rebuild the idea on ReVIctory's `vram.rs` residency instead. | No |
| The GPU reads game memory itself (`VICTORY_CARD_PULL`) | `crates/victory-gpu/src/pull.rs` | Yes | No |

## 8. Risks and rules

- **Legal:**
  - Take-Two's notices cite 17 U.S.C. §106 and section 2.3 of Rockstar's terms of service,
    which forbids reverse engineering.
  - They call "bring your own files" misleading.
  - GitHub did not accept the anti-circumvention claim, but found other claims valid.
  - Projects derived from VIctory are being removed daily. ReVIctory and xmem both credit
    removed repositories and are likely targets.
- **GitHub accounts:** a GitHub fork joins the parent's network and is disabled with it. Each
  takedown counts toward GitHub's repeat-infringer policy for the account. Keep this work
  local unless that risk is accepted.
- **Game files:**
  - Never put game files, dumps or caches inside `base/` or `reference/`.
  - Point `[paths].game_dir` in `base/victory.toml` at a dump outside this project.
  - Use only files from our own console copy; no leaked builds.
- **Binaries:** build from source only. Never run a prebuilt `victory.exe` or a "port" from
  Discord or random repositories; fake GTA VI PC downloads are a common malware lure.

## 9. Next steps as planned before the first build

Kept as written on 2026-12-01. What happened is in section 9a.

1. Raise the page file to a fixed ~48 GB, or install 32 GB of RAM or more (5.2).
2. Install the toolchain: rustup (the version is pinned in `base/rust-toolchain.toml`) and
   Visual Studio Build Tools with "Desktop development with C++".
3. First code change: load the Agility SDK from `victory.exe` (5.1).
4. Build the diag profile, translate the shaders, then warm the used pipelines.
5. First run: Series S, `-Fsr3 performance`, 30 fps cap, `-Log`, F3 HUD. Record the submit
   thread's time, how busy the GPU is, and VRAM use.
6. From those numbers, decide what limits us: CPU (submit thread), GPU or VRAM.
7. Port the ideas in section 7 one at a time, and measure each one.

## 9a. Measured on this PC (2026-12-01)

Diag build of `base/` at 925ac0a plus our changes. Logs are in `%LOCALAPPDATA%\revictory\logs`.

### Done

- **Agility SDK 1.621.0 from `victory.exe`** (`apps/victory/build.rs`, two exported statics in
  `apps/victory/src/main.rs`, DLLs in `base/bin/agility-1.621.0/`, excluded in
  `.git/info/exclude`). Windows 10 19045.2965 accepts it: no "runtime refuses" line, 2,097,152
  views in the heap.
- **Shaders:** 25,985 translated, 0 failed, 358 s.
- **Pipelines:** the first run in the world had none warmed. The driver compiled each new one in
  5.3 s while the game ran, the backlog stayed above 1,000, and draws without a pipeline are
  dropped: the world was black. `play.ps1 -WarmAll` with the game closed made 83,579 in 858 s.
  Always warm before playing.
- **`scripts/play-rx7600.ps1`:** `play.ps1` with the Series S profile and this PC's switches.
- **`cores.rs`:** on a CPU whose cores are all alike, no thread was registered, so
  `VICTORY_LANE_PRIORITY` did nothing and our threads ran under the title's "highest" job
  workers. Threads are now registered and get their priority; no CPU sets are asked for.

### Corrections to the sections above

- 5.3: `-Fsr3` and `-Fsr4K` need Series X mode (`apps/victory/src/run.rs`, `use_fsr`). On
  Series S the title's own FidelityFX DLL upscales 1280x720 to 1920x1080, and it works here.
- 5.2: the page file is system-managed and grew by itself from 6.8 GB to about 28 GB during a
  run. Commit was never the limit. Physical RAM is.
- 5.4: measured, not 60–80 ms guessed: see the table.

### Runs (Series S, standing in the first gameplay area, 4,500–6,000 draws a frame)

| Run | What changed | Result |
|---|---|---|
| 2 (192103) | `play.ps1` defaults, nothing warmed | ~9 fps, black world, 48,000 pages/s paged in, 24 GB private |
| 3 (194617) | Warmed; preset with `VICTORY_WINDOW_KB=1024`, `VICTORY_WINDOW_TAILS=1` | Device lost after 100 s: memory shared with the card 7,424 of 7,449 MB |
| 4 (195128) | Preset without the window switches | **13.4 fps**, 74.8 ms a frame, submit thread 60–65 ms, card 87 % busy, paging quiet |
| 5 (195627) | `settings.xml`: `lodScale` 0.5, `grassLod` 0.4, motion blur and particle shadows off | No change: 12–13 fps, same draws. The console build does not take them |

| 6 (200101) | `VICTORY_OUTPUT=1280x720` | Title crash at world load, `0xC0000094`: its FSR 4 has tables for 1080p output only |
| 7 (200241) | Texture pool 2,048 MB; `VICTORY_ASK_SPREAD` and `VICTORY_SUBMIT_PREP` swapped every 15 s | Median 72–74 ms with or without: the card is the limit (92–95 % busy). Shared memory 5.8 GB, card memory 93 % |
| 9 (201656) | Frame recorder | Capture in `C:\victory-captures\capture-1` (3.7 GB). The recorder crashed at start until fixed (below) |
| 10 (203936) | `VICTORY_GPU_TIMING=1`, `VICTORY_D3D12_DRED=1` | The card's time by pipeline, in game (below). Log kept as `C:\victory-captures\run10-gpu-timing.log` |
| 11 (204336) | Quality levels one step under Series S | **14.5–15.5 fps**, 32,000 list calls a frame, card 93–99 % busy |
| 13 (210150) | Lowest levels that boot; `VICTORY_JOIN_BARRIERS_MORE` swapped | 13.5–14 fps at 5,200 draws: no further gain. The switch costs 3–5 ms a frame |

| 14 (212215) | `VICTORY_LEGACY_MUL=data` shaders; `VICTORY_LIST_PARK=1` (new: a list gives its allocator back at a reset, `host/rec.rs`) | 13.2 fps at 4,700 draws. Card 77–84 % busy (was 92–99 %): the submit thread (66–71 ms) is the limit again. Parking works (173 spare allocators for 1,400 lists) but shared memory stays 5.85 GB: plan item 5 gives nothing |
| 15 (212625) | Windows in card memory: `VICTORY_CARD_WINDOWS_MB=1536`, `VICTORY_VRAM_TARGET_PERCENT=62`, `VICTORY_TEXTURE_ROOM_PERCENT=70`, `VICTORY_POOL_EVACUATE=1` | 12–13.5 fps. Card memory 98 %, card copies 10.7 ms of the submit thread (was 7.0): plan item 4 costs more than it gives |

| 16 (213614) | `VICTORY_ALLOC_WATCHED_KB=1024` (new: blocks of 1 MiB and more from `XMemAllocDefault` are write-watched memory below 2^40, `victory-hle` `xmem.rs`) | **Submit thread 56–59 ms (was 66–71)**, refreshes 13.9 ms (22.8), card copies 2.4 ms (7.0), 14.4–15.5 fps at 4,600 draws. A 21 MB committed buffer in host-heap memory had been compared whole 2.1 times a frame (11.7 ms) |
| 18 (214714) | The same after a restart with the kernel's Meltdown and Spectre mitigations off (`FeatureSettingsOverride=3`; the kernel confirms KVA shadow off) | Submit thread 54–59 ms, 15.2–15.6 fps: within the noise. Plan item 2 gives nothing; the registry values should be removed again |
| 19 (215154) | `VICTORY_LIST_PRIORITY`, `VICTORY_TITLE_FREE`, `VICTORY_LANE_PRIORITY` swapped every 12 s | Lane priority (which the `cores.rs` change made work on this CPU): 66.6 ms median on, 72.1 off. The translators' priority: nothing. The title's threads unpinned: 71.4 on, 67.4 off |

Scenes differ between runs (2,300 to 6,300 draws a frame in the same room), so differences
under about 10 % are not shown by these.

**The recorder with the Agility SDK 1.621.** A command list has one method table while open and
another while closed there, and `Close()` swaps them. The recorder restored its copy only after
`Reset()`, read its state from in front of the runtime's own table after a close, and locked a
mutex in the runtime's code (`list_close`, access violation in `D3D12Core.dll+0x323670`). Fixed in
`crates/victory-gpu/src/replay/hook.rs` (`again` keeps one copy per table and state) and
`record.rs` (`list_close`).

**The replay on this card.** `victory replay` makes every resource of the capture and uses
8.6–9.5 GB of card memory against a 7 GB budget, so its times are not the card's. What it did
show: `CS_ScreenProbes_ActivateRays`, `CS_GatherRaymarchedLocalLightsClassified20` and
`CS_Gather_Classified_11` take 57–71 ms each with buffers on the card over the budget and 1.5 ms
each with `--buffers sysmem`. Their time follows where their data lies.

**The card's time in game (run 10, per frame):** 62.9 ms in the title's commands: dispatches
31.7 ms in 3,185, indirect draws and dispatches 23.3 ms in 4,569, mesh draws 3.4, draws 2.3, alias
copies 1.6. Of 1,317 kinds of work the costliest takes 3.3 ms (`CS_ScreenProbes_ActivateRays`),
the next `CS_Gather_Classified_11` 3.1 and a temporal resolve 2.2; the 35 costliest together
about 30 ms. No pass to cut alone.

What run 4 showed, per frame:

- **Submit thread, 72.6 ms:** asking the write watch 12.7, the lists' steps 41.1 (refreshes
  26.5, our own steps 10.7, preludes 4.6), copies in the card's memory 7.0, title bytes under
  flights' writes 4.3, planning 4.1, heap records 2.9, snapshots 2.7.
- **Translators:** 42,670 list calls, 584 ms over 20 threads. With 12 threads (run 2) lists
  waited 655 ms a frame for a thread; with 20, 4.9 ms.
- **Card:** 87–91 % busy at 13 fps, about 70 ms of work a frame. Card memory at 96 % of its
  6.9 GB budget.
- **Memory:** 21.8 GB private. Shared with the card 6.6–6.7 GB of a 7.45 GB limit (Windows
  allows half the RAM): windows of title memory 3.4 GB, command allocators 1.4 GB (1 MB each,
  1,400 host lists), title buffers' copies 0.8 GB, texture staging 0.45 GB.

### What limits this PC, in order

1. **RAM.** The layer needs about 7 GB of locked shared memory plus an 8 GB working set; 12.5 GB
   are free with everything else closed. The 1 MiB window grid made it worse (4,370 MB of
   windows over 2,402 MB of title memory), so the preset leaves it out.
2. **Submit thread**, 60–75 ms where 33 ms are needed.
3. **Card**, about 63 ms of work a frame, with its memory full and 4 GB of what it reads lying
   in the PC's memory behind PCIe 3.0 x8.

### Seen while playing (2026-12-01, not traced)

- Some characters in the prologue stay in a neutral pose where they should be animated.
- Sound breaks up at 15 fps.
- About 280 draws a frame are left out in the test room for want of a host pipeline that is
  never made (the frame line's "dropped").

Neither of the first two was checked against the switches the preset adds
(`VICTORY_LEGACY_MUL=data`, `VICTORY_ALLOC_WATCHED_KB`, `VICTORY_TITLE_QUALITY`): a run without
each would say whether one of them is the cause.

### Where the plan ended

Items 1, 2, 4 and 5 below were run (runs 14 to 18). Item 1 stays in the preset, the others gave
nothing. The warm for the `data` shaders finished: 88,591 pipelines. 30 rendered frames a second
is no longer the aim: frame generation from outside the layer (item 7) is to show 15 as 30, and
has not been measured.

### State and plan

13–15 fps in the first gameplay room, picture right. 30 fps needs the card's work and the submit
thread's both under 33 ms: about half of each. No switch found does that. Ranked by what it is
expected to give, with how to test it:

| # | What | Expected | Cost, risk | Test |
|---|---|---|---|---|
| 1 | `VICTORY_LEGACY_MUL=data` (docs/card-time.md: fewer tests around the console's legacy products) | 5 % of the card's time | Shaders again (6 min) and a warm (15 min); a wrong pixel where a shader multiplies 0 by an infinity read from memory | Same spot, card busy and frame time |
| 2 | Kernel mitigations for Meltdown and Spectre off (Broadwell has no hardware fix; write-watch askings, protection changes and guard faults are 30–40 ms of system calls a frame over all threads) | 10–20 % of the submit thread | A registry change and a restart. **It weakens the PC's security**: the owner decides, and should not browse untrusted sites with it off | Same run before and after |
| 3 | 32 GB of RAM (two more 8 GB DIMMs make the board's four channels) | Ends the paging at entry and the limit on shared memory (half the RAM); memory bandwidth doubles for the copies the submit thread makes | Hardware | Shared memory budget in the log, refresh times |
| 4 | Windows of title memory read by the card from its own memory (`VICTORY_CARD_WINDOWS_MB`) once textures leave room | Unknown; the replay says the placement of buffers moves single passes by tens of ms | Card memory is at 90 %: needs `VICTORY_VRAM_TARGET_PERCENT` lower and smaller textures | Run 10's timing again |
| 5 | Command allocators returned when a list is reset (1.4–2.1 GB of shared memory, 1 MB a list) | Memory, not time | A change through `host.rs` (lists open lazily) | The memory line's "command memory" |
| 6 | Resizable BAR by a patched BIOS (ReBarUEFI lists X99 boards) and Windows 11, then `VICTORY_WINDOWS_BAR_MB` | 3 ms of 29 on the reference PC; more behind PCIe 3.0 | Flashing the board's firmware can leave it dead | — |
| 7 | Frame generation outside the layer (AMD AFMF 2 in the driver, or Lossless Scaling, which is installed) | 15 fps shown as 30 | Not real frames: at a base of 15 fps, visible ghosts and a frame more of latency | By eye |

## 9b. Sound, frame generation, console instructions (2026-12-02)

The owner played borderless at 12–20 fps with Lossless Scaling's 2x frame generation, above 30
shown most of the time. Four problems remained: sound that crackles and drags, wrong light and
air, characters that stand still in a neutral pose through the prologue's cutscene, and marks on
the player character. This section covers what I measured and changed for the first one, and
what is set up for the others.

### Sound: the title's mixer runs out of processor

I added a line to the log every ten seconds (`audio pace`, `victory-hle` `dsp.rs`). It counts the
gaps between two DSP blocks of a stream by size (a block is 1,024 frames, 21.3 ms) and the
mixer thread's waits. It also gives that thread's share of a processor, counted in cycles,
because the system's thread times miss a thread that works a millisecond and sleeps.

Run play-20261202-003320 booted into the world without input (Series S, PC FSR quality with FSR
frame generation). The mixer is one thread, already at priority 15. It waits on an event with no
time limit, 25 to 170 times a second, and decodes the Opus packets it queues on the same thread
(the layer decodes them when they are queued). Over 24 windows:

| Mixer thread busy | Opus decoding on it | Sound against real time |
|---|---|---|
| 56 % (main menu) | 205 ms a second | 97 % |
| 66–73 % | 170–200 ms a second | 98–99 % |
| 79–84 % | 265–330 ms a second | 72–94 % |
| 94–96 % | 350–375 ms a second | 68–75 % |

The thread is short of processor time, and our Opus decoding is the part that grows. Two
switches I tried in the same run did nothing, as the reviewer of the plan expected:

- `VICTORY_AUDIO_BOOST=1` raises the threads that feed the audio units to time critical. The
  mixer was at 15 already ("was=15" in the log).
- `VICTORY_PRECISE_WAITS=1` ends the title's waits of 2 to 50 ms on a high-resolution timer. The
  mixer's waits have no time limit, so it never applies to them.

I took both out of the code again afterwards, with the count of the mixer's waits: they hooked
every wait of every title thread for no measured gain.

The fix to test is `VICTORY_APU_ASYNC=1`. Packets are decoded on a worker thread of the
connection's own, as the console's decoder works beside the title, and results still come in the
order of their commands; one not decoded yet answers "pending", which the title polls for. Other ports did the
same (VIctory-xmem PR #155 and issue #137, El1xr PR #407). One packet's samples no longer take a
new 46 KB block each.

Run play-20261202-005820 booted into the prologue without input and swapped it every 20 s
(`VICTORY_AB`), 21 windows of ten seconds through the cutscene:

| | Mixer thread busy | Sound against real time |
|---|---|---|
| Decoding on the mixer | 62–95 % | 68–100 %; 78 % and 68 % at 390–415 ms of decoding a second |
| Decoding on its own thread | 36–88 % | 92–100 %; 98 % and 97 % at 310–440 ms of decoding a second |

Two windows (one each side) had a stream that was silent for 21 and 117 s between shots, which
pulls their mean gap down; they are left out above. The title never asked for a result still being
decoded. `VICTORY_APU_ASYNC` is on by default now (`0` turns it off). Nobody has listened to it
yet.

### Console instructions

`extrq` and `insertq` (SSE4a, AMD only) were emulated in an exception handler on every pass. The
first fault at an immediate form now replaces it with a jump to plain code, as foxhound PR #386
does. In run 003320: 0 such faults a second, 12 places replaced. I also fixed three races the
review found: a thread that faulted on bytes another thread was replacing could crash, the
instruction was decoded from bytes that could change under it, and a failed patch used up stub
memory.

### FSR frame generation on Series S

ReVIctory PR #11 (series-s-fsr-hudless, by SAVillena) is applied: the PC FSR and FSR 3.1.6 frame
generation run with the Series S profile, and the HUD is kept out of the made frames, since on
Series S the title draws its UI on a display plane of its own. Run 003320: 19 of 19 frames
generated, 19 with the HUD-less picture, 30 shown from 15. Start it with `-Fsr4K quality
-FrameGen`; the DLLs are in `bin\fidelityfx-2.4.0`.

Over the whole of run 003320 the log's frame line gave 15 to 20 rendered frames a second through
the cutscene and the first rooms, up to 23, with dips to 9 to 13 when a new place streamed in. The
owner's overlay showed 35 and 38 frames a second in the cutscene with frame generation.

### Still open

- **Neutral poses in the prologue's cutscene.** The owner says the characters stand still in a
  neutral pose (not a T-pose). Nothing is dropped for want of a pipeline in that scene. In run
  005820 the characters moved: the guard holds the cell door, the counsellor gestures with her
  pen, frames apart. So the poses did not reproduce with the preset and this build; the run did
  not change `VICTORY_ALLOC_WATCHED_KB`, `VICTORY_LEGACY_MUL` or `VICTORY_TITLE_QUALITY`. In the
  owner's run play-20261202-011800 (outside limiter at 30 shown, 15.0 rendered) Lucia stood up
  from her chair in the interview and then stayed in her idle animation. See 9c.
- **Light and air.** The owner's two screenshots of the cutscene (the interview room, lamp on the
  desk) show soft bright halos around Lucia, the phone and the flag, about 50 to 70 pixels wide at
  1080p, a dark blotch in the lamp's beam, and a fine dot pattern on the back wall. The title ray
  traces its indirect light and its lamps' shadows in compute shaders of its own
  (`base/docs/fork-ray-tracing.md`); with ReVIctory's structure builder off every ray misses, and
  the stand-in (`VICTORY_AMBIENT=0.8` in the preset) fills in an estimate from the screen. Its
  bound on the alpha light froxels (`VICTORY_AMBIENT_ALPHA`, default 2) caps each froxel column
  by the estimate seen there. The froxels are 32 by 16 by 64, so a column is 40 by 45 pixels of
  the 1280x720 picture: a lit face raises the cap of the columns around it, and the lamp's beam
  in front of the dark ceiling is cut to twice the ceiling's light. That fit both marks, and was
  wrong. Run 005820 swapped the alpha bound and the stand-in's added light every 20 s
  (`VICTORY_AB=20,VICTORY_APU_ASYNC,VICTORY_AMBIENT_ALPHA,VICTORY_AMBIENT`, a diagnostics-only
  hook added for it) and saved every 8th frame (`VICTORY_CAPTURE`, `VICTORY_CAPTURE_WORLD`; the
  file names now carry the switches). The halos and haze follow the added light alone: the desk
  scene with the alpha bound on and no added light (frames 5774, 5902, 6030) has a clean beam
  from the lamp, no halo around Lucia and the counsellor's office lit by the window and the lamp.
  The same cell-block shot either side of a switch (frames 5006 with it, 5022 without) goes from
  a bright haze that washes out the cell and the floor to a clear picture. Every room of the
  cutscene was right without it. `VICTORY_AMBIENT=bounds` (new) keeps the estimate for the
  bounds on missed reflections, glass and haze and adds no light; `play-rx7600.ps1` uses it.
  Gameplay places, darker rooms and night are not checked.
- **About 280 draws left out a frame** are the ray-tracing structure builder's stages, which is
  off (the log's own reason), not missing pipelines.

## 9c. After run 011800: findings and plan (2026-12-02)

The owner played with an outside frame limiter at 30 shown frames and found it smoother. Three
things were left: the cutscene's characters stopping (above), the frame rate dropping on entering
a new room before it settles, and a picture below the consoles'. I read the run's log with a
helper, had another searching the other layers' issues and PRs, and had Fable 5.2 review it all
into the plan below. Tags: measured, from code, inferred.

### What the log says

- **Left-out work** (measured, code). The frame line's "dropped" counts compute dispatches as well
  as draws. In the cutscene it is 1,100 to 2,200 a frame in both 011800 and 005820, and every
  reason line says a stage of the structure builder, which is off. So the count does not tell the
  bad run from the good one. A pipeline counts as a builder stage when it has a spilled user-data
  table (`pipeline.rs:336-348`, `spill.rs:39-62`), a test of its shape, not of where it came from;
  the docs count 52 builder programs and 53 pipelines. No other compute is known to be caught,
  but the log can't name what was left out (`draw.rs:4089`). Visible skinning
  (`CS_PedStandardSkinning_11`) runs.
- **Game time** (code, measured). A frame's step is the real time since the last one, held
  between 1/rate and 1/15 s (`frame_rate.rs:27-33`). Under the limiter 8 of 15 sampled frames were
  over 66.7 ms, so game time ran at about 94 % of real time. In 005820 the game ran at 0.4 to
  0.8 frames a second for 30 s of the cutscene and the characters still moved, so a slow clock
  alone is not the cause.
- **Room-entry stutter** (measured). Each one is a streaming burst on a PC out of RAM. At the
  first world frame: 233 MB free, 14,131 page faults, 953 ms refreshing title memory (909 of it
  taking stale pages), the card 2 % busy. At a room entry: DirectStorage from under 90 requests a
  second to 1,300 to 4,300, one request 2.6 s (1.3 ms of it reading), 1,669 waiting, 1.1 GB more
  textures uploaded, 3,600 to 5,000 page faults (about 500 when steady), preparing 54.7 ms a frame
  against 37.8. Pipelines waited 0 to 0.2 ms. Not pipelines, not the card.
- **Sound in the cutscene** ran at 93 to 97 % of real time, the mixer 79 to 88 % busy with
  Opus decoding on its own thread: 5,900 to 7,100 packets a second against 2,300 to 2,700 in
  gameplay.

### What other layers found (2026-12-02)

- VIctory-SandBar issue #11: faces froze in their rest pose because the face pass wrote to a
  mirrored pool on the card that never came back to title memory.
- HUMAN PR #21: head, skinning and face pipelines were dropped on their first frames when a shared
  wait budget ran out on a cold cache.
- El1xr PR #474: the 1/15 s step ceiling patched (`VICTORY_SIM_MAX_STEP_MS`); not tried on
  cutscene animation.
- VIctory-xmem issue #159: slow stretches follow texture volume, not draws; PR #93: reads of
  title memory on the card moved to a copy queue.
- El1xr PR #420: ray tracing at about 14 fps against 19.7 without on its card, reflections back,
  mirrors black. No layer has traced light and shadows at a playable rate.

### Plan, most value for the effort on this PC first

| # | What | Why | Test (no driving) |
|---|---|---|---|
| 1 | The 15 fps limit inside the layer, and the freeze reproduced | Inferred: the title retires its DirectStorage batches in order once or twice a frame (`dstorage.rs:958-967`), so fewer frames stream less, and the cutscene's next animations can arrive late on a PC that is paging. The bad run had the limiter, the good one didn't. At title rate 15 the step is fixed at 1/15 s and the title's own limiter paces frames evenly, which frame generation wants | Two `-SkipIntro` boots with capture: `VICTORY_FRAME_INTERVAL_MS=66.667` with `VICTORY_TITLE_FPS=off` (as the outside limiter), then title rate 15. Compare the interview's frames with 005820's and the DirectStorage waits |
| 2 | Name the 53 "builder" pipelines | If a ped, cloth or face program is among them, the shape test is a real bug | Diagnostics: log each builder pipeline's program name once (`pipeline.rs:632`), one boot |
| 3 | RAM | The only item that ends the stutter instead of easing it | Two more 8 GB DIMMs (four channels). Free now: a fixed 32 GB page file; it grew from 6.8 to 28 GB in a run |
| 4 | Uploads spread out | Preparing goes from 38 to 55 ms in a burst | `VICTORY_AB=20,VICTORY_UPLOAD_AHEAD` (first uploads on their own copy queue, at most 96 MB in flight); `VICTORY_DSTORAGE_PRIORITY=below` in a boot of its own, watching item 1 |
| 5 | Frame generation off the submit thread | `allow_async: false` (`framegen.rs:999`) makes frames inside the present, on the thread that limits us | A switch for it, swapped by `VICTORY_AB`; submit thread ms and shown rate |
| 6 | The Series S quality levels back | The preset's lower levels gave 13.4 to 15 fps, inside the noise, and the card is no longer the limit (77 to 80 % busy) | Two boots with capture, with and without `VICTORY_TITLE_QUALITY` |
| 7 | The light stand-in outside the cutscene | `bounds` may leave dark rooms black | `VICTORY_AB=20,VICTORY_AMBIENT` with capture into the first gameplay room; a low share (0.3) if rooms go black |
| 8 | Work that only serves rays skipped while the builder is off | 1 to 3 ms of the card (inferred) | After item 2 |
| 9 | The step ceiling raised | Ends the 6 % slow motion above 66.7 ms a frame | A 100 ms ceiling, timers logged |
| 10 | Cutscene sound | Not heard yet. If its pace tracks the frames over 66.7 ms, item 9 is its fix | Compare per window in the logs; otherwise a core of its own for the mixer |

### Plan state (2026-12-02, 02:40)

Run 023613 (100 s, no keys, `VICTORY_ANISOTROPY=8`, `VICTORY_FRAMEGEN_ASYNC=1`) reached the start
screen without an error in its log. It says nothing about the frame rate or the picture in the
world. No plan run reached the world. Three unattended boots (021203, 021718, 022038) stopped at
Rockstar's terms and privacy screen. The keys sent by `VICTORY_KEYS` changed only a checkbox there;
nothing was confirmed, and accepting is the owner's to do.

| # | State |
|---|---|
| 2 | Done. Run 023613 logged 53 builder pipelines, the number the docs count for a whole run, all before the start screen, and none has a program name. The title's own programs carry one (`CS_PedStandardSkinning_11`), so no character, cloth or face program is among them (inferred) and the shape test is not why characters stop. The log line is gone again |
| 3 | No DIMMs. The page file is fixed at 32,768 MB since the reboot at 01:57 |
| 5 | Code ready: `VICTORY_FRAMEGEN_ASYNC=1` gives frame generation the async flag and allows it; `VICTORY_AB` can swap it, and each swap makes the context again. Later: it loses the device when the world starts (153018, 165717), and was taken out |
| 10 | Dropped: the owner listened to the cutscene and called the sound good |
| others | Not started |

Also added: the submit thread's line says how much of its time is presenting
(`queue/behind.rs`), so a limiter's wait no longer reads as work; `VICTORY_ANISOTROPY=2` to `16`
(`sampler.rs`), off, for plain trilinear samplers with wrapped addresses, not those written in
shader code.

**Save reads** (measured, code, one part inferred). Runs 003320 and 005820 each logged the `Player`
container failing three times with "os error 32", and 011800 three times with "no save version has
a readable manifest". `current` in `xgamesave.rs` deleted older versions with `?`, so one it could
not delete cost the read. Inferred: that was the first error, since the container holds `v12` and an
empty `v5` emptied at 23:41:51. Deleting is now best effort, with a test that holds a file of the
leftover open. The second error is not explained: `v12` has its manifest. Whether a failed read
restarts the prologue or brings the terms screen back is not known; the three boots stopped before
any save read.

### The cutscene freeze, reproduced and not seen once (2026-12-02, 08:00)

The owner allowed the terms to be accepted, so `VICTORY_KEYS` can now pass that screen and the
cutscene runs unattended. It comes back at every boot: nothing was saved in the first run.

Run 075028 (the preset, capture on) froze. Lucia is seated at 07:52:08 and stands idle from
07:52:13, after the exterior "CHECKS CASHED" shot, and the waitress is gone. Run 075822 is the same
boot with `VICTORY_TITLE_TEX_POOL_MB=4096` (3,977 MB took effect). The owner watched it and the cast moved.

| | 075028, 2,048 MB | 075822, 4,096 MB |
|---|---|---|
| Characters | frozen | right |
| Over-limit mark of the texture pool | 74 to 100 % of looks, most windows near 100 | 0 %, but 11 and 35 % in two windows |
| DirectStorage in the scene | 40 to 180 requests a second | mostly 900 to 4,300 |
| Title frames a second once settled | 13 to 18 | 9 to 14 |
| Memory shared with the card | 6.1 to 6.5 GB | up to 7,574 of 7,449 MB |

Not proven. It is one run each way, 075822 also started slower, and run 005820 had 2,048 MB, the
mark at 84 to 100 % and animated characters. The rate of requests does not tell the good run from
the bad ones either: 005820 read 2.6 GB in the first 49 s of the world, 075028 3.7 GB and 011800
4.3 GB. The frame rate does: 005820 ran at 0.4 to 1 frames a second for much of its first 40 s and
loaded its next scene in that time. No log says why a clip is missing (no read failed), and no
clip's file is identified in any.

Two helpers looked further (files and lines in their reports, inferred unless marked):

- The slow-read idea does not fit this freeze (measured): the longest request was 40 ms and none
  waited. Reads up to 2.6 s long in 011800 remain a lead for other stutter.
- No fault found in `console_insn.rs` (EXTRQ, INSERTQ), in DirectStorage's order of bytes and
  status, or in frame generation. The CLWB patch writes its bytes non-atomically, a race that is
  very unlikely. A zlib stream that ends short is accepted without a log line (`dstorage.rs:1904`).
- Next tests: the same boot with 3,072 MB, each limit twice; `VICTORY_DSTORAGE_LOG=<file>` in a good
  and a bad boot, to compare which reads came before the cut; then `VICTORY_SOFT_PAGES=0`.

### The freeze follows the texture limit (2026-12-02, 10:00)

The same boot with each limit, all from the day's diagnostics build with capture on. "Same page"
is the most pages a second the title mapped again to the page they already had (the
`streamed pages in our table` line).

| Run | Limit | Cast | Over-limit mark in the scene | Same page a second, at most | Title frames a second | Shared memory, at most |
|---|---|---|---|---|---|---|
| 075028 | 2,048 MB | frozen | 74 to 100 % | 36,594 | 13 to 18 | 6.5 GB |
| 094921 | 2,048 MB | frozen | 86 to 100 % | 42,935 | 10 to 18 | 6.1 GB |
| 093959 | 3,072 MB | right | 18 to 64 % | 1 | 8 to 12.5 | 7,153 MB |
| 094443 | 3,072 MB | right | 17 to 75 % | 0 | 7 to 12.7 | 7,172 MB |
| 095536 | 3,072 MB | right | 18 to 51 % | 0 | 10 to 13 | 7,242 MB |
| 101028 | 3,072 MB | right | 27 to 80 % | 0 | 6 to 12.7 | 7,310 MB |
| 101414 | 3,072 MB | right | 32 to 64 % | 0 | 8 to 14 | 7,252 MB |
| 075822 | 3,977 MB | right | 0 %, two windows 11 and 35 % | 0 | 9 to 14 | 7,574 MB |

The owner watched 075822. In the others the cast was judged from pictures taken every eighth frame: frozen means
Lucia standing idle after the exterior shot and no waitress, right means the waitress there and
Lucia seated and changing pose. 095536 also had FSR 4 and the raised clock step, 101028 FSR 4 alone
and 101414 the raised step alone, below. Someone was watching a video on this PC for part of the
morning, so the frame rates are rough.

Read as: below the title's own 3,977 MB the pool fills, the title marks it over the limit, and at
2,048 MB it then maps the same pages to the processor over and over, with DirectStorage nearly idle
(Fable 5.2 found the storm in the logs; that it is the title retrying a load is inferred). Three
points are open. Run 005820 had 2,048 MB, at most 6,466 same-page maps a second and an animated
cast, so the limit alone is not the whole cause. 011800 (2,048 MB, frozen) had six windows of the storm. The caller of the maps is not known. And
two runs of each are few.

The preset now has 3,072 MB. The scene costs about 3 to 5 frames a second against the frozen runs,
part of it because the cast is drawn and moving; the first room after it ran at 14 to 15.

**Other leads from Fable** (from code, inferred): `VICTORY_TITLE_PRIORITIES=0` in `play.ps1` turns
off the layer's own fix for idle title threads that starve, which fits the slow good runs;
`VICTORY_SOFT_PAGES` reads of pages with no data yet. Both are tests for later.

**FSR 4.** The runs had never asked for it: `play.ps1` defaults `-FsrVersion` to 3, and the log says
`asked="FSR 3.1" version="3.1.6"`. With `-FsrVersion 4` run 095536 loaded 4.1.2 on the RX 7600.
Frame generation stays 3.1.6. In 095536 two pictures of one shot have dark speckles on Lucia's
face, and a plain shirt where the 3.1 runs have a patterned one, which looks like textures still
loading. The same shot is clean in 101028 and 101414, so neither change alone does it. No
sharpness comparison at full size yet. With FSR 4 the shared memory peaked at 7,310 MB of 7,449.

**The clock step.** `VICTORY_SIM_MAX_STEP_MS=100` points the two loads of the title's 1/15 s
ceiling (title+0x2226045, title+0x2226833, found by El1xr PR #474) at the image's 0.1. Game time
against the title's real timer, over part of the cutscene at 9.6 to 14 frames a second and then in
the first room at 14 to 15 (`VICTORY_TIMER_LOG=1`, one run each way):

| | Cutscene | First room |
|---|---|---|
| Title's own 1/15 s (101028) | 26.2 s in 36.2 (72 %) | 10.6 s in 12.1 (88 %) |
| Raised to 0.1 s (101414) | 38.4 s in 41.3 (93 %) | 5.9 s in 6.1 (97 %) |
| Raised to 0.1 s, FSR 4 too (095536) | 28.1 s in 30.2 (93 %) | not read |

Off by default. It leaves less real time for streaming per second of game time, and the physics
step gets longer; no driving has been tried with it.

**The release profile.** Every run above is the diagnostics profile (no LTO, 16 codegen units).
Run 101810 is thin LTO with one unit, with the diagnostics feature so that the keys work, 3,072 MB
and FSR 3.1. The first room ran at 14.7 to 15.7 frames a second against 12.5 to 15.9 in the two
diag runs of the same settings (093959, 094443). The cutscene's start ran slower (1 to 8) and its
end faster (12 to 13). One run on a PC that was also playing a video: nothing to conclude. The
release build took 10 min 28 s at idle priority. The cast was right (the waitress in the pictures),
and the most same-page maps a second were 11.

### Where a frame goes, and what does not help (2026-12-02, 15:00)

All in the first room, diag build, texture limit 3,072 MB, one run each unless said. The PC was also
playing a video for part of the day, so a difference under about a tenth means nothing.

**Two walls of the same height.** The submit thread works 53.5 to 55 ms a frame and the card is
96 to 99 % busy for about 55. Making only one of them shorter gives no frames.

**The card is waiting, not full.** Its sensors read 2.82 GHz, memory activity 12 to 14 % and 97 to
101 W of 165. It runs some 8,000 small commands a frame, with 694 waits between groups of them. The
costliest passes by name: `CS_ScreenProbes_ActivateRays` 2.95 ms, `CS_Gather_Classified_11` 2.86,
alias copies 1.79, `CS_GatherRaymarchedLocalLightsClassified20` 1.65.

**The submit thread is our code, not the driver.** A profile with names gives it 41 % waiting, 9 % in
`GetWriteWatch` and about 3 % in `amdxc64.dll` and `D3D12Core.dll`. Patching AMD's DLL could gain
about 3 % of one thread. Asking Windows what changed takes 8 to 12 ms a frame: 343 questions over
1,132 MB, 5,300 pages found written. Another 235 blocks a frame are made read-only to see the next
write (12.5 ms, 186 of them streamed pages), and 241 writes a frame fault on one of those (24 ms of
waiting, all threads). `VICTORY_GUARD_HOT` is made to leave such blocks open, but it counted a block
as hot only if it was written again within 53 ms, and a frame here takes 58. With that window at
200 ms it found them: 90 faults a frame instead of 255, and 5 ms of waiting instead of 20. The frame
was 1 ms longer all the same, because the submit thread then compares those blocks at every refresh.
The change was taken out again.

| Tried | Frames a second | Read as |
|---|---|---|
| FSR 4 against FSR 3.1 | 16.9 against 17.1 | The picture's size is not the limit |
| `VICTORY_LANE_CORE`, `VICTORY_JOIN_BORROW`, `VICTORY_TARGET_BARRIERS`, swapped in one run | 57 to 64 ms in every phase | Nothing, the first 1 to 3 ms worse |
| Small buffers on the card (`VICTORY_CARD_BUFFERS_MIN_KB=64`) | 16.4 to 17.3 against 17.7 | Nothing, though compares fell from 17 MB in 273 ranges to 6.6 in 14 |
| Constants copied (`VICTORY_PORT_CONSTANTS=0`) | 13 to 14 | 3 to 4 worse |
| `VICTORY_GUARD_HOT=400` with a wider window, and `VICTORY_ASK_EARLY=4`, swapped every 10 s (150502) | 57 to 58 ms with the first, 56 to 57 with the second or with neither | Nothing, the first 1 ms worse |
| 43 pipelines of the ray-tracing preparation left out, swapped every 10 s (151243) | Medians 55 to 60 ms in both states | Nothing |
| Four light passes in every second frame, swapped every 10 s (151848) | 56.8 ms against 57.2 | Nothing, but pictures were saved, so a gain of the card could not show |
| No waits between the card's jobs (`VICTORY_BARRIER_TEST`, swapped every 10 s, the picture wrong) | 55 to 57 ms a frame against 56 to 58, the card about 91 % busy against 96 | At most some 4 ms of the card: not where the time is |
| Frame generation on a compute queue (`VICTORY_FRAMEGEN_ASYNC`), swapped every 10 s (153018) and on from the start (165717) | The card's driver closed the game ("invalid call") when the world started, both times | Does not work here; the switch was taken out |

**Copies back that nobody asked for.** 17 to 22 MB a frame come back from the card's copies, 98 % of
them into write-combined memory, which the processor reads slowly and the title rarely reads. Two
buffers are 78 % of it. Landing them takes 22 ms of the relay thread and some 156 ms of other threads' time.

`VICTORY_CARD_KEEP_MB=4` (new, off by default, 4 in `play-rx7600.ps1`) leaves what shaders write to such a copy of 4 MiB or
more on the card. Swapped every 10 s in run 145745, with pictures saved in both states, the median
frame was 49 to 53 ms with it and 55 to 57 without, in every one of the twelve pairs. Pictures of the
cutscene and the room look the same either way. Run 153201 had it on from the start, at 1 MiB, for
400 s: 16.7 to 17.7 frames a second in the room while saving pictures (15.6 with pictures and without
it, from run 145745's means), no device error, and the cast, the cutscene and the yard right in the
pictures. What it takes for granted is that nothing reads those bytes through title memory; a place
not visited yet may break that.

Run 153918 had it on without pictures: 18.3 to 18.7 frames a second, and the card 95 to 100 % busy.
`VICTORY_SUBMIT_PREP`, `VICTORY_ASK_SPREAD` and `VICTORY_ASK_NORESET`, swapped every 8 s in all eight
combinations, stayed between 53 and 55 ms. So did `VICTORY_JOIN_BORROW`, `VICTORY_LANE_CORE` and
`VICTORY_LAND_HELPER` in run 154714, between 52 and 55, and `VICTORY_ASK_NEAR`,
`VICTORY_LANE_PRIORITY` and `VICTORY_UNDER_WIDE` in run 155516, between 52 and 55. Larger groups
(`VICTORY_JOIN_LISTS=128`, `VICTORY_JOIN_PARTS=16`, run 160311) gave 17.7 to 18.3 frames a second. The card is now the limit, so a shorter
submit thread can show no gain by itself.

Run 161206 swapped `VICTORY_CARD_KEEP_MB=4` every 10 s with the card's own stamps and no pictures:
in the ten pairs from phase 14 on, 51.8 to 57.5 ms a frame with it and 57.2 to 65.3 without, faster in
every pair by 0.7 to 9.5 ms and mostly by 4 to 6.

Run 161812 repeated the four light passes in every second frame, with the setting on, the card's own
stamps and no pictures: 52.0 to 53.7 ms with them skipped and 53.6 to 56.7 without, faster in all
nine pairs by 1.3 to 3.1 ms, about 3 %. A light drawn in every second frame can flicker, which those
runs did not look for, so the switch is not kept. Run 162423 did the same with the 43 pipelines of the
ray-tracing preparation left out: 0.2 to 2.6 ms less in the nine pairs, under 1 ms in seven of them.

`VICTORY_LOD_SCALE=0.5` (run 163028, `VICTORY_CARD_KEEP_MB` off) gave 16.2 to 17.8 frames a second in
the room, where runs without either had 16.5 to 18.5. The stronger set (`VICTORY_LOD_SCALE=0.25`,
`VICTORY_SMALL_CULL=2.5`, `VICTORY_WORLD_DIST_SCALE=0.5`, `VICTORY_VEHICLE_LOD_BIAS=0.5`, run 163604)
gave 14.6 to 15.6 while saving pictures, where a run with pictures and without it had about 15.6: no
gain either. A room seen from inside has little to cut; a street may answer differently, and somebody
has to drive there.

**Pixels are about a fifth of the card's time.** At 960x540 (`-Fsr4K performance`, run 170423) the room
ran at 19.0 to 19.9 frames a second and the card worked 45 to 47 ms a frame; at 1280x720 (run 165857,
the rest alike) 18.1 to 18.5 and 49 to 53 ms. That is 44 % fewer pixels for 4 to 5 ms, so some 10 of
the card's 51 ms follow the picture's size and about 40 do not: geometry, work at a fixed size, or
the cost of the commands themselves.

**The cutscene has another limit than the room.** In run 161206's cutscene the card worked 36 to
59 ms a frame and then idled 20 to 60 ms between submissions: the processor's side is the limit
there. In the room the card idled 3 to 8 ms: there the card is.

**Less of the PC's memory, perhaps the bigger gain (run 160839, not proven).** With a texture limit of
1,536 MB, windows up to 1,536 MB on the card and the card's memory line at 62 %, the cutscene ran at
19 to 23 frames a second, where the runs at the 3,072 MB limit had 9 to 14. The card used 5,220 MB of
the PC's memory there, and 6,400 to 6,700 in the others. The run ended in the game's own crash report
(0x80000003) after about three minutes, with 84 % of the PC's memory in use. Three things changed at
once, and a limit below 3,072 MB froze the cast before (it would also draw less), so each is being
run by itself. `VICTORY_CARD_WINDOWS_MB=1536` alone (run 170956) is not it: the card's memory went to
101 to 104 % of its budget, and the game to 3 to 7 frames a second in the cutscene and 3.4 to 3.8 in
the room. The limit alone (runs 171520 and 172615, the second with the keys 12 s later) never came out of
the story's loading screen, as the first try with all three (before 160839) did not. I first read that
as a menu my timed keys had missed, and dropped the limit for it. The owner asked whether it was only
a long load, and it was: in every one of these runs the pool fills right after the last key, and then
2,350 to 2,900 batches a second begin and end until the run is closed. The loading screen holds 2.1 to 2.7 GB of
levels at the 3,072 MB limit, so at 1,536 MB the title takes and drops the same ones. Run 160839 got
out of it after 25 s.
`VICTORY_VRAM_TARGET_PERCENT=62` alone (run 172046) is not it either: 12.5 to 15.5 frames a second in
most of the cutscene, 17.6 to 19.4 in the room, and still 6,550 MB of the card's memory in use, for a
target of 4,360.

**A big limit in loading screens and a small one in play.** The title raises its job list caps in loading
screens (+0x9c3e1c8 is 0x100000 there), so the limit (+0x9c3e060) can be written to follow it
(`VICTORY_TITLE_TEX_POOL_PLAY_MB`). With 3,072 and 1,536 MB (run 174204, with pictures) the load took ten
seconds, the cutscene ran at 17 to 20 frames a second and the cell at 18 to 20, with 5,200 MB of shared
memory instead of 6,400. The pictures say why: the diner scene is never shown. At the waitress's line
"Ele não se importa de você ficar com a mesa" the run with 3,072 MB shows Lucia in the diner and this
one shows the cell. Standing in the cell after the cutscene is the game itself (a guard comes later, as
the owner says), so only the same line of dialogue compares two runs. In the cell the sunlight on Lucia and
the window frame is missing and the photo on the wall is blurred.

Swapped every 20 s (run 174810), the cell took 48.5 to 51.2 ms a frame with the small limit and 52.1 to
53.7 without, in seven of seven pairs, with 4,190 to 4,530 draws against 4,430 to 4,640. In the
cutscene one stretch with the small limit, after the scene had loaded at the big one, ran at 49.8 ms a
frame with the card 90 to 100 % busy, and the stretches around it with the big limit at 133 and 96 ms with
the card idle half of the time. They are different shots, so it only says that the cutscene is slow while
textures load.

**Loading less a frame.** The title's caps (1,024 pages, 512 changes, 128 new textures a list) times a
quarter (run 175948, pictures): 11 to 16 frames a second in the cutscene, the cast, clothes and walls right
in the pictures looked at. Times a sixteenth (180445): 14 to 19, with Lucia in prison clothes in the diner
and the cell without walls. The pages' cap alone at a sixteenth (181117): 6 to 18, as without. So the
speed came from what was not loaded, and it is not a way to get it.

**Small textures take 1.45 GB of the card's memory and need 0.2.** The line "small textures placed at 64
KiB" of run 173548: 23,250 textures of 64 KiB or less take 1,453 MB in the cell, where 4 KiB steps would
give them 201 MB, and 34,347 take 2,146 MB for 388 in the cutscene. The card is at 92 % of its 7,147 MB
budget in the cell: 889 textures are held at 512 texels for it, 106,939 were made at a few levels, and
16,097 MB of copies were let go to make room. `VICTORY_POOL_SMALL=1` places them at 4 KiB steps. It is off
in ReVIctory because two runs of 2026-11-25 lost the device on another card in such textures. ToLIManl's
VIctory-Hydra reports 12.5 to 13 frames a second with it and 10 without on an RTX 2060 with the Series S
profile, no loss, 818 MB less in use, and keeps such textures in blocks of their own. One run here
(182233, five minutes, with pictures): 5,370 MB of the card in use in the cell instead of 6,606 (72 % of
the budget instead of 92), 38 MB in small textures that still take 64 KiB, no device error, and the
diner, the sunlight and the cell right in the pictures looked at. The speed is as without (16 to 17
frames a second with pictures); what it gives is room.

A second run without pictures (182834): 13.5 to 15.9 frames a second in the cutscene (11.6 to 13.5 in the
default boot 173548), the cell the same at 17 to 19.

**Windows of title memory on the card, in that room** (`VICTORY_CARD_WINDOWS_MB`, with the packed
textures). Without them the card needs about 51 ms a frame in the cell (94.5 % busy at 18.5 frames a
second). With 1,024 MB it is 88 % busy at 19.1 to 20.0 frames a second, about 45 ms, and 6,125 MB of
the card in use (run 183403). With 2,048 MB it is 82 % busy at 18.1 to 19.0, about 44 ms, and 6,694 MB in
use (run 183933). So the card is faster by 6 to 7 ms and the submit thread is the limit again, at 46 to
50 ms. No device error in either. One run each.

**The card itself** (the driver's sensors, read during 182233). In the cell the chip is 100 % busy at
2,760 to 2,830 MHz, 78 °C at its hottest point, and its memory 11 to 16 % busy: neither heat nor the
memory's speed holds it back. In the cutscene the chip's clock falls to 1,650 to 1,720 MHz while it is
half idle. Windows' hardware scheduling of the card is off (`HwSchMode` 1) and has never been tried here.

**The road between the PC and the card** (a copy test of 4 GB, no game running): 6.8 to 7.0 GB a
second either way, all that PCIe 3.0 x8 gives, so nothing is wrong with the slot. Inside the card
the same copy runs at 89 to 129 GB a second. The base's notes say that every draw takes its vertices,
indices and constants out of the windows of title memory, which lie on the PC's side of that road
(`shadow.rs`, `VICTORY_CARD_WINDOWS_MB`).

**Where the PC's memory goes** (run 173548, in the cell). Of the 6,191 MB shared with the card: 3,004 MB
in 726 windows of title memory (`shadow.rs:7347`), 745 MB of buffers (`shadow.rs:6769`), 448 MB of
upload blocks (`pool.rs:783`), and 1,673 MB that the ledger does not name, the host lists' command
allocators among them. Windows allows half of the RAM for this, 7,449 MB.

A clue about the dark speckles: with the 43 ray preparation pipelines left out (151243), the walls of
the room are covered with specks of the same kind. Ray tests that read structures nobody built look
like that.

`VICTORY_BVH_MISS=1` makes such a test answer "nothing hit" without reading, and in the shadow
programs "blocked" (`lit` makes those miss as well). The shader set took 379 s, and 380 of
88,591 pipelines had to be compiled again (113 s); 6 of them ended the process that made them, with
0xc0000005. The set without the switch also counts 6 as bad of the same 88,591. Run 164956 played 400 s with
it: no device error, 15.1 to 15.5 frames a second in the room with pictures and the card keep off
(about 15.6 without the switch). Five of its pictures and seven of run 153201's, which did not have
it, show no such specks at half size, so it is not shown that the switch removes them.

A warning about the picture runs: saving the pictures adds about 8 ms a frame to the submit thread,
so the card looked 80 to 88 % busy in them and no gain on its side could show. Run 152458 measured
the card by its own stamps with no pictures: it works 53 ms of a 57 ms frame, 45 of them the game's
drawing queue and 8 its compute queue, and the submit thread works 53. Both are nearly full.

### What this PC can't reach

- **Ray-traced light and shadows.** 20 to 29 ms of the card on an RX 7900 XTX or 9070 XT and
  about 1 GB of arenas (`docs/ray-tracing-cost.md`); here roughly 50 to 70 ms more, on a card at
  90 % memory, where passes over the budget run 20 to 30 times slower.
- **Tracing the static world only.** The top level is built every frame with the dynamic
  instances in it, and the traces alone were 24 ms on the 7900 XTX.
- **The Series X profile.** Shared memory reached 7,424 of 7,449 MB with Series S, and another
  layer loses the device on 8 GB cards with it.
- **Better textures.** The log says the card has no room for more; quality is bound by its
  memory.
- **HDR** is possible and cheap, with an HDR screen.

So the ceiling here is the Series S picture at its own quality levels with a tuned stand-in, 15
real frames shown as 30. The consoles' look needs a 16 GB card and 32 GB of RAM.

## 9d. WelcomeToVice as a reference (2026-12-02, evening)

[oliedevofc/WelcomeToVice](https://github.com/oliedevofc/WelcomeToVice) (GPL-3.0, read at d3beac3) is
built on the same 7900 XTX fork as ReVIctory. It reports about 31 frames a second standing (31.8 ms,
no ray tracing, no made frames) and 29 with ray tracing on the card, at the Series S profile with
DLSS, on an RTX 5070 12 GB with a Ryzen 7 7800X3D and 16 GB of RAM, and stutters in the city. That
PC is far faster than this one on both sides, so the number itself says nothing about what is left
to gain here. Its settings (`scripts/ajustes.cmd`) give each trick's gain in milliseconds, all measured there.

| Its switch | What it does | Its gain | Here |
|---|---|---|---|
| `VICTORY_WC_NO_BACK` | What shaders write to write-combined memory stays on the card | 3 to 6 ms | In the patch as `VICTORY_CARD_KEEP_MB` |
| `VICTORY_SEND_ASIDE` | The end of a submission on a thread of its own | 1.5 to 2 | In ReVIctory as `VICTORY_SEND_STAGE` |
| `VICTORY_POOL_SMALL` | Small textures packed | | In ReVIctory, off there; works here |
| `VICTORY_PASS_BESIDE`, `VICTORY_PASS_SPREAD` | The pass over textures picked by number beside the lists, on several threads | | In ReVIctory on one thread |
| `VICTORY_PRELUDE_ASIDE` | The small lists of texture states recorded on the send thread | 1 | Ported (`host/preludes.rs`). They cost 2.7 ms a frame of the submit thread in the cell and 3.6 to 4.1 in the cutscene |
| `VICTORY_IDLE_CLOSED` | Lists that wait to be used again are kept closed | 1.4 | Ported (`list.rs`), with no switch |
| `VICTORY_CARD_DIRTY_LIST` | Only the changed copies are looked at | 2 | Not worth it: 315 copies are looked at a submission, under 0.3 ms a frame |
| `VICTORY_FOLD_REFRESH` | Refreshes of one copy folded when recorded | 1 | Not worth it: 12,071 steps a frame take 0.9 ms |
| `VICTORY_ASK_THREAD` | Windows asked what changed by a thread ahead | Off there too | Not ported. `VICTORY_ASK_EARLY=4`, the like of it here, gave nothing (play-20261202-192923: 18 to 20 frames a second and 9.3 to 10.1 ms of asking, as without) |
| `VICTORY_SYNC_ASIDE` | The list for copies in the card's memory recorded on the send thread | 3.5 to 4 | Ported (`host.rs`, `host/send_stage.rs`). Swapped every 8 s in the cell (203942): 2.1 ms a frame of it move to the send thread, the submit thread works 47.3 ms for 48.1, and the frame is no shorter (51.6 ms for 51.7 over eleven pairs), the card being as full. The pictures are right (205921) |
| `VICTORY_CHECK_ASIDE`, `VICTORY_WHOLE_WIDE`, `VICTORY_STORE_BESIDE`, `VICTORY_LIST_BATCH`, `VICTORY_CONST_ONCE`, `VICTORY_CLAIM_TRY` | Smaller pieces of the same thread's work | 0.7 to 1.7 each | Not tried |
| `VICTORY_VOXEL_LIGHT` | Bounced light and reflections without ray tracing | 0.4 ms of the card | Not tried |

**The processor switches again, now that the card has room.** With packed textures and 1,024 MB of
windows on the card, each set swapped every 8 s in all eight combinations in the cell, no pictures.
`VICTORY_SUBMIT_PREP`, `VICTORY_ASK_SPREAD`, `VICTORY_ASK_NORESET` (185034): 50.1 to 53.5 ms, none of
them below the state without any. `VICTORY_JOIN_BORROW`, `VICTORY_LANE_CORE`, `VICTORY_LAND_HELPER`
(191503): 54.1 ms with the first and 54.9 without, 54.9 with the second and 54.1 without, 53.1 with the
third and 53.4 without once two disturbed phases are left out. `VICTORY_UNDER_WIDE`, `VICTORY_BATCH_PFP`,
`VICTORY_JOIN_BARRIERS_MORE` (192213): 51 to 59 ms in every state. So the earlier "nothing" holds
with a card that has room too.

**Fifteen minutes with packed textures** (185744, pictures): no crash, no device error, 16 to 17.5
frames a second in the cell with pictures, 14.7 to 16.5 at the very end, and the pictures looked at
(frames 4099, 7891, 13779) are right. No guard came in that time while nobody touched the keys.

**What limits the cutscene, in numbers** (play-20261202-183403): of a 64 ms frame the submit thread works
52 ms, and the card has nothing of ours for 29 ms, 24 of them while that thread works. Its time goes
to refreshing copies of the game's memory (14 to 15 ms, 7,800 refreshes of which 6,700 find nothing
changed), asking Windows what changed (9 to 10), copies in the card's memory (6), preludes (4),
snapshots (2) and smaller parts. Anything taken off that thread makes the cutscene faster; in the
cell the card is as full as the thread is.

**Preludes on the send thread** (193901, swapped in one run): 0.9 ms a frame on the submit thread and
2.1 to 2.2 on the send thread, against 2.9 on the submit thread without. Faster in ten of eleven pairs
in the cell, by 0.2 to 1.5 ms.

**The plain build is faster than the diagnostics one** (one run after another, the same settings, the
cell): 20.2 frames a second in the middle in two runs of the plain build (200618, 202338) and 19.2 in
one of the diagnostics build (201158). The plain build has no `VICTORY_AB`, no profile lines and no
device-removal record. `setup.ps1` and `play-rx7600.ps1` now take the plain build.

**Global illumination at 0** instead of 2 (202918): 19.1 frames a second in the middle in the cell, for
19.2. Its light costs nothing that is the limit there, so it stays at 2.

**Windows as long as the game's own length** (`VICTORY_STREAM_BOUND`, made here, 201738): where the
game gives a vertex buffer's length, the copy ends there instead of running on to the end of its 4 MiB
block, with 256 KB windows. 4,700 windows hold 2.1 GB where 803 held 3.3, and the card is less busy (64
to 74 % for 85 to 92). But each window costs the submit thread, which goes from 47 ms to 54 to 63, and the
cell runs at 17.3 frames a second. Removed.

**MiniVI** ([Androtim/MiniVI](https://github.com/Androtim/MiniVI), GPL-3.0, read at 5bfc066) is another
fork for 8 GB cards. ReVIctory already has what it lists first (`VICTORY_TITLE_FREE`,
`VICTORY_LEGACY_MUL=data`, `VICTORY_SHOW_AFTER`, `VICTORY_LEVELS_ON_DEMAND`). What it has and this does
not, with the gains it reports on its own PC:

| Its pull request | What it does | Its gain | Here |
|---|---|---|---|
| 368 | Smaller pieces when one copy is refreshed on several threads, no allocation for each page | 4 ms of the submit thread | The smaller pieces tried (128 KB each from 256 KB on, swapped in 203942): 51.6 ms a frame with them, 51.1 without, the submit thread 47.8 and 47.5. Removed |
| 365, 304 | Cheaper planning of the steps done on the card | 4.9 to 3.0 ms | Done here in another way (`host/card_steps.rs`, `host/place.rs`): 2.3 ms a frame where it was 3.7 to 4.7, in runs that differ in more than this |
| 330 | A present sent off at once | | Not worth it: the send line is never empty here (0.0 ms a frame) |
| 327 | Pages compared only when the card needs them | 63 % fewer pieces | Not yet |
| 363 | What is no longer used swept on another thread | | Not yet |
| 331 | No shared locks in the list threads' lookups | 14 to 16 ms over all threads | Not yet |
| 305, 306 | Memory the driver and the shaders keep given back | 2.4 and 3.8 GB | Not yet |
| 299 | A texture's old contents never shown as another's | | Not yet |

**LucVIa** ([Lkxex/LucVIa](https://github.com/Lkxex/LucVIa), GPL-3.0, read at 5f01e6d) is the closest PC to
this one: Radeon RX 6600 8 GB, Ryzen 5 5600, 16 GB of RAM, the Series S profile. It reports 10 to 15
frames a second rendered in parts of the prologue and 25 to 30 shown with frame generation. Here the
prologue's cutscene renders 8 to 16 and the first room about 20. Its tricks that are not here:

- `VICTORY_CARD_STEPS_JOIN` joins small copies made on the card. The card makes 135 of them a frame in the
  cell here, so there is nothing to join.
- `VICTORY_MESH_LAUNCH` lets the card read a mesh draw's count itself, without a wait before each draw. It
  took 3,200 of 3,950 waits a frame off on an RTX 5080, whose fork had not grouped them. ReVIctory groups them,
  and there are 694 waits here in all. LucVIa's own script has it off.
- `VICTORY_WINDOWS_SPARSE` gives a window of the game's memory room on the card only where it holds something.
  LucVIa's own script has it off too. Not tried: it is the one left that could make the windows smaller without
  making more of them.
- Its script turns water, decals, mirrors and shadows on the ground down to 0. Not taken: it is a worse picture.

Also looked at: [VIda](https://github.com/Zelbrad/VIda) (ReVIctory for RX 9000 cards, trees, puddles and car
panels fixed), [ReVictory-RDNA3](https://github.com/VGLALALA/ReVictory-RDNA3) (an RX 7900 XTX, smaller shadow
maps and a draw distance script) and
[VIctory-midrange-lab](https://github.com/novaprod/VIctory-midrange-lab) (RTX 5050 laptop, 16 GB, 12.7 to 12.9
frames a second walking; its own switches measured A B B A, most with no effect).

MiniVI's notes on AMD cards: trees blink outdoors on an RDNA 4 card while shaders run 32 and 64 lanes wide, and
`VICTORY_WAVE_WIDE=0` mostly stops it. Worth remembering on the first street here.

### The game's memory read in place (2026-12-02, 19:45 to 21:50)

All in the prologue's cell, in the diagnostics build, one run after another on one evening.

| Run | Setting | Frames a second, the middle | Submit thread |
|---|---|---|---|
| 212321 | The script as it was | 18.8 | 48 to 52 ms |
| 194531 | `VICTORY_INPLACE=1`, windows only | No gain | |
| 211121 | `VICTORY_INPLACE=2`, windows and the game's buffers | 21.2 (18.6 to 22.3) | 41 to 45 ms |
| 214447 | The same, new shaders, pictures saved | 18.7 (earlier picture runs: 16 to 17.5) | |
| 210521 | Constants copied as a whole | 15.7 | |
| 211722 | 256 spare snapshot buffers instead of 64 | 18.4 | |
| 205201 | The card kept awake between jobs | 19.0 (19.1 without) | |

With `VICTORY_INPLACE=2` the card reads 372 to 384 MB of windows and 201 MB in 3,533 buffers of the game
where they lie. Per frame of the submit thread: steps 15.9 ms (18.1 before), snapshots 0.1 (2.3), copies in the
card's memory 2.2 (4.1), planning 2.3 (4.7), asking Windows 10.3 (the same), and a new 5.4 ms of waiting
for earlier work of the card. The card is 94 to 100 % busy, for 84 to 90.

The 5.4 ms had one cause: a copy of 2 KB, in 0.6 to 0.95 of the frames, out of memory that shaders still in the
air write (0x98cf7e1f0). Such copies are done on the card, behind those shaders, unless the memory is "in
place", which was refused whole. It is safe where the shaders' writes there are declared, as they are with
`VICTORY_INPLACE=2`: the card reads the very bytes the shaders wrote, in the queue's order. Run 220154: no such
wait is left (about 1 ms a frame of the ordinary ones), the submit thread works 38 to 43 ms for 41 to 45, and
the cell runs at 21.4 frames a second in the middle (20.4 to 21.9) with the card 93 to 100 % busy. So in the cell
only the card's own time is left to gain.

The risk is memory that the game frees while the card still reads it. ReVIctory already tells the graphics
side before such a free. The patch lets go of every buffer that starts in the freed range or up to 256 bytes
below it, and tries a free that Windows refuses again, up to 100 times 5 ms. In both runs nothing had to be
let go. The pictures of 214447 (cutscene and cell) are right. Not tried outside the prologue.

### A review of ReVIctory's own code, and the paper list

A second reader (Claude Fable 5.2) read the whole path of one frame. What it found, in its order:

| Proposal | Expected | Here |
|---|---|---|
| Small buffers on the card, now that there is room (`VICTORY_CARD_BUFFERS_MIN_KB=64`) | 0 to 4 ms of the card | Gave nothing before there was room (16.4 to 17.3 frames a second, 17.7 without); to be run again |
| Early preparation that adds to the turn instead of replacing it | 6 to 8 ms of the submit thread in the cell, 10 to 15 in the cutscene | Written as `VICTORY_SUBMIT_PREP=pre`, run 220835: nothing in the cell |
| Blocks that are written every frame left open (`VICTORY_GUARD_HOT=60` or `100`) | Up to 59 ms over all threads | `60`, run 002123, 16 pairs in the cell: 245 faults a frame fall to 185, the frame stays the same (47.1 ms off, 47.4 on). Goes into the test of all small gains together |
| New memory made ready ahead of use | Stutter: 15,000 waits, 27.9 s in one run | Not needed so far: 4,000 waits are left since the lists share their memory and spare upload memory is kept |
| A map of the card's time by pass at two picture sizes | Only knowledge | Done (runs 140343 and 232518). It showed the copies between two views of one surface, which are being replaced |
| Windows on the card chosen by how much they are used | Unknown | Not written: a second GB of windows on the card gave no frame time (run 231838) |
| Ray structures that nobody builds filled so that every ray misses | Maybe the dark speckles | To be decided by `rtstamps` |
| Lookups of the list threads without shared locks | 22 ms over those threads | Not yet, they have slack |
| Windows of 1 MiB | Less to copy | An early 1 MiB grid was worse. Reading the game's memory in place did what this was for: 2.6 frames a second |
| No staging on the PC's side | RAM | Not written. The lists' shared memory and smaller staging blocks gave about 1.9 GB instead |

[papers-on-compiler-optimizations](https://github.com/FedericoBruzzone/papers-on-compiler-optimizations) is a
reading list, not code. Three of its ideas fit a program that is already compiled by LLVM: building for the
exact processor, building from a recorded run (profile-guided, with the code that runs together placed
together), and fetching memory ahead of a walk over pointers. The rest is what LLVM does by itself, and BOLT,
which reorders a finished program, does not work on Windows programs. The third has no place here: the walk
over 27,000 steps a frame looks names up in tables and follows no pointers. The first two are to be measured.

[LucVIa](https://github.com/Lkxex/LucVIa) 4701cf3a names two costs that this PC has too, found in its logs:

- **Ready memory thrown away every second.** With `VICTORY_RESIDENCY=1` and under 3 GB of free RAM the spare
  scratch memory is let go at every sweep. Here that state begins before the cutscene and never ends, and the
  same memory is made again, with a wait for the card each time: 12,000 waits and 27.1 s in run 211121.
- **Room kept for surfaces that never come.** 3,072 MB of the card are kept free for render targets until they
  reach half of that. At the Series S profile they reach 1,302 MB, so 1,770 MB stay empty for good, and textures
  are made as if the card were full. `VICTORY_CARD_ROOM_FOR_TARGETS_MB=1400` is the switch for it.

The first is in the patch, measured below. The second is to be measured.

### The night's runs and readings (2026-12-02, 22:00 on)

**Early copies (`VICTORY_SUBMIT_PREP=pre`, run 220835).** Swapped every 8 seconds in the cell: 46 to 47 ms a frame
with and without. The early part finds 6 copies a frame and 4 of them are held back, so there is nothing left to
start early: with `VICTORY_INPLACE=2` most copies are gone. Stays off.

**The game's own compute queue.** It is 6 to 9 ms of card time a frame, and here it runs on the one queue everything
runs on. [Copperframe](https://github.com/XaviFortes/VIctory-RDNA) and
[butucas-build](https://github.com/lennix1337/butucas-build) both wrote a real compute queue for it. Copperframe
keeps it off, and butucas-build measured 0.62 ms more a frame on an RTX 4070 SUPER, because the layer's own steps put
25 to 30 waits between the two queues. Not taken over.

**Where the card's time goes, first look.** In the cell the game's barrier groups give 689 waits a frame, and 147
small dispatches of ours clamp indirect arguments. ReVIctory's author measured 1,713 dispatches in 7.9 ms on an RX
9070 XT (`docs/card-time.md`); run 10 here had 3,198 in 31 ms. The card is 93 to 100 % busy but draws 97 of its 165
watts, and its memory is 12 to 16 % busy.

**RAM in the cell (run 220154).** 18.9 GB private: 6,083 MB are the card's own memory, 6,254 MB the PC's memory that
the card uses (windows of the game's memory 3,040 MB), and 6,545 MB the rest (our own allocations 1,890 MB, the
translations 164 MB of it). Of the second, 2,211 MB had no name in the log.

**Command memory.** Each host list had a command allocator of its own, and the driver gives each at least 1 MB
of that nameless memory and keeps it. A probe on this card, 1,300 lists:

| | Shared memory | Private memory | Recording all lists |
|---|---|---|---|
| An allocator each | 1,301 MB | 1,575 MB | 112 to 124 ms |
| One for 16 lists | 83 MB | 425 MB | 112 to 131 ms |

So the lists now share allocators (after butucas-build's `host/allocators.rs`, GPL-3.0). That also explains run 14
(212215): `VICTORY_LIST_PARK` gave a list's allocator back at its reset, and the idle list took another one at once,
only to be closed.

Run 224207, with that and with spare upload memory kept (LucVIa's find), against 220154 of the same evening:

| In the cell | 220154 | 224207 |
|---|---|---|
| Frames a second, the middle (lowest, highest) | 21.4 (20.4, 21.9) | 21.8 (21.0, 22.8) |
| Submit thread a frame | 38 to 43 ms | 34 to 38 ms |
| Command allocators of the host lists | 1,369 | 172 |
| The PC's memory of the card with no name | 2,211 MB | 1,053 MB |
| Named: windows of the game's memory kept | 2,668 MB in 657 | 3,108 MB in 750 |
| The PC's memory the card uses, in all (most in the run) | 6,240 MB (7,267) | 5,632 MB (6,811) |
| Private memory of the process | 18,975 MB | 18,349 MB |
| Waits for new memory, the whole run | 13,000, 26.1 s | 4,000, 12.3 s |
| Upload chunks made | 9,081 | 178 |

Half of the freed memory went at once to more kept windows, which are let go only when the room is short.

Three more runs after it, in the cell:

| Run | What | Result |
|---|---|---|
| 231158 | 1,400 MB of the card kept for render targets (`VICTORY_CARD_ROOM_FOR_TARGETS_MB`) | 21.5 in the middle (21.4 to 21.8 mostly), the same as 224207 |
| 231838 | The same with 2 GB of the game's memory on the card instead of the usual 1 GB (`VICTORY_CARD_WINDOWS_MB=2048`) | 21.0 to 22.1 at its steadiest, 17.5 to 20 in two stretches. The card's memory holds 435 MB more (6,511 for 6,076 MB) and the PC's 375 MB less (5,250 for 5,625). In the steady stretches the card is 98 to 100 % busy, the same; in the two slow ones it waits 5 to 8 ms a frame for the submit thread, which then works 46 to 52 ms. Not a gain of the frame in this room |
| 232518 | Every command timed (`VICTORY_GPU_TIMING=1`, 3.2 frames a second) | 55 ms a frame in 1,278 kinds of command: indirect 22.8 ms in 4,609, dispatches 22.8 in 2,911, mesh 4.9 in 354, draws 2.2 in 314, the layer's copies between aliased textures 1.7 in 77. The dearest single ones are 2.9 ms (two of them), 1.7 and 1.4 |

Timed one by one, commands can't overlap, so the sum is above a real frame's 45 ms. No single pass is the
cause: the time is a long tail of small ones.

The largest block of the process's own memory, 251.63 MB from about 40 s on, is the game's own sound memory
(`ApuAlloc`), found with a backtrace of every block above 100 MB. It stays.

**Two picture fixes, found in other projects (2026-12-02, night).** Both were bugs here too, and ReVIctory's own
code has the first one still.

- *BC7 textures.* The decoder of the game's packed textures skipped two bytes of a dictionary and read 31 index
  words where there are 32. Of the title's 2,866,176 BC7 blocks 2,101,646 came out wrong before the fix and none
  after it, by the count of the projects it came from (trustno1-coder's VIctory-NVIDIA f9de61c5 and
  ubiquitarianism's leonida b589e0fe, by way of
  [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) b73c5c5e). Here skin and jewellery show more detail.
- *Coloured dots on faces.* The game draws make-up and skin into parts of a texture with the card. A later upload
  of the same texture from the game's memory overwrote those parts with what lay there. Uploads now leave out the
  levels the card has written (`VICTORY_KEEP_GPU_WRITTEN=0` turns it off). After Unverifiedd's change in
  VIctory-xmem (dbd059f8). In the prologue it happens three times a run.

**Staging memory in blocks of 16 MB, not 64.** 576 MB in 9 blocks held 40 MB of data. Run 000704 against 224207, both
in the cell: the PC's memory the card uses 4,965 MB against 5,640, at the same 21 to 22 frames a second. The
other part of the difference is fewer kept windows of the game's memory (3,080 against 3,480 MB), which differ from
run to run.

**Compiler settings.** Run 233357 (the plain release build) 21.5 to 22.0 frames a second, the submit thread 34.8 ms;
run 234037 (the same for this processor only, `target-cpu=native`) 21.8 to 22.3 and 34.9 ms: the same. A build from a
recorded run (profile-guided, for this processor, 45 minutes to make) against the plain one right after it, runs 012843
and 013537: 21.1 to 22.1 against 21.1 to 21.9 frames a second, the submit thread at 33 to 40 ms in both. The time is in
waiting for memory and in Windows and the driver, which a compiler does not shorten (my reading, not measured).

**The tests that draw were skipped on Windows 10.** Its own Direct3D 12 stops at shader model 6.5, so a test program
found no device and passed without testing anything. Test programs now load the runtime `victory.exe` loads
(`victory-shader/src/agility_test.rs`: the two exports, told to the linker in the object file). On the RX 7600 and on
Windows' software device 332 tests of the translator and 636 of the graphics part pass, none fails. The first thing
they found was a mistake of mine: the port of kyle41313's change for killed pixels (VIctory-xmem 3a056013) passed while
skipped, and wrote killed pixels on the card, as this patch has a rule of its own for killed pixels. With the new switch
on, that rule now stands aside.

**Textures read in place through another format (2026-12-03, `VICTORY_ALIAS_CAST=1`, now in the script).** The game
writes a texture in one format and reads it in another of the same size. Each was a texture of its own here, kept
equal with copies. Where Direct3D allows the pair (the list of castable formats a texture is made with), both now look
at one texture. The counters of the cell, the measuring build, three runs of one hour with the same shaders:

| Run | Alias cast | Frames a second | Submit thread | Copies a frame | Barriers a frame | Card's own memory |
|---|---|---|---|---|---|---|
| 022057 | on | 22.45 | 36.8 ms | 0 | 565 to 581 | 5,779 MB |
| 022803 | off | 22.09 | 36.6 ms | 76 | 671 | 5,974 MB |
| 023555 | on | 21.88 | 38.4 ms | 0 | 565 to 581 | 5,834 MB |

The frame is the same within what runs differ. The work that is gone is real: with every command timed the card's
frame was 55.6 and 55.1 ms (232518, the older shaders) and is 52.6 and 52.5 ms (021111, with this and the new
shaders), so the two together are 2.5 ms, of which the copies were 1.7. The pictures (024831) are right in the bar,
the cell and the window.

**The lines on the cell's window.** Straight bright and dark lines crossed the window in the pictures of 2026-12-02. They
are gone since the BC7 fix. The only other change of that night to a texture's contents, uploads that leave out what the
card has drawn, happens three times in a run, so I take it to be BC7. I did not go back to prove it. `VICTORY_KILL_CONTINUE=1`, tried for the same lines, shows no
difference and stays off.

**Clothes that come late.** In the picture run of the evening before, Lucia wears the prison suit in the bar of the
opening scene; in run 235944, at the same line, the grey hoodie that belongs there. I read the suit as the model
the game shows when the other one is not loaded in time. One run each way.

**Also read that night:** [victory-bogdy](https://github.com/ByBogdy/victory-bogdy), a port for Windows and AMD
cards (19 to 22 frames a second on an RX 9060 XT 16 GB with 64 GB of RAM). Its "sharper textures" tell the game it uses
at most 2 GB (`VICTORY_TITLE_USED_MB`). Here the question comes from AMD's upscaling file inside the game and not
from its texture loading, and since FSR 4 runs outside of the game nothing asks at all: none of 102 runs. Its "lit interiors"
are ReVIctory's, which is this patch's base. [vi-small-vram](https://github.com/dodo4154/vi-small-vram) has the same
card and about 3 frames a second in the world.

**Also read:** MiniVI pull requests [370](https://github.com/Androtim/MiniVI/pull/370) (the sound decoder's thread
ahead of the job workers, taken over; assuming that what shaders read is finite turns 0 times infinity into
not-a-number, a possible source of the dark specks, since the script's `VICTORY_LEGACY_MUL=data` assumes it) and
[371](https://github.com/Androtim/MiniVI/pull/371) (backing memory of small lists given back).
[KaynVI](https://github.com/Caionickpi/KaynVI-Fork-GTA6) runs on the same card with a Ryzen 5 5600 and 24 GB: 13.6
to 13.8 frames a second rendered over 26 and 34 minutes of city at 1664x936.
[ReVictory-RDNA3](https://github.com/VGLALALA/ReVictory-RDNA3) measured an RX 7900 XTX with a 9800X3D in the city at
4K: 24.4 in the middle of its longest run, the card 98 % busy, FSR 4 3.8 ms dearer than FSR 3, and a frame's 34 ms
in a replay as the game's compute 10.9, mesh draws 5.4, draws 3.6, indirect dispatches 3.0, barriers 1.8, the layer's own
about 4. [RDNA2-proton-cherrypick](https://github.com/zezic/RDNA2-proton-cherrypick) places small buffers of the
card together, since AMD's driver gives each 256 KB however small; it found 1.7 GB of waste on an RX 7800 XT at
1440p. Measured here with 1,000 buffers of each size: one of 256 bytes takes 4 KB of the card, one of 64 KB takes
256 KB, one of 256 KB takes 256 KB, one of 1 MB and 64 KB takes 1.25 MB. The layer's many small ones are 736
budgets of 256 bytes, and its others are 1 MB or larger, so there is nothing to gain here.

[victory-linux-perf](https://github.com/zocram4cc/victory-linux-perf) (Linux, a fast card) was read on 2026-12-02.
Its change for waits that follow only reads is what `VICTORY_PRECISE_BARRIERS` already does here, and the textures it
stopped reading every frame are already looked at less and less often. Its two changes that make textures outside a
table's lock cut the waits for that lock by two thirds there, with the frame times unchanged. A fence counted as
met while the work before it still runs (`VICTORY_LATE_FENCE`, 18 lines) is not tried yet.

Also read: [Darner](https://codefloe.com/TrustNo1/Darner), [VIctory-AMD-UM](https://github.com/MTrv0/VIctory-AMD-UM)
(the key that lets frame generation's threads wait instead of spin came from there), and ReVIctory's own
pull requests 14, 15 and 19 (15, a texture's first read, is in the patch).

### A newer ReVIctory (2026-12-03)

ReVIctory's main branch moved on from the commit this patch is for, `925ac0a`: ee24708, ad297b1, 40b5f9c (its version
0.2.0) and 5ccd6e4, about 26,000 added lines. By its own account it went from 25 to 30 frames a second to about 47 on
an RX 9070 XT. What is in it that matters for this PC:

- `VICTORY_RECOMP`: 29 of the game's own functions replaced by faster ones.
- The list of changed memory is brought up to date piece by piece (`host/front.rs`), and descriptors are copied in
  batches. Both are work of the submit thread, which is the limit in the cutscene.
- Shaders with 16-bit numbers where the game has them, a pool of command lists, and a larger cache of pipelines with
  worker threads of its own.
- `VICTORY_RT_PRESET=nort`, a set of switches for cards without ray tracing.
- 631b2ed, the newest, is for AMD cards and PCs with little RAM: 2.5 GB of card memory no longer kept free for copies
  that never came, spare buffers kept in smaller pools on 16 GB instead of not at all, one lock per batch of finished
  lists instead of one per list, and switches for depth of field and vignette (`VICTORY_DOF`, `VICTORY_VIGNETTE`).

The patch is merged into it by hand, outside this repository's main branch: the branch `next-engine` has it as
`patches/next/rx7600-631b2ed.patch`. It compiles without an error, its unit tests pass (44 of the formats, 675 of the
card, 335 of the shaders, 52 of memory, sound and settings, 8 of the loader) and all 25,985 shaders translate. NVIDIA's
DLLs that came with it (`bin/streamline`) are left out, in the program as well. Two tests were corrected on the way: the
shader passes that run by default are 63 there (191 here, `DOM_LOADS` is asked for), and small copies are rounded up to
64 KB, which ReVIctory's own test did not know yet.

It runs, with all of its new switches off and the settings of `play-rx7600.ps1`, both engines in the diag build. In the
first room, one run after the other: 22.8 frames a second with the new engine (run 090249), 22.6 with the old one
(091429), 5.7 GB of the card in use with either. That is the same speed. Fifteen minutes without a device error (084152,
the first run, without any pipeline made before). The pictures are right in the bar, the cell and at the window
(092414). Neither engine closed within 25 s of being asked, in any of the four runs. The cutscene is not compared: the
new engine had played it once, the old one for days.

What gave way to ReVIctory's own version of the same thing: the BC7 fix, `VICTORY_SYNC_ASIDE` and
`VICTORY_PRELUDE_ASIDE` (now its `pre_sync` and `plan_prelude`), and the detail distances, where its file has all but
`VICTORY_WORLD_DIST_SCALE`. What stays from this patch: everything else in the README's list of changes.

Two of the night's other finds, not read yet: ReVIctory's pull request 22 (memory, frame pacing and measuring for AMD
cards) and what MiniVI merged between its numbers 341 and 372.

### Drawn at 1440p, shown in 4K (2026-12-03)

PortWatch's Lab asks for 2560x1440 drawn, 3840x2160 shown, FSR on Quality and no frame generation. That is ReVIctory's
Series X profile with `-Fsr4K quality`, which nothing here had ever run. Four runs, the diag build, none of them with
pipelines warmed for this profile:

| Run | What differs | Card's memory in use | First room |
|---|---|---|---|
| 103002 | The menu keys did nothing | | Never left the front end: says nothing |
| 104137 | The preset as it is | 8,285 of 7,151 MB | 1.1 frames a second |
| 105251 | `VICTORY_CARD_WINDOWS_MB=0`, texture pool 2,048 MB | 6,628 of 7,259 MB | 10.4 to 10.8 |
| 110053 | `VICTORY_CARD_WINDOWS_MB=0`, texture pool 3,072 MB | 7,009 of 7,259 MB | 10.2 to 11.1 |

- 103002: `cargo test --profile diag -p victory` had replaced `target\diag\victory.exe` with one without
  `--features diagnostics`, so `VICTORY_KEYS` was not read. Build with the feature again after such a test.
- 104137 looked like "Series X is hopeless here". The card's ledger says otherwise: 7,226 MB of our own against
  4,994 MB with Series S (run 022057). Render targets 1,819 for 757 MB, textures that shaders write 774 for 311,
  depth 380 for 175, texture blocks 2,144 for 1,792. Without the 1,012 MB of windows it fits.
- Three pictures of 104137 were looked at, at half size: one in the bar, two at the cell's window. The cast, the
  clothes and the light at the window are right. The hoodie's cloth in the bar is coarse, which fits a card without
  room for its textures, and the dark corner beside the window has the known specks. Not compared side by side with a
  Series S picture, and no picture yet of a run that fits. The detail levels are the preset's, one step under the
  console's.
- Card 99 % busy at 90 to 97 ms a frame, against 44 to 46 ms with Series S in the same room.
- Commit in 110053: 20,958 MB, of which the card's own 7,003, the PC's memory the card uses 5,539 and the rest 8,416.

Not tried yet: a warm for this profile, FSR Balanced and Performance (not the Lab's rule), `VICTORY_POOL_SMALL` blocks
of 16 MB, the cutscene's cast at this setting in a picture run with the memory fixed.

### Read on 2026-12-03, afternoon

MiniVI merged four changes for PCs with little RAM or a busy submit thread:
[383](https://github.com/Androtim/MiniVI/pull/383) (unchanged 256-byte blocks are not copied again, after VIctory-lap
0388407), [384](https://github.com/Androtim/MiniVI/pull/384) (cold pages of the game given back to Windows when RAM runs
low, after LinkoArts and Leila), [386](https://github.com/Androtim/MiniVI/pull/386) (smaller spare pools up to 18 GB of
RAM) and [388](https://github.com/Androtim/MiniVI/pull/388) (fewer locks per draw on the recording threads). Only 383
has been read line by line. Nothing is ported yet.

[victory-low-end](https://github.com/caiocpl/victory-low-end) (00e6222) runs on the same card, an RX 7600, with a
four-core i7-4790 and 32 GB of RAM, and measures the open world: 9 to 12 frames a second rendered. Three things from it:

| What it found | Here |
|---|---|
| A card buffer of 65,536 bytes takes 256 KiB of an RX 7600, one of 65,280 bytes takes 64 KiB. It freed 620 MB in copies of small title buffers and 1.5 GB in all | Little to win. Run play-20261203-110053 has no card copies under 16 MB. Left are 100 buffers of `indirect_scratch` at 64 KiB, about 19 MB. The ledger counts 64 KiB for each, so its sum is that much too small |
| A list's clamp buffers kept for good: 12,600 of them in twenty minutes | The same buffers are in a pool here (`host.rs:1536`): 111 alive of 41,612 made |
| Freezes of 5 to 15 seconds in the open world when the game's highest-priority threads spin, none with `VICTORY_TITLE_PRIORITY_MAX=0` | To try once the open world is measured here. With 28 threads it may not show |

Its author answered a note with our numbers ([issue 4](https://github.com/caiocpl/victory-low-end/issues/4)): there
`VICTORY_INPLACE=2` is not safe with the relay, because the game's memory could be read before a submission that writes
it has run. Checked here: ReVIctory's 54671d1, which the base has, declares such writes
(`VICTORY_INPLACE_TELL`, on), so readers on the CPU are held off until the card has run them. That project does not have
this commit's change. Nothing to fix here. This was read in the code; no run was made for it.

### A lab for one frame: what the card's 36.6 ms are made of (2026-12-03, evening)

ReVIctory can record one frame of the game and play it again without the game (`base\docs\replay.md`). Here that is a
lab: one change at a time on the same frame, and the same test twice differs by about 0.15 ms. The frame is from the
first room, Series S, frame generation off. Two things had to be repaired first:

- The recorder mixed up buffers whose addresses Windows used a second time. Upstream repaired the same thing that day
  in its own way (b86df54, 7b1244d).
- The player made 16 copies of the list of views, and 14 of them lay in the PC's memory, which the card reads slowly.
  `VICTORY_REPLAY_ONE_HEAP=1` now plays with one list on the card, and the processor writes the changed entries between
  submissions, as in the game. **Numbers from before this repair (37 to 38.9 ms) are with slow lists.** They compare
  with each other, not with the new ones.

The frame takes 36.6 ms of the card, and the card is the limit in the game too (96 to 99 % busy).

**The list of views (found here, not read anywhere).** Without Resizable BAR the processor reaches only 256 MB of the
card's memory, and the list of views has to lie there because the processor writes it. At 128 MB the driver puts it in
the PC's memory instead. A program of our own (`lab_small_commands`) measured what that costs: one view read behind
another takes 1,000 ns there and 170 ns on the card. `VICTORY_VIEW_HEAP=small` makes the list 64 MB, and it fits.

| | Normal list | Small list |
|---|---|---|
| The lab's frame | 38.5 ms | 36.6 ms |
| Where it lies, as measured at start | The PC's memory | The card's memory |

In the game, the same evening and the same room: 43.8 ms a frame with the normal list (run 203307), and with the small
one 40.2, 41.1, 39.2 and 39.8 ms (204028, 205803, 210523, 211816). A run differs from the next by 1 ms and the evening
drifts by 2 to 3, so the lab's number is the better one.

The small list first lost tables. It has 262,144 places for tables that are made afresh, and in about 8 of 60 log lines
51 to 295 tables a frame found no place. Two causes:

- The game's own list has 1,245,184 entries, and the small one has room for 786,432 of them. An earlier note here said
  that the game uses 720,000. That is wrong. A count by position (run 205803) shows tables read from entry 327,680 up to
  the end, the last 13 parts of 65,536 entries in turn. What lies past the cut is made afresh: 8,400 tables and 44,000
  places a frame, for 5,000 and 19,500 with the normal list.
- The places were given back late. One thread gives them back, and the same thread ran a clean-up that takes long. With
  the clean-up on a thread of its own, no table was lost in the whole run, and 100,000 to 118,000 places were held
  instead of 160,000 to 260,000.

**Where the waits are.** A frame has 1,009 waits for the card's own work. Every wait for a shader costs about 7 us, some
7 ms together. A wait of the game's own is often split from a wait of the layer's that comes right behind it.

| Waits a frame | What they are |
|---|---|
| 381 | Changes of state alone. 145 of them belong to the layer's limit on the arguments of indirect calls |
| 363 | The game's own groups, 146 of them with changes of state |
| 120 | Game groups with changes of state and waits for written buffers |
| 97 | Changes of state and waits for every written buffer |
| 27 | A wait for every written buffer alone |

Leaving out those 145 in the lab takes 0.75 to 1.4 ms off the frame (the arguments are then a frame old, so it is a
measure and not a change to ship). Upstream tried to leave out such a limit's dispatch and its wait, and water tiles
became stale on an RX 9070 XT. The dispatch alone is still to try.

Read in the code of 0.5.0 (2026-12-04, not run): the dispatch alone cannot keep its arguments right. A clamp pass makes
two barrier calls: one so that it reads what the game's writers wrote (a full UAV barrier), one so that the command
processor reads what it wrote. The game's own chain is writer, wait, fetch; ours is writer, wait, clamp, wait, fetch,
and whatever form the barriers take, that is one wait more for each of the 145 passes. Its buffer is already a scratch
of its own and its states already the fewest. What is left is narrower barriers (compute only, so graphics work in
flight is not drained), and upstream found a narrow barrier cost the same as a full one on an RX 9070 XT
(`syncs.rs`); 156 of 218 passes come right behind a game barrier anyway. Set aside.

A second queue for the game's compute, read in the same code (2026-12-04, not run). The game's compute queue is only a
type here: its submissions go into one line with the drawing queue's, and one queue on the card with one fence runs
both. A wait for a value in the game's memory counts as met when work already sent will write it, and that is safe only
because one queue runs everything in order. On a compute queue the layer's prelude cannot run (it moves textures out of
render target and depth states), and the list that compares the card's copies must come after the compute work. So each
compute submission keeps two waits between the queues, some 20 to 30 a frame: the count with which two other projects
lost time. In the game that is days of work with poor odds. First the lab: the player puts the recorded compute
submissions on a compute queue with those two waits, and counts what a compute queue does not allow.

Done in the lab the same morning (`--compute-queue <n>` in the player; a frame recorded on 0.5.0 in the first room, the
recorder now keeping which of the game's queues sent each submission). 9 of the frame's 297 lists came from the game's
compute queue alone; lists from both queues joined into one submission count as drawing ones, so this is the part that
can move without undoing joins. Their 13 reads by pixel and other shaders were named as other reads, and nothing else
had to stay behind. The picture is the same as on one queue.

| The frame on the card, median of 7 | ms |
|---|---|
| One queue | 47.3 |
| Compute runs on a compute queue, the drawing queue waiting for each at once | 50.5 |
| The same, the drawing queue's next submission running beside it | 49.8 |

8 compute runs, 16 waits of one queue for the other, 3 drawing lists beside them: each run costs 0.3 to 0.4 ms more
than on one queue. At 20 to 30 such waits a frame, the in-game version would lose more than the 4.2 ms it could win at
most, which is what the two other projects saw. Set aside, measured.

**Ceilings**: what would be gained at most if a thing cost nothing, from the lab. Some overlap, so they do not add up.

| What | At most |
|---|---|
| The game's memory on the card instead of read over the bus | 4.6 ms (written blocks 0.9, blocks only read 1.25, the 174 MB block 1.3) |
| A second queue for compute | 4.2 ms (but each compute run on a queue of its own costs 0.3 to 0.4 ms more: set aside) |
| The limit on arguments of indirect calls | 2.6 ms, of which its waits 0.75 to 1.4 |
| Joins between the game's submissions | 0.8 to 3 ms |
| Upload buffers on the card | 1.5 ms |
| The old multiply rule (zero times anything is zero) | 0.7 ms |
| The 32 MB table of strides on the card | Nothing (0.3 or less) |

**The other side: the submit thread.** It works about 39 ms a frame, so it has to lose 5 to 6 for 30 frames a second.
About 31 ms of other threads' work stands in one lock of Windows, the one for a program's own memory:

| A frame | How often | Time, all threads |
|---|---|---|
| Asking Windows which memory was written | 110 times, 843 MB, plus 94 askings that Windows refuses | 16.4 ms |
| Making memory read-only to see the next write | 232 blocks | 8.7 ms |
| The faults of those writes | 235 to 242 | 9.2 to 13.3 ms |

Measured apart from the game (`lab_write_watch`, 834 MB in 110 askings): nothing written 2.2 ms on an idle PC and 4.3 to
4.5 with 26 threads busy. 621 written pages far apart cost 8.1 to 8.4 ms, the same pages together 4.7 to 5.0. So an
asking costs about 5 us for every MB, and about 30 us more if it finds a page, because all processors have to be told.

**Memory that sleeps (our own idea).** Most of what is asked about never changes. Counted in run 205803, if memory that
was quiet for 2 seconds were made read-only and not asked about again until a write wakes it: of 112 askings and 843 MB
a frame, 51 askings and 750 MB would be left out, and 0.00 to 0.03 MiB a frame would wake. Built as
`VICTORY_ASK_SLEEP` (`watch/quiet.rs`) and swapped every 8 s in the first room (run 211816, 15 pairs):

| A frame | Without | With |
|---|---|---|
| The frame | 39.8 ms | 39.8 ms: the card is the limit |
| The submit thread works | 36.5 ms | 34.6 ms, less in all 15 pairs (1.0 to 3.3) |
| Of that, planning what to refresh | 6.8 ms | 5.5 ms |
| Of that, asking | 8.9 ms | 8.6 ms |
| Not asked | | 29 askings and 590 MB, almost nothing wakes |

So a megabyte less asked is worth much less in the game than the 5 us measured apart from it, and the larger gain is in
the planning, which no longer looks at what sleeps.

**The faults.** A book of every fault (run 205803, 120 frames): 250 to 265 faults a frame, and 190 to 204 of them are in
216 to 235 blocks of 64 KB that fault in at least every second frame. Opening the neighbours of a block that faults does
not pay: 2 blocks at a time saves 53 faults and opens 150 to 170 for nothing. Leaving a block open that faulted in both
of the last two frames does: right 111 to 122 times a frame, wrong 18 to 20 times. `VICTORY_GUARD_HOT` does something
like it, by time. Swapped every 8 s (run 212536, `=200`, 15 pairs) it cuts the faults from 242 to 148 a frame, and the
submit thread works 0.7 ms **more**: a block left open has to be asked about and compared. The faults are paid by the
game's own threads, which have room, and the submit thread has none. So fewer faults are not a goal for themselves.

**Several switches in one run.** `VICTORY_AB=6,A,B,C` goes through all combinations of three switches, and each
switch's own part is read out of all of them. Within a run, pairs differ from each other by 0.1 to 0.3 ms in the frame,
where two runs differ by 1 ms or more. So a gain of 0.2 ms can be seen, and one start of the game measures several things.

**A dear dispatch that reads over the bus.** `CS_ScreenProbes_ActivateRays` is one dispatch of 920 groups and takes
1.5 ms. Its result, a list of 44 KB, and some of what it reads lie in the PC's memory, read in place.

### Reading the card's own code (2026-12-03, night)

AMD's driver turns each shader into the card's own instructions and keeps them in a file on the disk
(`%LOCALAPPDATA%\AMD\DxcCache\*.parc`). Its format is simple: entries that start with `NTRY`, blocks packed with LZ4,
and in them one ELF file for each shader. A small unpacker of our own and the `llvm-objdump` that comes with Rust make
it readable text. No new program, no driver change. I have not seen this done in the other ports I read.

The Xbox brings its own machine code with the game, so the two can be laid side by side:

| Shader | On the Xbox | On this card, as translated | What fills it |
|---|---|---|---|
| `CS_ScreenProbes_ActivateRays` | 333,760 bytes | 140,925 instructions | 59,220 moves between registers, 19,069 spills to memory |
| `CS_Gather_Classified_11` | 20,224 bytes | 8,174 instructions | All 256 registers used, the rest spilled |
| `CS_GatherRaymarchedLocalLightsClassified20` | 35,264 bytes | 15,508 instructions | The same |

**Why it grows.** The Xbox has branches that the whole group of 32 or 64 lanes takes together. Our translation wrote
them as ordinary branches. AMD's compiler cannot see that all lanes agree, so it keeps every lane's path apart: more
registers alive, more moves, more spills. 6,468 of the jumps in the first shader were of that kind.

**The change (`VICTORY_UNIFORM_BRANCH=1`, our own).** A branch on such a condition now goes through `WaveActiveAnyTrue`.
The answer is the same, because all lanes have the same one. But now the compiler knows it. It is used where the card's
groups cannot be larger than the Xbox's, which is nearly every compute shader.

| `CS_ScreenProbes_ActivateRays` | Before | After |
|---|---|---|
| Instructions | 140,925 | 67,851 |
| Moves | 59,220 | 11,012 |
| Spills | 19,069 | 10,827 |
| Jumps each lane decides for itself | 6,468 | 62 |
| Time in the lab's frame | 1.49 ms | 0.77 to 0.80 ms |
| The lab's whole frame, card busy | 36.94 ms | 35.4 to 36.4 ms |

Its picture in the lab: the recorded frame writes 461 textures. With the old shaders run twice, one of them differs (it
differs by itself from run to run). With the old and the new shaders, the same one differs and no other.

The same in pixel shaders (6,815 branches) and mesh shaders (1,297): no pass changed by more than 0.03 ms. Not kept.

**What the dear passes wait for.** In the lab every compute call was made a second time right behind itself
(`VICTORY_REPLAY_TWICE=1`). What waits costs nothing the second time, what works costs the same again:

| | Once | Twice | So |
|---|---|---|---|
| 2,531 direct calls | 12.8 ms | 20.0 ms | 7.2 ms work, 5.6 ms starting and waiting (2.2 us a call) |
| 892 indirect calls | 5.9 ms | 17.7 ms | All of it is work |
| `GenerateShaderBinOffsets` | 0.86 ms | 0.89 ms | All of it is waiting |

So the dear passes are dear because of their code, and the code is what we translate.

**Several small switches in one run** (run 223346, 50 changes of 6 s, 40.0 ms a frame; less is better):

| Switch | The frame | The submit thread |
|---|---|---|
| `VICTORY_STORE_BESIDE` (a faulting store of a listed function goes through our own view of the page) | -0.48 ms (-0.02, -0.77, -0.65 in three thirds) | -0.32 ms |
| `VICTORY_STEP_KINDS` (a list's steps sorted by kind when they are written down) | -0.44 ms (-0.80, -0.10, -0.42) | -1.45 ms |
| `VICTORY_PRESENT_ASIDE` (the picture is shown by another thread) | +0.80 ms (2.23, 0.25, -0.06) | -1.38 ms |
| `VICTORY_CLAMP_NEAR` | 0.05 ms | -0.25 ms |

**In the game.** Run 235640 (`VICTORY_UNIFORM_BRANCH=1` and `VICTORY_STORE_BESIDE=1`, first room, 39 phases): 39.3 ms a
frame, 39.4 by the log's lines. The run before it that evening without the first: 40.0 (223346). The submit thread's
preparing: 21.4 ms for 25.1. Pictures of 234920 right in the diner, at the title card and at the cell's window. Three more switches swapped in the same run moved nothing: `VICTORY_JOIN_CLAMP_BARRIERS` -0.07 ms,
`VICTORY_WIDE_PLAN` +0.17, `VICTORY_UP_QUEUE` (on already) -0.11.

**A wrong note of ours: the quality levels.** The preset set eight of the game's quality levels "one step under the
Series S". The levels go the other way. The log of a Series X run has the higher number in every level where the two
consoles differ (sun shadows 2 for 1, textures 2 for 1, tessellation 2 for 0). And the table behind
`globalIlluminationQuality`, read out of the game's file, has the cheap entry at 0 and dearer ones behind it. So the
preset asked for more than the Series S does. In the first room it makes no difference:

| Levels | Light, hair, particles, fog volume | Fog, water | A frame |
|---|---|---|---|
| The preset's until today (run 235640) | 2 | 5 | 39.4 ms |
| The Series S's own (000646) | 1 | 4 | 39.2 ms |
| One step lower (001156) | 0 | 3 | 39.2 ms |

The line is out of the preset, so the console's own levels hold. On a street this may matter; nobody has measured it.

**A bug of ours, found by a test that failed now and then: `VICTORY_ASK_SLEEP`.** The commits of 2026-12-03 with sleeping
memory could crash the game. Two pieces of memory that lie side by side could sleep in the same MiB. A write woke both with one
call, and Windows refuses a call that reaches over two pieces. The memory stayed closed and the write failed for good. The
engine's test program crashed or failed in 17 of 24 runs of its memory tests; with each piece woken by its own call, in 0 of 40.
No run of the game had met it. Nobody has played with it for long either, so whoever took `main` of 2026-12-03 should take this.

One measuring rule came from this night: a run made while other programs read files on this PC is worth nothing
(run 221554). In a quiet run pairs differ by 0.1 to 0.3 ms.

### Constants the way the console reads them (2026-12-04, night)

**What the card's code showed.** A shader reads its constants (a light's colour, a matrix) from a constant buffer. The
console reads them once for the whole group of threads, into its shared registers. On this card the same read came out
as a vector load: every thread loads the same 16 bytes into 4 registers of its own. Even where the row is a fixed
number. That fits the dear passes running out of registers (`CS_Gather_Classified_11`: 1,034 loads back from spilled
memory).

The cause is how the read is written. Constants read through a constant buffer view out of the big list of views
become `tbuffer_load_format`, a per-thread load. The same bytes read through a raw view become `s_buffer_load`, one
load for the whole group.

**The switch.** ReVIctory already has it: renderer port 5 (`VICTORY_PORT_CBV=1`). Shaders read constant buffers as raw
bytes through a raw twin of each slot, and the card reads the game's constants where the game wrote them, instead of
a copy made at every submission. Nobody had measured it on this card. It needs its own set of shaders (-Shaders).

| Run, first room | A frame | The submit thread preparing |
|---|---|---|
| Baseline (013023) | 38.8 ms | 23.1 ms |
| `VICTORY_PORT_CBV=1` right after it (013634) | 36.6 ms | 20.2 ms |

Its two parts were also swapped every 6 s in one run (012344, 8 rounds, the first one left out as it fell into the
loading):

| Part | A frame | The submit thread |
|---|---|---|
| The game's constants read where they lie (`VICTORY_PORT_CBV_PLACE`) | 0.46 ms faster | 3.2 ms less, in all 8 rounds |
| Draws keep the game's own tables (`VICTORY_PORT_CBV_TABLES`) | 0.26 ms faster | 0.7 ms less |

The rest of the 2.2 ms is the shaders themselves, which these two parts do not switch. Pictures right in the diner's
cutscene, at the title card and at the cell's window (014524). It is on in the preset now.

An earlier run with it (011621) gave 40.4 ms with the submit thread at 28.1. Two helpers were working on this PC at the
time. That is the most likely reason, but it is not proven. One run with screenshots (014302) stopped 22 s into the
game's boot with the game's own crash report and no reason in it. The game has written seven such reports on this PC
since 2026-12-01, without this switch. The next run with the same settings went its full length.

**What else the card's code shows, and what it does not.** A study on another port (victory-linux, issue 1, RX 7700 XT)
found that about half of the code its translator adds goes into finding each texture and buffer: 30 to 45 scalar steps
where the console needs one load, and many spilled scalar registers. ReVIctory finds them another way, and it does not
show here: `CS_Gather_Classified_11` has 4 such spills (`v_readlane`/`v_writelane`) in 6,619 instructions,
`CS_ScreenProbes_ActivateRays` 86 in 56,589. What fills the ray pass instead are chains of "is it case 42, 41, 40, ..."
(5,303 compares and 5,114 jumps): a switch the compiler wrote out one case at a time, where the console jumps once.
It is one pass of 0.8 ms, so it is worth a few tenths at most. Not followed yet.

### ReVIctory 0.3.0 with our changes (2026-12-04, night)

ReVIctory published 0.3.0 (77c9433, 46 commits after the one this patch is for) on the evening of 2026-12-03. Our
changes merged onto it in a copy of its own (`C:\vt-pr\up3`, local), with its own shader cache and its own save folder,
so the saves and cache of normal play were not touched. Its first start missed that file for a few seconds and wrote
one file in the normal data folder (`temp\telemetrycache.dat`); the saves were not touched.

**A fault found on the way.** Its first runs logged "no free dynamic descriptor slots: a table is not made". The memory
clean-up of every second ran on the same thread that gives back the lists' slots, and the slots ran out behind it. It
runs on a thread of its own now. Not offered upstream yet.

**In the game, first room, runs one right after another:**

| Run | Build | A frame | Frames a second |
|---|---|---|---|
| 235640 | Ours, then | 39.3 ms | 25.4 |
| 005614 | 0.3.0 with ours, the same switches | 38.1 ms | 26.2 |
| 030812 | Ours, with the constants switch | 37.5 ms | 26.7 |
| 031422 | 0.3.0 with ours and the constants switch | 36.3 ms | 27.5 |
| 032032 | The same, and 0.3.0's three shader switches (`VICTORY_NATIVE_FP16=1`, `VICTORY_FAST_MATH=1`, `VICTORY_SHADER_OPT=255`) | 36.0 ms | 27.8 |

So 0.3.0 was faster in both pairs, by 1.2 ms against the run of ours right before it. Against other runs of ours the
same night (36.6 ms in 013634) it is 0.3 to 0.7 ms, and both pairs ran ours first, so the size is not settled. Both
builds drop the same ~250 draws of the ray tracing structures' builder, which this preset has off. Pictures right with
all of it on (032707): the yard's cutscene, the title card, the cell's window.

**By turns, to settle the size** (the same evening, the constants switch in both, 0.3.0 with its default clean-up of
63 against our 191 and without our three processor-side switches):

| Run | Build | A frame | Frames a second |
|---|---|---|---|
| 034311 | 0.3.0 with ours | 36.0 ms | 27.8 |
| 034922 | Ours | 37.5 ms | 26.7 |
| 035532 | 0.3.0 with ours | 35.5 ms | 28.2 |
| 040140 | Ours | 36.4 ms | 27.5 |

0.3.0 leads in every neighbouring pair, both orders: by 1.5, 2.0 and 0.9 ms; 35.75 against 36.95 ms on average, 1.2 ms.
Ours shows the card 99 % busy; 0.3.0's log no longer prints that counter. The processor's preparing is about the same
(19.7 and 20.4 ms against 21.3 and 20.0). Measured: the frame. Not measured: which of upstream's changes gives it.

**0.3.0's shader switches in the lab** (one recorded frame, the card's time; runs of the same set differ by up to
1 ms here, so this is a direction and no proof):

| Shader set | The frame on the card |
|---|---|
| Ours on 0.3.0 | 35.92 ms |
| Native half floats (`VICTORY_NATIVE_FP16=1`) | 34.93 ms |
| `VICTORY_FAST_MATH=1` (no signed zeros, reciprocals allowed) | 35.42 ms |
| Every clean-up pass (`VICTORY_SHADER_OPT=255`) | 35.66 ms |
| All three | 35.37 ms |

No single pass gained more than 0.1 ms with any of them: the gain is spread over many.

**Three barrier switches of 0.3.0's own set**, swapped every 6 s in one run on 0.3.0 with all of the above (033446, 52
phases, the first round left out as it fell into the loading): `VICTORY_JOIN_BARRIERS_MORE` +0.03 ms a frame,
`VICTORY_TARGET_BARRIERS` +0.13, `VICTORY_JOIN_CLAMP_BARRIERS` +0.07. Nothing, as on the pinned base. The run as a
whole: 35.2 ms a frame (28.4 frames a second), the lowest median so far.

**Half floats alone in the game** (2026-12-04, 0.3.0 with ours rebuilt with the small fixes of section 11 step 1, the
clean-up held at 63 in both sets so only `VICTORY_NATIVE_FP16=1` differs; a warm-up run first, 041629):

| Run | Half floats | A frame |
|---|---|---|
| 042533 | On | 36.6 ms |
| 043139 | Off | 36.7 ms |
| 043745 | On | 36.5 ms |
| 044355 | Off | 36.7 ms |

0.15 ms a frame on average, ahead in each of the three neighbouring pairs (0.1, 0.2, 0.2 ms). Small and the same way
three times, so a gain, but not the lab's 1 ms: the recorded frame is one frame, and the lab's own spread is about as
large as what it showed. All four runs are 0.5 to 1 ms slower than 0.3.0's runs by turns an hour before (35.5 and
36.0). The rebuild changed one thing that runs: freed memory is let go at once again, as the preset asks (0.3.0 had
made keeping it fixed). Measured next, by turns on the same build without half floats: freed memory kept
(`VICTORY_KEEP_FREED=1`) 36.9 and 36.7 ms (045616, 050835), let go 36.9 (050226). The same, so it is not that; the runs
crept from 36.5 to 36.9 ms over the hour, the drift between hours seen before. The preset keeps letting it go.
Pictures with half floats (045005): the cell's window the same as without them (014524, our engine), the yard's
cutscene right. So `VICTORY_NATIVE_FP16=1` goes into the move's preset, as a small gain.

### Set aside, and what would bring each back

Nothing on this list is thrown away. Each one gained little or nothing in the place where it was measured, and
each has a place where it may gain.

| What | Where it stands | Comes back when |
|---|---|---|
| `VICTORY_CARD_WINDOWS_MB=2048` | Moves 375 MB of RAM to the card, no frame gain in the cell | RAM is what stops a run, or the outdoor scenes read more of the game's memory |
| `VICTORY_CARD_ROOM_FOR_TARGETS_MB=1400` | The same frames | Textures are made smaller than they should be for want of card memory |
| `VICTORY_SUBMIT_PREP=pre` | 6 copies a frame found early, 4 held back | A scene where the submit thread copies much (the cutscene is not measured with it) |
| Small buffers of the card placed together | 3 MB to gain here | A scene makes many buffers under 256 KB |
| A queue of its own for the game's compute | Two projects wrote it, neither gained | The layer's own steps no longer put waits between the queues |
| `VICTORY_LIST_PARK` | Shared allocators do its work now | The lists stop sharing them |
| `VICTORY_ASK_EARLY` | Off, nothing in the cell | The submit thread is the limit and asking Windows is its largest part |
| `VICTORY_LATE_FENCE` (victory-linux-perf) | Not ported: in all of run 224207 the line stood 0.0 ms at a queue's fence, and no fence ended a joined part | "ms at a queue's fence" in the log is not 0, for example in the city |
| Textures made outside the table's lock (victory-linux-perf) | Read, not tried | Next, judged by the waits of the submit thread and not by the frame |
| `VICTORY_TARGET_BARRIERS=1` | Swapped every 8 s in the cell (run 001343, 17 pairs): about 47 ms a frame either way | The card waits on targets more than on its own work, for example in a scene with many lamps |
| `VICTORY_LANE_CORE=1` again | Swapped every 8 s in the cell (run 003055, 16 pairs): 46.1 ms a frame off, 46.6 on | Other programs take the submit thread's core, or a processor with fewer cores |
| A build for this processor only (`target-cpu=native`) | 34.9 for 34.8 ms of the submit thread | Someone builds for their own PC; a ready-made package has to run on every PC |
| A build from a recorded run (profile-guided) | 21.1 to 22.1 for 21.1 to 21.9 frames a second (runs 012843, 013537), 45 minutes to build | The submit thread's own work is the limit, for example in a cutscene with a recording of that |
| `VICTORY_GUARD_HOT=60` with card buffers from 64 KB, 1 GB of them | Together 19.9 and 21.5 frames a second (runs 030407, the PC busy, and 031727) for 22.0 without (031047) | Alone, `VICTORY_GUARD_HOT=60` cut the page faults from 245 to 185 a frame: worth a run without the buffers |
| Copies into textures seen through other formats (`VICTORY_PLACED_COPIED`, VIctory-xmem 914276d6, 685 lines) | Read, not tried: the print on the prison suit is there without it | Prints, tattoos or jersey numbers are missing somewhere |
| Unchanged 256-byte blocks not copied again (MiniVI 383) | Read, not ported: with `VICTORY_INPLACE=2` the copies it filters are 2.7 to 3.1 MB a frame in the cell (022057), 3.1 to 3.6 ms over all threads | A place where "title buffers in the PC's memory" or "windows outside buffers" in the log copy much more, or a run without `VICTORY_INPLACE` |
| `VICTORY_CARD_BUFFERS_MIN_KB=64` alone, with the small list | 42.6 ms for 42.0 and 42.6 without (2026-12-03): the same frame, but about 3 ms moved from the card to the submit thread | The card is the limit and the submit thread has room |
| The table of strides on the card | 38.48 and 38.53 for 38.48 and 39.19 ms in the lab: nothing | Shaders that read many strides take long, in another place |
| The game's copies done where they stand (upstream 1ee967b8) | Not ported: 0 to 0.5 such copies a frame in the first room | "copies at their place" in the log is more than a few |
| Every dispatch timed in the game (`VICTORY_RT_STAMPS=all`) | Built, and its own cost is larger than what it looks for. Taken out again | A pass takes long in one call |
| No wait between joined parts of a submission where the game has none (`VICTORY_JOIN_DRY`, ReVIctory b90eeea) | Built and swapped every 8 s in the first room (run 210523, 13 pairs): 7.6 waits a frame left out, 39.2 ms a frame with and without. Taken out again, so that nothing waits less than it should for no gain | A place where the card stands still at those waits, or a newer engine, which has it |
| `VICTORY_GUARD_HOT=200` | Swapped every 8 s in the first room (run 212536): 94 faults a frame fewer, the submit thread 0.7 ms slower, the frame 0.3 ms slower | The game's own threads are the limit, for example in a crowd |
| Opening the neighbours of a block that faults | Counted, not built: for every 53 faults saved, 150 to 170 blocks opened for nothing | The game writes its memory in long runs |
| `VICTORY_CARD_INDEX` ([pull request 2](https://github.com/luannzin/port-gellhorn/pull/2)) | Its code speeds up a search that runs 0 times a frame in the first room (counted in run 205803) | The counter "ranges compared at most (card_before)" is not 0, for example in the city |
| `VICTORY_PRESENT_ASIDE` | Run 223346: 1.4 ms off the submit thread, the frame 0.8 ms longer (2.2 in the first third, 0 in the last) | The submit thread is the limit and not the card |
| `VICTORY_CLAMP_NEAR` | Run 223346: 0.05 ms. Taken out again | The checks of indirect arguments stand far from their calls, in another place |
| `VICTORY_WIDE_PLAN` (wide batches planned when a list is closed) | Run 235640: the frame 0.17 ms longer. Off | A scene with many more indirect calls |
| Compute shaders told to run in groups of 32 or of 64 (`VICTORY_CS_WAVE`), mesh shaders with one lane per vertex (`VICTORY_MESH_LANES`) | Tried in the lab on all shaders: nothing, or slower. Taken out again | A single pass of which the card's code shows half-empty groups |
| A shader's scalar branches said to be shared in pixel and mesh shaders too | Lab: 0.03 ms at most | A place with many dear materials on screen |
| Card buffers that sleep (`SLEEP_CARD`) | Built, set aside: nothing in the first room | Card buffers are asked about much |
| The console's legacy product written as `(b == 0 ? 0 : a) * (a == 0 ? 0 : b)`, the shape AMD's Vulkan compiler turns into one instruction (LLPC e91a935) | Tried in the lab: AMD's Windows compiler makes no such instruction of it, only more compares and picks (2,152 picks in one shader for 965), and no pass got faster. It also differs from the console in the sign of a zero. Taken out again | AMD's Windows driver learns the shape; its code would show `v_mul_legacy_f32` |
| Pages the processor took back four times stay in RAM (VIctory-xmem 79101044) | For a memory mode this patch does not have | Title memory on the card by page |

## 10. Sources

- PortWatch VI tracker: <https://portwatch-vi.xyz/> and <https://portwatch-vi.xyz/data/tracker.json>
- Take-Two DMCA notice, 2026-12-01: <https://github.com/github/dmca/blob/master/2026/12/2026-12-01-take-two-6.md>
- ReVIctory README: <https://github.com/ReTerryDavis/ReVIctory>
- VIctory-xmem README and `patches/`: <https://github.com/lobomfz/VIctory-xmem>
- XCL README (Windows 10 and Agility SDK, `amd-dev` branch): <https://github.com/xcl-dev/xcl>
- crimson-layer README (8 GB RDNA2 results): <https://github.com/WarmMilkCodes/crimson-layer>
- Notebookcheck: <https://www.notebookcheck.net/GTA-6-PC-ports-reach-gameplay-despite-Take-Two-s-GitHub-DMCA.1459752.0.html>
- TweakTown: <https://www.tweaktown.com/news/114877/gta-6-pc-port-takedown-confirmed-take-two-cites-rockstars-ban-on-reverse-engineering/index.html>
- Make Tech Easier: <https://maketecheasier.com/take-two-dmca-github-leonida-takedown/>
- VIctory-SandBar issue #11 (faces in rest pose): <https://github.com/SandBar-developer/VIctory-SandBar/issues/11>
- HUMAN PR #21 (skinning and face pipelines dropped): <https://github.com/HumanlyDev/HUMAN/pull/21>
- El1xr PR #474 (step ceiling) and #420 (ray tracing): <https://github.com/kylepelham/El1xr/pull/474>, <https://github.com/kylepelham/El1xr/pull/420>
- VIctory-xmem issue #159 and PR #93 (streaming stutter): <https://github.com/lobomfz/VIctory-xmem/issues/159>, <https://github.com/lobomfz/VIctory-xmem/pull/93>
- MiniVI (8 GB cards): <https://github.com/Androtim/MiniVI>
- LucVIa (RX 6600, 16 GB of RAM): <https://github.com/Lkxex/LucVIa>
- vi-small-vram (RX 7600, 24 GB of RAM): <https://github.com/dodo4154/vi-small-vram>
- Darner: <https://codefloe.com/TrustNo1/Darner>
- VIctory-AMD-UM: <https://github.com/MTrv0/VIctory-AMD-UM>
- ReVIctory pull requests 14, 15 and 19: <https://github.com/ReTerryDavis/ReVIctory/pulls>
- A list of papers on compilers: <https://github.com/FedericoBruzzone/papers-on-compiler-optimizations>
- VIctory-Hydra pull request 25 (the lock behind a page fault): <https://github.com/ToLIManl/VIctory-Hydra/pull/25>
- awesome-gta6-reverse-engineering, a list of these projects: <https://github.com/Ahmet-Dedeler/awesome-gta6-reverse-engineering>
- 80.lv, launch-day sales (the game released 2026-11-19 on PS5 and Xbox Series): <https://80.lv/articles/report-gta-6-generated-nearly-usd2b-in-sales-by-launch-day>
- victory-linux (29 fps on an RX 7700 XT; issue 1, the size of translated shaders): <https://github.com/Raptorbk45/victory-linux>, <https://github.com/Raptorbk45/victory-linux/issues/1>
- ReVIctory 0.3.0: <https://github.com/ReTerryDavis/ReVIctory/commit/77c9433>

## 11. The road (2026-12-04)

The question: what to build the last 3 ms on. A frame in the first room is 36.0 to 37.5 ms now, the goal 33.3 ms
(30 frames a second, no frame generation, the Series S profile). The card is the limit: busy 99 % of the frame.

| Road | What it is | What it gave or gives here |
|---|---|---|
| A | ReVIctory as pinned (925ac0a), its slow parts redesigned | 40.0 to 39.3 ms with shared branches and the store beside the guard (235640). The night's larger step, 38.8 to 36.6 ms, is the constants switch, and that is ReVIctory's own renderer port 5 |
| B | The newest ReVIctory (0.3.0) with our changes | Faster by 1.2 ms on average in four runs by turns, 0.9 to 2.0 ms in every pair, both orders (034311 to 040140). Its three shader switches gave 0.3 ms more in one pair (032032), under the spread between runs |
| C | Another base | No project shows a frame 30 % faster on hardware like this. The closest: victory-linux, 29 fps on an RX 7700 XT under Linux with an upscaler and lowered detail, a larger card; WelcomeToVice 31 on an RTX 5070; the ports on an RX 7600 9 to 14. All of them come from the same family of code |
| D | Code of our own for the dearest passes | Not tried. The dearest pass takes 1.7 ms of 36, so no single pass gives the 3 ms, and a pass written anew draws its own picture unless it is exact |

**The choice: B, and A on top of it.** B turned out faster (step 3 below), but it did not need to be: as fast, without a
new fault, is enough, because
staying on 925ac0a means a merge that grows with every upstream commit, and upstream's own work (port 5) gave the
night's largest step. A is where our own gains come from, and it goes on in the same code. C has no candidate. D stays
for one pass at a time, where the card's own code shows a waste the translator cannot remove (the chains of compares in
`CS_ScreenProbes_ActivateRays` are the first).

**Before the move**, each of these, in this order:

1. The copy on 0.3.0 checked switch by switch against the preset; what it lacks ported. Done as a reading, not a
   run (2026-12-04): of the preset's 79 settings, 74 are read the same way, 6 became fixed defaults with our value
   (packed small textures among them), and 2 differ. 0.3.0 always keeps freed memory where the preset lets it go
   (`VICTORY_KEEP_FREED=0`), and its default shader clean-up leaves out one pass ours has (63 for our 191). Three
   switches of ours that are on by default are missing, all on the processor's side: `VICTORY_STEP_KINDS`,
   `VICTORY_SYNC_ASIDE`, `VICTORY_PRELUDE_ASIDE` (about 450 lines, against code upstream rewrote). Also missing: a
   check order in `place.rs` (2 lines) and the launcher's line that keeps FSR on the Series S profile. The small
   ones are an hour; the three switches a day or two, each measured on 0.3.0 first, since upstream's own rewrite may
   have made them worth less. Ported the same night, in source, not yet built or run: the freed memory read from
   the setting again, the clean-up default back to 191, and the constants switch in the copy's `play-rx7600.ps1`
   (the default changes the shaders' key, so their set is made again). Not ported, on purpose: the check order,
   because upstream rewrote that loop around a short list of the steps that can read (a fast path of its own, so
   the reorder may be worth nothing there); and the launcher's FSR line, because 0.3.0 now draws the Series S
   through its own `prepare_fsr_series_s` and has a test that the launcher leaves FSR off for it. Our preset sets
   `VICTORY_FSR_4K=quality` with `--console series-s` and runs; what the launcher should do there is a question
   for the move, with a picture.
2. Its changes committed, so the build that is measured is a commit.
3. Runs in both orders, 0.3.0 and ours by turns, reading the card's time as well as the frame. If 0.3.0 leads by
   0.5 ms or more both ways, it is faster; if not, the move is for upkeep, and the text says so. Done (034311 to
   040140): it leads by 0.9 to 2.0 ms in every pair, both ways, 1.2 ms on average. It is faster.
4. Pictures (done for one run, 032707: right in the yard's cutscene, at the title card and at the cell's window),
   half an hour of play, the cutscene's cast, the sound's share of real time, an old save loading, frame generation.
   Upstream changed sound, saves, frame generation and textures.
5. The patch made on a clean copy of the newest release (77c9433 when this was written; see 0.4.0 below) and built
   from it. Upstream's three `bin/streamline` files are NVIDIA's; the patch
   cannot carry their deletion as a plain diff, so `setup.ps1` and the launcher remove them before it is applied.
6. `COMMIT` in `launcher\src\engine.rs` and `$commit` in `setup.ps1` changed together, with the README, in one commit.
   Every player's engine is then rebuilt and its shaders made again. A release only with the owner's yes.

Of 0.3.0's shader switches only `VICTORY_NATIVE_FP16` is clean to take: `VICTORY_FAST_MATH` lets the compiler drop
the sign of a zero, which is why the multiply in AMD's shape above was taken out, and all three together were slower in
the lab than half floats alone (35.37 against 34.93 ms).

ReVIctory 0.4.0 came out while this was measured (2026-12-04, upstream's `main` at 609b2b9 by morning). Read from its
commits, not run: idle constant and placed views are retired from the heap in slices (1d5151a, the descriptor heap);
decoration bakes no longer wait on unrelated texture uploads, a wait its author saw grow past 100 ms in one list
(aefb79b, a stutter candidate); sound decodes and convolves on threads of its own (`VICTORY_APU_ASYNC`,
`VICTORY_DSP_ASYNC`, processor side, for this slow core); the Series S profile gets FSR and frame generation of the PC
at 1920x1080 (e95df1a), which settles the launcher question above. Nothing in it touches the shader switches, the
second queue or indirect dispatch. So the move goes onto the newest release, not onto 77c9433, and the runs in both
orders are taken again there.

ReVIctory 0.5.0 (v0.5.0, 44406e7) with our changes, run (2026-12-04, morning; local branch `keep/up5-20261204`). The
merge keeps 0.5.0's side where both changed the same thing: its build file without NVIDIA's files, its Series S path
through the PC's FSR (renderer 7; the log says 1280x720 drawn for 1920x1080, FSR 3.1.6 asked for by our script, 4.1.2
offered too), its sound. The same shader switches as the 0.3.0 copy (constants port, clean-up 63, half floats), one
shader set made for it, no translation failing. One warm-up run, then four by turns:

| Run | Engine | A frame |
|---|---|---|
| 082616 | 0.5.0 | 37.7 ms |
| 083225 | 0.3.0 | 36.7 ms |
| 083835 | 0.5.0 | 36.6 ms |
| 084444 | 0.3.0 | 37.1 ms |

37.15 against 36.9 ms on average, and each engine leads once: the same, within the 1 ms between runs. The evening
drifted (the 0.3.0 copy had 35.5 to 36.0 at night). So 0.5.0 brings no frame time in the first room, and the move goes
onto it for its fixes (sound threads, retired views, Series S through the PC's FSR) and to stay on upstream's newest.
Pictures (085122): right in the diner and at the cell's window, the same as the 0.3.0 copy's. One picture at a camera cut
in the yard shows an arm with hard edges, and the pictures after it do not; not compared with the same cut on 0.3.0.

On 0.5.0, the same morning:

- The shader clean-up with its last pass (191, loads that an earlier load already did are left out) against 63: 36.5
  and 36.4 ms against 36.5 and 36.7, by turns (091711 to 093541). 0.15 ms, under what runs differ by. 191 stays the
  default, as it was ours. The first run on the new set, before them, had 160 ms a frame in the room, the card's
  submissions waiting 70 to 120 ms a frame (090811); the runs after it did not. Not understood; a first run on a new
  set may be what a player meets after an update.
- `VICTORY_STEP_KINDS` ported (upstream had already done most of it its own way: only the list of the places of the
  shaders' writes and the filter of the flights' writes were left). Swapped every 8 s in one run (094825): 36.12 ms
  with it, 36.27 without, lower in 9 of 15 pairs. Small and kept on, as on our engine.
- 1.5 GB of the game's memory on the card (`VICTORY_CARD_WINDOWS_MB=1536`) against the preset's 1 GB, by turns
  (100806 to 102633): 36.2 and 36.1 ms against 37.9 and 36.8, 1.2 ms less on average and less in both pairs (0.65 if
  the 37.9 is an outlier). For about 70 s after the world loads the card stands at 100 to 102 % of what Windows gives
  it and moves textures out; so does it with 1 GB, for about 50 s. Then it settles at 86 % (85 % with 1 GB) and moves
  nothing: the half GB more costs about 300 MB of texture blocks. (A first reading here took the first minute for the
  whole run; a review of the logs corrected it.) Pictures right in the diner and at the cell's window (103300, textures
  sharp). Not in the preset until a longer run, and a street, say so. 1.25 GB against 1.5 GB, by turns (110417 to
  112242): 35.9 and 37.2 ms against 36.1 and 36.0. Over the day 1.5 GB had 36.0 to 36.2 in all four runs, and 1 GB 36.5
  to 37.9: the half GB more makes the frame steadier as well as shorter. 15 minutes with 1.5 GB (115513): 36.2 ms over
  the last 10, the card at 85 %, no device error. In the 0.5.0 copy's preset since then; a street is still to see.
- On top of the 1.5 GB, the game's buffers from 64 KB up as copies on the card again (`VICTORY_CARD_BUFFERS_MIN_KB=64`,
  `VICTORY_CARD_BUFFERS_MB=1024`; set aside on 2026-12-03 "until the submit thread has room"), by turns (112926 to
  114755): 36.5 and 35.4 ms against 36.7 and 35.7, 0.25 ms less. But the submit thread prepares 27.8 to 28.7 ms a
  frame for 19.9 to 20.8: 8 ms more for a quarter of one, and the prologue's cutscene is bound by that thread. Set
  aside again.
- The game's memory that the card reads where it lies (`VICTORY_INPLACE=2`), on the card instead. In the game that is
  74 windows of 352 MB, 3,535 title buffers of 201 MB, and renderer port 1's 174 MB block of constants and skinning.
  First the lab, on a frame recorded in the first room on 0.5.0, each group's heaps put on the card
  (`VICTORY_REPLAY_OPENED=card,list=<file>`; the lists by `heap-lists.ps1` from the frame's listing and what its
  draws and dispatches bind):

  | On the card | The frame | The card's work alone |
  |---|---|---|
  | Nothing, as in the game | 47.9 ms | 33.7 ms |
  | The windows, without the 174 MB block | 43.6 | 30.9 |
  | The windows and the block | 39.8 | 28.2 |
  | All of it, title buffers too | 39.4 | 28.0 |

  The title buffers give nothing; the windows and the block hold all of it. One group alone gave little (the block 2
  ms, the others under 1), all together much more. The lab's frame also has copies that stand for the CPU's writes,
  and those into memory in place the game never makes, so the card's work is the number to read: 2.8 ms for the
  windows, 5.5 with the block. Then the game, by turns. Nothing in place (`VICTORY_INPLACE=0`: the windows become
  copies, the first ones on the card) against the preset, 123509 to 125339: 36.7 and 35.7 ms against 36.5 and 36.4,
  one pair each way. The submit thread prepares 27 ms a frame for 19 and no longer waits for anything; the card at
  89 to 95 % of its budget. Only the windows out of place (`VICTORY_INPLACE_WINDOWS=0`, new, title buffers still in
  place), 130217 to 132047: 36.6 and 37.1 against 36.3 and 35.6, 0.9 ms worse, the submit thread at 30 ms, the card
  at 93 % moving textures out. What the card saves, the submit thread spends keeping the copies current: 8 to 11 ms
  for 3 at most. Set aside until that upkeep is cheaper; the switch stays, on by default. The block was copied
  before renderer port 1 put it in place, and that cost 3 to 4 frames a second on the submit thread (2026-12-02).
- The window copies that are copies already, but in the PC's memory: the frame has 299 of them (1.2 GB, 4 and 8 MiB
  each), besides the 231 on the card. In the lab, all of them on the card (`--buffers vram --only-buffers
  list=<file>`, a filter new in the player): the card's work 33.5 to 28.2 ms, and the copies standing for the CPU's
  writes the same, 6.7 ms. Their upkeep is paid already, so only the card's memory stands in the way. Split by
  address the two halves give 1.5 and 3.8 ms, which add up: about 4 ms of the card's work a GB, not a few hot ones.
  The card's clock (`VICTORY_STATS_LOG=1`) puts the card at 96 % busy in the preset. In the game, 2 GB of windows on
  the card against 1.5, by turns (135249 to 141119): 35.4 and 35.5 ms against 36.8 and 36.1, 1.0 ms less in both
  pairs, the best frame so far. Neither reaches its number: a window goes to the card only while 80 % of the budget
  is free of everything, and that line stops them at about 1,650 MB and 1,410 MB. So 250 MB more gave 1 ms, as the
  lab says. Pictures right at the cell's window (142116). In the 0.5.0 copy's preset since then. Where the room
  is: the texture blocks hold 2,368 MB in 74 blocks of 32 MiB, and about 1 GB of that is free inside them on average
  (66 to 1,848 MB over the run); 20 blocks hold no texture in use. Blocks of 16 MiB against 32, both with 2 GB, by
  turns (142730 to 144557): 36.5 and 35.6 ms against 35.5 and 35.6, windows on the card 1,732 and 1,740 MB against
  1,732 and 1,632. Smaller blocks free no room the windows can use; 32 MiB stays. This driver has tight alignment
  (tier 1, asked through the player). After VIctory-xmem PR 459, textures in the blocks now ask for it
  (`VICTORY_POOL_TIGHT`, on; `0` gives the 64 KiB pieces back) and take the piece the host names. By turns, both
  with 2 GB (150047 to 151910): 35.2 and 35.5 ms against 35.7 and 36.0 off, 0.5 ms less in both pairs, windows on
  the card 1,800 and 1,808 MB against 1,748 and 1,668. About 100 MB more of them for 0.5 ms, close to the lab's
  4 ms a GB. No device errors; pictures right at the cell's window (145436). The best frame so far, 28.4 fps.
  The 80 % line raised to 85 and 88 % (`VICTORY_CARD_WINDOWS_ROOM_PERCENT`), by turns against 80 (153259 to
  160343): 35.5 and 36.0, 36.1 and 36.0 against 35.9 and 36.0; windows on the card 40 and 130 MB more. Nothing. The
  memory line over a run says why: the windows reach the cap when the world loads (2,044 of 2,048 MB at 15:59:29),
  then the title lets windows go and makes new ones as it plays, and by then the textures hold the card at 86 to
  92 %, so the new ones stay in the PC's memory (1,788 MB on the card at the end). The texture blocks then hold
  1,824 MB, 1,111 MB of it holes; 36 blocks under half full keep 127 MB of textures a slot or a list holds.
- Room kept for the windows. The texture queue already keeps room on the card for title buffers' copies not made
  yet, and those copies may go to 97 % of the budget. `VICTORY_CARD_ROOM_FOR_WINDOWS=1` does the same for windows,
  up to `VICTORY_CARD_WINDOWS_MB`. By turns in two sets (161439 to 171633):

  | Run | Frame (ms) | Windows on the card (MB) | Textures made at a few levels (MB) |
  |---|---|---|---|
  | Preset (2 GB, 80 % line) | 36.1, 36.0, 36.2, 36.1 | 1,792, 1,748, 1,776, 1,808 | 1,938, 1,638, 2,125, 1,577 |
  | Room kept, 2 GB | 33.5, 35.5, 35.1, 35.3 | 1,952, 1,920, 1,928, 1,896 | 1,317, 1,354, 835, 1,226 |
  | Room kept, 2.5 GB | 34.8, 32.4, 35.3, 32.8 | 2,276, 2,304, 2,268, 2,284 | 389, 526, 579, 469 |
  | Room kept, 3 GB | 35.8, 35.2 | 2,340, 2,408 | 421, 47 |

  With 2.5 GB, 500 MB more windows on the card and 1.4 to 3.7 ms less in the first pairs, more than the lab's 4 ms
  a GB says. Fewer textures go without their levels too, which I did not expect: the room kept at load seems to keep
  the textures from filling the card before the windows come. The card is at 94 to 97 % of its budget at the end,
  and over it for 4 moments of the load where the old preset had 9 to 18. 3 GB adds 100 MB of windows and nothing
  else. 32.4 and 32.8 ms are 30.9 and 30.5 frames a second, the first runs over 30; the four runs of the preset
  gave 33.8 ms in the middle (29.6 fps). Pictures right at the cell's window (172330). In the 0.5.0 copy's preset
  since then (cdb121a). Three more runs of it the same evening (180343 to 182820): 35.4, 35.8 and 35.0, so seven
  in all, 35.0 in the middle (28.6 fps), 2 of 7 over 30.
- Fast and slow runs. With the same switches a run settles at 32.x or 35.x ms right after the load and keeps it to
  the end. Draws (about 4,400), MB of windows on the card, dropped pipelines and title buffers turned down are the
  same in both. The card's budget is passed at the load in both (100 to 102 %); windows held to 90 % instead of 97
  (`VICTORY_CARD_WINDOWS_ROOM_PERCENT=90`, 175736 to 182820) gave 35.2, 35.9 and 32.8, one of the slow ones never
  over the budget. What does differ is the threads that translate the game's lists (`VICTORY_THIN`, the line
  "submitted before translated"), the last three lines of each run:

  | Runs | Frame (ms) | Lists late a frame | ms late | Waiting for a thread (ms) | Translating, all threads (ms) |
  |---|---|---|---|---|---|
  | Fast (170419, 174801, 182210, 162049) | 32.1 to 33.2 | 25 to 30 | 37 to 43 | 0.3 to 1.1 | 205 to 225 |
  | Slow (9 runs, 164555 to 182820) | 35.0 to 36.6 | 30 to 53 | 47 to 68 | 1.5 to 7.3 | 222 to 251 |

  The same calls take more thread time in the slow runs, and lists wait longer for a thread. The card's clock
  line says 99 % busy in both because work waiting on a list counts as queued. The preset's thread counts (20
  translating, 10, 8, 8, 6 and 12 in other pools: 64 of ours on 14 cores and 28 threads, beside the game's own)
  come from upstream's preset and were never measured here. 12 and 28 translating threads against 20, by turns
  (183559 to 190639):

  | Translating threads | Frame (ms) | Lists late | Waiting for a thread (ms) |
  |---|---|---|---|
  | 12 | 31.9, 35.1 | 64, 83 | 23, 31 |
  | 20 | 36.0, 32.5 | 42, 28 | 4.7, 0.6 |
  | 28 | 35.3, 35.2 | 31, 29 | 0.4, 0.4 |

  With 12 a fast run had the most lists late of any, and with 28 the slow runs waited for no thread. So the lateness
  went with the slow runs at 20 and is not their cause; the thread count changes neither. What does go with them,
  over 12 runs: indirect batch buffers made (57,000 to 66,000 in the fast runs, 65,000 to 98,000 in the slow; each
  of 1 MiB, a committed resource, since `VICTORY_KEEP_FREED=0` keeps 16 spare), and textures repacked (2,200 to
  10,000 copies against 5,300 to 18,200). The card's sensors read 97 to 101 W of 165 and memory 12 to 16 % busy
  (2026-12-02, "Where a frame goes"): stalled, not full. A helper's review of the evening reads the card's time as
  bus reads 7 to 10 ms, copy upkeep about 1, starting and waiting on direct dispatches 5.6, clamp passes up to 2.6,
  shader code 3 to 8 by what is left; the README's "most of a frame is copies" was too strong and is corrected.
  Batch buffers kept (`VICTORY_BATCH_KEEP=1`), by turns (191520 to 194605): made in a run 1,184 to 1,753 against
  74,000 to 79,000, the frame 35.6, 35.6 and 35.1 against 35.1, 35.0 and 34.3. The churn goes, the frame does not
  follow; set aside, off. A second helper's reading of the game's build found `VICTORY_TITLE_PRIORITIES=0` in
  `play.ps1`, which our preset kept: it turns off the layer's fix for the title's six idle threads (the streaming
  pager among them), which then run seldom beside 64 of our workers. By turns (195236 to 202320): 32.0, 35.4 and
  35.3 ms against 35.4, 35.6 and 34.9; textures repacked 9,500 to 12,900 against 10,100 to 15,400. One fast run in
  three, as without it. Set aside; the switch is upstream's and stays as the preset has it. Over the evening about
  one run in three is fast whatever is switched (batch buffers, threads, the windows' line, the idle threads), so the
  state is decided by something none of those touch. Free memory of the PC at the end does not split them either
  (fast 510 to 1,412 MB, slow 608 to 1,332).
- Where the threads run, swapped inside one run (`VICTORY_AB=15,VICTORY_LANE_CORE,VICTORY_TITLE_FREE`, two runs,
  203625 and 204402, both slow ones): next to its neighbours in each cycle the submitting thread on a core of its
  own is 0.1 to 0.2 ms ahead, and the title's threads on any processor (instead of the 14 the console names, 7 of
  this Xeon's cores) 0.3 to 0.4 ms behind. Neither moves a run out of its slow state, so where the threads are put
  is not what decides it. Both stay off. The phases also creep down over a run (36 to 34.7 ms over 5 minutes).
- The title's hot functions replaced by ReVIctory's native ones (`VICTORY_RECOMP=1`: descriptor tables, the
  constants ring, memory classes, locks, binding, lookups, a bump allocator, LOD scales), by turns (205846 to
  212924, all slow runs): 34.3, 35.4 and 35.7 ms against 35.3, 35.8 and 36.2, ahead in each pair. The title's
  preparing time falls from 20 to 21 ms to 12 to 14, and the translating threads' busy time rises from 5 to 8.5 ms,
  so the work moves to them and the frame gains far less than the title saves. The pictures are wrong: the inmate
  shirt in the cell is noise instead of orange with its letters, from the first room frame to the last
  (`pics32-v5o`, against `pics32-v5k`). Off until the part that breaks it is found. Each half alone draws the shirt
  right (214354: descriptor tables, binding and lookups, `pics32-v5c`; 215004: the constants ring, memory classes,
  locks, the bump allocator and LOD scales, `pics32-v5m`), and the preparing time falls with the second half only
  (13.1 ms against 22.2 in those runs with pictures). So the shirt breaks with both halves at once, or by chance.
  A second run of the whole set with pictures (222423) drew the shirt right, so it was chance, or a fault that
  comes seldom; it is watched in every run with pictures from now on. The memory half alone by turns (223034 to
  230113): 31.6, 34.5 and 34.4 ms against 31.9, 35.1 and 36.1, ahead in each pair as the whole set was. Its
  pictures right again (230926). On in the preset (`VICTORY_RECOMP=ring,readback,sync,alloc,lod`, up5 0b7a89e).
- The card's time in the programs that read title memory by address (`VICTORY_RT_STAMPS=1`, four runs 231536 to
  233359, 33.5 to 36.1 ms): 0.22 to 0.24 ms a frame in each. Not where the slow runs' 3 ms is.
- The preset with the memory half, five more runs (234240 to 000716): 34.3, 33.5, 31.6, 35.0 and 34.3 ms. With the
  three of the pairs, eight runs: 31.6, 31.6, 33.5, 34.3, 34.3, 34.4, 34.5, 35.0; the middle 34.3 ms, 29.2 frames a
  second (35.0 before it). Windows' own counters over these runs (`tools\gpu-watch.ps1`, GPU Engine and GPU Process
  Memory, a minute's average in the room): the 3D engine 96 to 98 % busy, the copy engine 3.5 to 4.1 %, compute
  none, 6.8 to 7.2 GB of the game's memory on the card and 4.9 to 5.1 GB in the PC's memory, in the fast run
  (235503) as in the others. So Windows sees the same work placed the same way; the card takes longer over it in a
  slow run. What is left to look at is inside the card: its clocks, and what the driver set up at the load.
- Where fast and slow runs part, from the evening's logs (a helper's reading, the numbers checked again): every count
  on the CPU's side is the same (4,465 to 4,468 draws, about 203 lists, preparing about 19 ms, 261 or 262 pipelines
  dropped), and the thread that hands lists over waits longer for the card in slow runs, from the first frames of the
  room on: late in the run 25 to 26 ms a frame in 170419 (fast), 28 to 29 in 173547 (slow). So the slow state is
  about 3 ms more work or waiting on the card, fixed at the load. The first suspect is which windows of title memory
  got the card: they go there first come until the 2.5 GB are used, and the totals agree while which ones may not.
  A line a minute now names the windows left in the PC's memory that lists asked for in the last second.
  In six runs with it (two fast, four slow) the windows the card reads from the PC's memory are 560 MB in both fast
  ones and 464 to 784 MB in the slow ones: no line between them. Their addresses change from run to run (the two
  fast runs share 15 of 133), so a list by address names nothing. Moments over the card's budget do not split
  them either (98 % or more: 2 to 26 lines in fast runs, 0 to 13 in slow ones).
- Upstream's split of a big list over several translating threads (`VICTORY_THIN_SPLIT`, ReVIctory PR #51, taken
  onto 0.5.0 as it was merged; upstream measured 30.9 to 35.0 fps on an RX 6800 with a Xeon E5-2696 v3), swapped
  every 15 s in two runs (`VICTORY_AB=15,VICTORY_THIN_SPLIT`): in 220136, a fast run, the phases with it 32.1 to
  33.1 ms against 31.9 to 32.9 without; in 220917, a slow one, 34.3 to 35.3 against 34.1 to 35.2, each phase with it
  0.2 to 0.8 ms behind its neighbours. Here the lists are not what the frame waits for, so splitting them only adds
  work. The pictures are right (`pics32-v5s`). Set aside, off. The two runs also show again that the state is fixed
  for the run whatever is switched in it.
- The card's own code of the dearest passes again, now with the constants switch (`isa.ps1 -Exe -Capture`, a frame
  recorded on 0.5.0, each pass timed on its own):

  | Pass | ms | Registers here (console) | Spills, loads and stores | Instructions |
  |---|---|---|---|---|
  | `CS_GatherRaymarchedLocalLightsClassified20` | 0.84 | 256 (about 120) | 757 / 283 | 14,925 |
  | `CS_ScreenProbes_ActivateRays` | 0.78 | 256 (about 49) | 8,793 / 1,260 | 66,888 |
  | `CS_Gather_Classified_11` | 0.72 | 256 (about 150) | none now | 6,045 |
  | `CS_GenerateShadowMasks_Checkerboard_NoHair` | 0.53 | 256 (about 90) | none | 12,370 |
  | `CS_GenerateShaderBinOffsets` (all waiting) | 0.86 | 21 | none | 635 |

  The constants are read once for the whole group everywhere now, and the pass that spilled 1,034 times no longer
  spills. What `ActivateRays` still has comes from the console's own code: 6,073 compares in chains that load a
  constant and jump by a value the whole group shares, which come out here as 539 compares, 4,758 swaps and the same
  22 values loaded again for each case. Making them a choice without jumps would win 0.24 ms at most. The frame is
  a long tail: 2,531 dispatches take 12.5 ms and 3,291 indirect mesh draws 5.4, and no pipeline takes more than 1.1.
  So the shaders' code is no longer where the last 3 ms are.
- Resizable BAR (2026-12-05). The owner turned on Above 4G Decoding and the ReBAR option of the board's modded BIOS;
  GPU-Z shows BAR0 at 8,192 MB. Windows and the driver still kept a window of 256 MB that the processor can reach,
  until the driver was installed again, 32.0.31041.1004 to 32.0.32029.2010; since then Vulkan shows all 7.98 GB of
  the card's memory visible to the processor. The 0.5.0 copy's preset (the first room, Series S, no frame generation)
  with both, three runs (151444, 152658, 153307): 35.9, 33.9 and 35.2 ms, against a middle of 34.3 in the eight runs
  of the night before without them. So Resizable BAR and the new driver change nothing in the frame. The first run
  after the driver change (150834) had 88.4 ms, with 244 pipelines still being made by the new driver; not counted.
  Pictures right in 152051 (frame 29562: the inmate's shirt and the room). The layer asks Direct3D 12 for upload heaps
  in the card's memory (`D3D12_HEAP_TYPE_GPU_UPLOAD`) and gets `supported=false` on this Windows 10 19045 with
  Resizable BAR on (154021, 35.1 ms), so both of its Resizable BAR paths stay closed here. The layer loads the Agility
  SDK 1.621, so that is not the reason: Microsoft gives these heaps only from Windows 11 build 26080, and a custom heap
  in the card's memory with a processor page property is the same feature behind the same gate. A way around it on
  Windows 10 (memory made in Vulkan and opened in Direct3D 12) is unlikely to open, and would not pay here anyway:
  the lab put all window copies on the card for about 4 ms of the card's work a GB, and what keeps the last 460 to
  880 MB of windows in the PC's memory is room on the card (94 to 97 % of its budget), which these heaps would take
  just the same. So room on the card is the lever, not the way the bytes get there.
- The full list of views with Resizable BAR (`VICTORY_VIEW_HEAP` unset; the preset keeps the small one made for the
  256 MB window). It needs its own set of translations: the first two runs without them were 54.0 and 55.8 ms with 377
  and 43 pipelines still being made, not counted. Made beforehand, one pair (162207, 162814): 35.0 ms against 31.9,
  and the time preparing a frame 11.7 against 12.0 ms, though the full list was to save that side work. The pair with
  pictures 43.2 against 42.9 ms. No gain on its own counter or the frame; set aside, the small list stays.
- From upstream's 0.6.0 onto the 0.5.0 copy: the fix for the sky going black for single frames with the title's
  buffers in place at level 2, as the preset has (ReVIctory PR #128, taken whole), and the guard that keeps a cached
  float from standing for a DPP or SDWA move (PR #135, the one place 0.5.0 has; 158 of 25,985 translations change, so
  the translator's version is now 17). Pictures right with both (170659). Then three things that each should leave more
  of the card for the windows, one run each against the preset in the same set (164222 to 170052), with the counters
  that should move:

  | Run | Frame (ms) | Textures the card had no room for (made at a few levels) | Windows left in the PC's memory |
  |---|---|---|---|
  | Preset | 33.7 | 4,861, 66 MB | 648 MB |
  | Top level dropped from big texture copies (`VICTORY_TEXTURE_MIP_DROP=1`, upstream 17d8931, windows to 3 GB) | 34.8 | 2,402, 35 MB | 740 MB |
  | Room kept for render targets 1.5 GB instead of 3 (`VICTORY_CARD_ROOM_FOR_TARGETS_MB=1536`) | 34.9 | 6,578, 141 MB | 772 MB |
  | The window over the whole screen without a frame (`VICTORY_BORDERLESS=1`), so Windows need not compose it | 35.0 | 0 | 876 MB |

  The dropped level halves the textures made small, so it does free room, but the windows do not take it: they reach
  their cap while the world loads, and later ones stay in the PC's memory. Pictures right and a little softer
  (frame 28402). Set aside until windows can take room later in a run. The smaller room for targets settles as upstream
  PR #143 means it to (our targets stop at about 1.3 GB, under half of 3 GB, so the room never settled), but both
  counters get worse: that room is what keeps textures from filling the card before the windows come. Not taken, and
  #143 not either. A frameless window gives nothing that shows over a run's spread; the composing it saves is a small
  copy. Upstream's other news (the indirect-argument limit off in release builds, said to save 2 ms on an RX 9070 XT;
  geometry on the card in VIctory-xmem PR 611; the 174 MB block kept on the card in another port) is listed for later.


**What would change it:**

- The copy on 0.3.0 shows a fault the pinned one does not (a lost device, a wrong picture): A until it is fixed.
- A newer ReVIctory is faster again: B again, measured the same way.
- A base is measured 30 % faster on an RDNA 2 or 3 card with 8 GB: C.
- One pass is found to cost 3 ms or more: D for that pass.

**Where the last 3 ms may come from**, each to be measured, none promised. The lab's ceilings (section "A lab for one
frame") are the largest: the second queue for the game's compute (4.2 ms at most; two other projects lost time with
it, because the layer's own steps put 25 to 30 waits between the queues; in our lab each compute run on its own queue
cost 0.3 to 0.4 ms more, so it is set aside), the limit on indirect arguments (2.6 ms at
most; the dispatch alone, without its wait, was read and cannot keep its arguments right), and the game's memory read over the bus (written blocks
0.9 ms, blocks only read 1.25, the 174 MB block of constants and skinning 1.3; mapping that block's pages to the card's
memory removed the device). Then half floats in the game alone, and the compare chains of the ray pass. Leaving out
waits between joined parts gave nothing (`VICTORY_JOIN_DRY`).

## 12. The open world (2026-12-06)

The owner played the open world on the up5 diagnostics build on 2026-12-05, about 22:00 to 23:40, the 1920x1080
window stretched to the 2560x1440 desktop, with the driver's frame generation. Their report, not yet measured by a
tool: the stretched picture looks good and the game is playable; the city runs 15 to 20 real frames a second (about
30 with frame generation); drops and hitches make it feel like stutter; interiors are too bright or black.

The interiors have a known cause. With the ray structure builder off every ray the title traces misses, and the
preset's stand-in adds no light where they miss (`VICTORY_AMBIENT=bounds`, chosen in the cutscene, 9b above; it
said then that dark rooms were not checked). The builder on costs about 40 ms a frame (up5 `docs/fork-ray-tracing.md`),
so the fix is the stand-in tuned in interiors (backlog B36).

`crashes.log` has three abnormal ends from the session. Process 13548: no frame begun for 20 s at frame 1659, then
the title's own break (0x80000003) at `victory-image-b99f876b74d4a77f.dll+0x2219650` in a thread that starts at
`+0x2215eca`, near the watchdog larp #55 reports at `+0x2215c35` on the same build; the FSR 4 pipelines the title
asks for fail to load from its own code (`DeserializeComputePipelineStateX ... 0x80004001`) and fall back, as in
every run. Processes 13792 and 1756: the device reset (0x887A0007, DXGI_ERROR_DEVICE_RESET) with 2 and 1
submissions sent ahead (`VICTORY_RELAY=1`). Three in about 100 minutes (backlog B55).

The owner's progress went into a save profile of its own (`save-profiles/`), so the cell's save in `saves/` is
untouched. A copy, `City1`, is what the test runs boot (`VICTORY_SAVE_PROFILE=City1`), so the owner's own save is
never written by a test; both are backed up in `C:\vt-pr\saves-spots`.

"Gone Fishing", the mission issue #3 crashed in on release 0.1.1: the owner reports it passes on the up5 engine
(ReVIctory 0.5.0 with our changes, which include upstream's AMD crash fixes c8e29fa; the released engine 925ac0a
has none of them). That is the case for release 0.2.0.

**The city's baseline** (plan C1, 2026-12-06, about 01:20 to 01:50). Three boots of `City1` on the up5 diagnostics
build with the preset and the v5 shader switches (constants port, clean-up 63, half floats), Series S, FSR 3 quality,
no frame generation, one Enter, nobody at the controls. The save stands Jason on a porch by a street by day, traffic
and a bird moving (picture right, frame 32403 of the first run). The window was on the second monitor and not in
front (`focused=false`, so Windows gave the game no foreground boost; the cell's runs had it in front), and the
game muted. Scored over the last 180 s (`run-medians3.ps1`, the card's clock lines by `card-busy.ps1`):

| Run | Frame (ms) | fps | Range of the lines (ms) | The card busy | Card idle a frame (ms) | of it behind our submitting thread (ms) | Draws |
|---|---|---|---|---|---|---|---|
| 011851, with pictures every 8th frame | 57.4 | 17.4 | 49.1 to 79.5 | | | | |
| 012645 | 46.5 | 21.5 | 40.7 to 55.2 | 74 % | 12.5 | 5.7 | 8,436 |
| 013950 | 44.0 | 22.7 | 40.3 to 49.4 | 82 % | 8.1 | 4.5 | 8,302 |

So the city is 44 to 46.5 ms where the cell is 34.3, and unlike the cell the card is not the whole limit: it stands
idle 8 to 12.5 ms a frame, about 5 of them while our submitting thread works and the rest while the title has not
submitted. Its own work is about 35 ms, as in the cell, over nearly twice the draws (8,300 to 8,400 against about
4,400). The goal in the city needs both: the idle time gone (thread side: our submitting thread and the title's own
threads, backlog B37 and the recompiled functions) and about 2 ms off the card. Presents over 150 ms
(`VICTORY_PANEL_LOG`): all 18 and 30 of the plain runs fall in the load; none once the world stands, so standing
still does not show the drops the owner feels while moving. Those need the hitch counter in the owner's own play
(T5). Not measured yet: whether the second monitor, the missing foreground boost or the mute change the frame.

Where the threads run, swapped every 10 s in the city (`VICTORY_AB=10,VICTORY_LANE_CORE,VICTORY_TITLE_FREE`, run
020103, phases 14 to 40 after the load, the middle of each phase's median): neither 43.3 ms, our submitting thread on
a core of its own 44.6, the title's threads on any processor 44.5, both 45.0. The phases wander from 40.1 to 49.0 ms
on their own, so none of the three is ahead. As in the cell (section 11), where the threads are put does not give
the card its idle time back. Set aside, off.

The guard's hot pages left unguarded for 60 frames (`VICTORY_GUARD_HOT=60`, swapped every 10 s, run 023728, phases
14 to 41): 41.45 ms with it against 41.95 without (middle of the phases' medians), ahead in 9 of 14 pairs, and the
submitting thread's work 22.9 ms against 23.4 (`ab-thread.ps1`). Half a millisecond on its own counter, the first
thread-side gain in the city. It goes into the preset after a run with pictures (pages left unguarded could show
stale data), not into 0.2.0, which is being measured as it is.

The card kept awake by turns (`VICTORY_CARD_AWAKE=turns`, 20 s each, run 025506, the last 300 s, `turns-split.ps1`):
41.0 ms awake against 42.0 asleep, 21 and 23 lines. So the preset's `VICTORY_CARD_AWAKE=1` is worth about 1 ms in
the city and stays; it is not what makes the cell's slow runs (B2 asked that in the cell, still open there). This run
drew 5,591 draws a frame with the card 90 % busy, against 8,300 to 8,400 and 74 to 82 % in the baseline runs, at the
same spot: the city changes from boot to boot (traffic, people, the hour), so in the city only swaps inside one run
compare cleanly, and boots by turns need more runs than in the cell.

The plan moves the city first (`playbook/plan.md`, steps C1 to C5): its baseline, a hitch count beside the middle
frame, stutter by its cause, the interior light, and which of the card or the threads limits the city.

Release 0.2.0 before it ships (R4): the plain build of the release tree (44406e7 with the new patch), the window on
the second screen and not in front, the last 180 s of each run.

| Place | Run | Build | Frame (ms) | fps | Card busy | Draws |
|---|---|---|---|---|---|---|
| City | 031002 | plain | 39.7 | 25.2 | 96 % | 5,612 |
| City | 031811 | diagnostics | 41.3 | 24.2 | 88 % | 5,465 |
| City | 033125 | plain | 38.8 | 25.8 | 95 % | 5,460 |
| City | 034558 | diagnostics | 37.9 | 26.4 | 93 % | 5,346 |
| City, 15 minutes (last 13) | 040152 | plain | 35.3 | 28.3 | 97 % | 5,424 |
| House (default saves) | 042523 | up5, diagnostics | 37.3 | 26.8 | 83 % | 4,761 |
| House (default saves) | 043130 | plain | 36.7 | 27.2 | 87 % | 4,586 |
| Cell (`Cell1`) | 044501 | plain | 36.7 | 27.2 | 91 % | 4,370 |
| Cell (`Cell1`) | 045108 | plain | 37.6 | 26.6 | 88 % | 4,637 |

No lost device, no hang, the 15 minutes included. In the city these boots drew about 5,500 a frame with the card
nearly full, where the baseline boots drew 8,300 with it 74 to 82 % busy; so the city's limit moves between the
card and the threads with what the boot puts on the street. The release equals up5 at the house (36.7 against 37.3).
The cell at 36.7 and 37.6 ms is slower than section 11's 35.0 middle; these runs had the window on the second screen
and not in front, which section 11's did not, and that is not measured on its own yet. The diagnostics build's
pictures (043854) show the cell right, and the house (041916) with its light too strong, the interior problem.

## 13. larp-amd on this PC (2026-12-06, afternoon)

The engine base moved to larp's AMD channel (`playbook/plan.md`, L1 to L5). Every boot below is City1, standing,
the Series S at 1920x1080 with FSR, frame generation off, the 33.3 ms cap, muted on the second screen, scored over
its last 180 s by `score-larp.ps1`. "Ours" is larp 2a5bc74 with our commits, the three CPU switches
(`LARP_SSE4A_PATCH`, `LARP_AUDIO_DECODE_THREAD`, `LARP_FRAME_THREAD_PRIORITY`) and 512 MB of kept mips.

| Run | Build | Change | Frame (ms) | fps | Over 100 ms | Card busy | Draws (median) |
|---|---|---|---|---|---|---|---|
| 151322 | plain larp | (L1, boot 4) | 50.8 | 19.7 | 27 | 79 to 82 % | |
| 152323 | ours | baseline | 53.6 | 18.7 | 86 | 78 % | 8,485 |
| 155831 | ours | FSR 0.5, `LARP_TEXTURE_DETAIL=1` | 51.9 | 19.3 | 69 | 73 % | 7,727 |
| 160844 | ours + `card` | the above, `LARP_UPLOADS_ON_GRAPHICS=1`, `LARP_CARD_TIMES=1` | 51.6 | 19.4 | 50 | 82 % | 8,316 |
| 161526 | ours + `card` | the above without uploads on graphics, the title's `lod_scale = 0.5` | 51.7 | 19.3 | 20 | 76 % | 8,359 |
| 162106 | ours on v1.1.12-amd | CP1's settings; first boot after the pipelines were made again | 50.1 | 20.0 | 15 | 77 % | 8,205 |
| 170021 | ours on v1.1.12-amd | the same, warm; the thread sampler ran during it | 51.3 | 19.5 | 54 | 73 % | |

What holds the frame (170021, `C:\vt-pr\tools\thread-cpu.ps1`, each thread's share of one core over 10 s, three
samples): the 14 busiest threads all start in the title image (`+0x2215ea0`, its thread start). One runs 74 to 92 %
of a core, one 56 to 60 %, twelve 30 to 45 %; larp's own threads stay under 34 %; 9 to 11 of 28 logical processors
busy. The title's main thread on this Xeon (slow single core) is the limit, and the card's "not yet sent" waits are
that thread.

Where the card's time goes (`LARP_CARD_TIMES`, 153156, about 54 ms frames, the graphics queue's timestamps summed
by what ran): 36.7 to 40.3 ms of the queue's time a frame, of which about 20 ms is draws, dispatches and the layer's
own work and 17 to 26 ms is the card between lists: 10 to 17 ms with the next submission not yet sent, 6.4 to 7.3 ms
with one sent and held behind a wait for the copy queue, 2 to 4 ms after texture uploads and mip copies. larp's busy
share counts a held submission as busy. With the uploads on the graphics queue (160844) the copy queue's wait is
gone and the uploads take 11.2 to 11.6 ms of the graphics queue a frame, so on the copy queue they had overlapped
with drawing; the frame did not change.

So on this PC larp's city frame is the processor's side and the uploads of the game's memory over PCIe 3.0 x8, not
the card's drawing. That fits what moved nothing: render size, texture detail and the title's settings (the Series
S already sets the ray-traced shadows and `bvh_quality` low). The title took `lod_scale = 0.5` at its first apply and
drew as many as before: its LOD start-up writes 1.0 again later, as on ReVIctory (`playbook/game-patch.md`).

Against release 0.2.0 at the same spot: 0.2.0's release boots drew about 5,500 a frame at 35 to 41 ms; the city
baseline boots of the same evening drew about 8,300 at 44.0 and 46.5 ms (section 12). larp draws 7,700 to 8,500
here, so like for like it is about 5 to 7 ms slower a frame, not 15.

Memory (154900, `LARP_MEMORY_REPORT=1`): 16.2 GB private on 16 GB of RAM with 8.6 GB in the working set and up to
13,400 pages read in a second; the card's own memory at 6,602 of a 6,728 MB budget, 1,815 MB of kept textures dropped
in 30 s to stay under it; 7.7 GB committed as write-combined buffers shared with the card, 1.7 GB of it in RAM; the
title's heaps 4.3 GB; the process heap 3.0 GB.

The `extreme` fork's notes (source read only), same card with an i5-12400F and 32 GB: larp 1.1.6-amd about 32 real
fps standing in their heavy city with `lod_scale = 0.5`, their ReVIctory fork 28; they name the processor the limit.

### The release preset (2026-12-06, evening; release 0.3.0)

Our build on v1.1.12-amd (b490ea3) with `presets\larp-rx7600.txt`, warm cache, one boot each:

| Boot | Middle frame | Frames over 100 ms | Note |
|---|---|---|---|
| CP5, City1, before the ports below | 51.3 ms (19.5 fps) | 54 | |
| CP6 (183657), City1, the preset without DRED | 43.7 ms (22.9 fps) | 10 | draws about 7,000 (the hold keeps `lod_scale` at 0.5) |
| 185241, City1, the preset with `LARP_D3D12_DRED=1` | 47.3 ms (21.1 fps) | 3 | the release |
| House1, without DRED, 3 boots (one with only CP5's switches) | | | device lost at world entry each time (0x887A0006) |
| House1, with DRED, 2 boots | 46.5 and 44.9 ms | 48 and 15 | interiors lit right |

The ports in CP6: larp PR #424's six `LARP_OPT_*` CPU cuts, `LARP_HEAP_DEDUP` (4 to 6 % of the large fed-heap ranges
announced are sent), `LARP_COPY_RUNS_ORDERED`, `LARP_JOURNAL_INDEX`, `LARP_CLZERO_PTR_LOOP`, `LARP_LOD_HOLD` (puts the
title's 1.0 back to 0.5 after its start-up). All together, so which of them gave the 7.6 ms is not split. DRED's forced
breadcrumbs change the driver's work enough that the house's hang goes away; why is open (a stack of the hang with
DRED's page-fault part alone, or larp's issue #430's fixes, are the next steps).

### The clzero patch (2026-12-06, night; release 0.3.1)

After the release the owner's own save (profile emy, frame generation on) lost the device at world entry with DRED
on, and passed with it off (192737: 52.4 ms rendered, 43 frames over 100 ms, frame generation on). So DRED is no cure
for the hang at world entry, and 0.3.1's preset leaves it off.

The `console instructions:` counter of that boot showed the title's first clzero loop (`clzero; add rax, 40h; cmp rax,
limit; jb`) trapping about 30,000 times a second in the world: 609,311 at 22:29:12, 3,686,869 at 22:30:54, about 200 MiB
a second zeroed by the exception handler. larp already did each loop run in one exception; `LARP_CLZERO_PATCH=1`
(ours) replaces the loop at its first fault by a jump to a stub that does the same work with `rep stosb` and leaves
`rax` and the flags as the loop does (a unit test runs the stub against an unaligned start). The count then stays at
the 5 places patched during boot.

| Boot | Middle frame | Frames over 100 ms | Note |
|---|---|---|---|
| CP6 (183657), City1, the preset without DRED | 43.7 ms (22.9 fps) | 10 | the baseline, the same evening |
| 194005, City1, CP6 with `LARP_CLZERO_PATCH=1` and `LARP_WAIT_SPIN_US=50` | | | device lost at world entry (0x887A0005 then 0x887A0006) |
| 194224, City1, CP6 with `LARP_CLZERO_PATCH=1` | 41.9 ms (23.9 fps) | 2 | 87 over 50 ms, the card busy 84 %, pictures right |

`LARP_WAIT_SPIN_US` is larp PR #1629 by vanya890 (title waits polled briefly before blocking; 6 to 8 % on a 5800X3D in
the research report). It is parked on the branch `park/wait-spin` of our larp checkout and not in the patch: the one
boot with it lost the device, and the hang at world entry comes and goes, so one boot proves nothing either way.

### The 40 ms wall (2026-12-06 night to 2026-12-07; release 0.3.2)

Two more fixes of ours, then a hunt for what holds the frame at about 40 ms, several guesses per boot where a boot
could answer them together (a switch stepped every 30 s inside one run, or counters logged beside the frame lines).
Every boot is City1 standing, FSR at half size, scored over the world's last 180 s unless said.

| Boot | Change from the line above it | Middle frame | Over 50 ms | Note |
|---|---|---|---|---|
| 194224 (0.3.1) | | 41.9 ms | 87 | the release |
| 220153 (A) | `LARP_MWAITX_PATCH=1`: the title's monitorx/mwaitx spin waits (about 24,000 traps a second) patched once | 40.8 ms | | pictures right |
| 224521 (C) | `lod_scale=0.35,small_cull_threshold=1.5` | 39.9 ms | | the same street |
| 231829 (G) | `LARP_WAIT_SPIN_US=50` | 40.1 ms | 18 | against 30 to 45 in the boots without it |
| 232934 (H) | FSR at a third (0.333) | 40.1 ms | 29 | the card is not what holds the frame |
| 233550 (I) | `LARP_CORES=title` (each console processor its own core) | 44.4 ms | 246 | worse; not used |
| 234456 (J) | FTZ/DAZ A/B on the title's threads | 40.3 ms | 32 | the title sets FTZ/DAZ itself (MXCSR 0x9fbf); the A/B turned itself off |
| 235509 (K) | every mirrored title buffer on the card (`LARP_CARD_LEAST_KB=64`) | 40.5 ms | 14 | no mirrored copies here: the buffers are fed or uploaded copies, already on the card |
| 000427 (L) | wait spin stepped 0, 50, 500, 2000 µs every 30 s, 3 rounds | 39.7, 39.5, 40.3, 41.7 ms | 19 | 50 µs caught 63 % of about 30,000 waits a second, 2 ms 94 % |
| 002546 (M) | `LARP_LARGE_PAGES_MB=3072` hours after a reboot | 40.2 ms | 19 | 194 of 1,617 MB got large pages, the rest error 1450 |
| 003416 (N) | the same right after a reboot | 39.9 ms | 36 | all four regions (1,617 MB) in large pages; no gain |
| 004013 (O) | release 0.3.2's preset (no large pages), 15 minutes | 39.5 ms (25.3 fps) | 126 | 1 over 100 ms in 23,095 frames; no device loss; pictures right |

What the boots show, beside the frame:

- **The card is not behind.** At each present the card has finished everything before it (0 presents in flight;
  the present lands 0.3 ms after the call), and the thread that submits never waits for the card. The card's 85 to
  89 % "busy" is the title's submissions spread over the frame, and it barely moves with a third of the pixels.
- **No thread of the process runs at 100 %.** Twelve job workers of the title run at 48 to 66 % of a core each and
  sit blocked in `WaitForSingleObjectEx` 28 % of the time (`LARP_SAMPLE`). Their time is the title's own code
  (vector math, `exp2f`, `memmove`); larp's own code is under 1 % on them.
- **Memory is not it.** In play 2 GB of RAM stays free and the page reads are mostly 0 to 200 a second
  (`Win32_PerfFormattedData_PerfOS_Memory`). Large pages for the title's 2 MiB-page reservations changed nothing.
- **Waking is not it.** Polling longer before a wait blocks catches more of the waits and makes the frame slower: the
  spinning takes processor time from the title's jobs.
- **The power plan is not it.** It is already "Ultra Performance" with the processor's least state at 100 %.

So the 40 ms are the title's job graph at this Xeon's speed per core: about 2.9 GHz on Broadwell cores, where the
Series S runs Zen 2 cores at 3.6 GHz. larp 1.2.0 has no change for the title's processor work (its 69 commits since
our base are shaders, ray tracing and pipelines), so it would not move this either. What is left on this PC is less
work for the title's jobs (world detail and culling, as above) and frame generation for what is shown.

Release 0.3.2's preset adds `LARP_MWAITX_PATCH=1`, `LARP_WAIT_SPIN_US=50` and the 0.35/1.5 world detail. The
diagnostics stay in the patch, each off unless set: `LARP_SAMPLE` with each thread's MXCSR, `LARP_FTZ_AB`,
`LARP_WAIT_SPIN_AB` and `LARP_WAIT_SPIN_ALERTABLE`, `LARP_CARD_LEAST_KB` and `LARP_CARD_MOST_MB`,
`LARP_LARGE_PAGES_MB` (it needs the Windows right "Lock pages in memory"), and `LARP_DSP_ASYNC` (the reverb's
convolution on a thread of larp's: the audio thread 7 % lighter, the frame the same, not yet heard by a player).

### The hang at world entry (2026-12-07; release 0.3.3)

Players on AMD cards under Windows 10 reported the device lost when the world first shows (0x887A0006,
`DXGI_ERROR_DEVICE_HUNG`) on 0.3.1 and earlier; here House1 (a save inside a house) lost it in about 70 to 75 % of
boots on 0.3.2. The owner ruled out the registry's `TdrDelay` and device-removed data (DRED costs about 3.6 ms a frame
and did not stop it, section above), so the cause had to be found in larp. Each arm is House1 with 0.3.2's preset
plus one switch, up to 3 boots, stopped at the first loss:

| Arm | Boots passed | What it tells |
|---|---|---|
| `LARP_WINE_NO_SPARSE` (no reserved buffers at all) | 4 of 4 | the hang is in reserved (tiled) buffers |
| every indirect argument clamped to the buffer (diagnostic) | 4 of 4 | read later as a change of timing, not the cause |
| the same, clamped only where the arguments come from | 0 of 1 | |
| a wait between the indirect arguments' writes and their use (diagnostic) | 1 of 4 | not a race on those arguments |
| reserved geometry buffers made whole | 0 of 1 | |
| the positions' pool made whole | 0 of 1 | |
| the positions' pool and the structure memory made whole | 3 of 3 | |
| the structure memory made whole | 3 of 3 | the cause |
| structure memory kept reserved, its chunks never unmapped | 0 of 1 | no chunk had gone idle before the hang either |
| 0.3.3: structure memory whole on AMD by default, with the five ports below | 3 of 3 | 033130, 033411, 033645 |

larp keeps three kinds of large buffers in reserved memory and maps 1 MiB or 64 KiB chunks to them on the graphics
queue as they are used: the ray tracing positions' pool, the title's memory for acceleration structures, and streamed
geometry. Only the structure memory matters: with it whole the house passed 6 boots of 6, with either of the others
whole it was lost at once. The boot with chunks never unmapped lost the device without one chunk of structure memory
ever going idle, so the hang is not a read of an unmapped chunk; acceleration structures built in and read from
reserved memory hang this driver as such. `LARP_WHOLE` (ours) names the kinds made whole (`positions`, `structures`,
`geometry`, or `none`); unset, it is `structures` on AMD and none elsewhere, so no preset line is needed.

The cost in City1, the fix alone against 0.3.2 the same night: 40.1 ms against 39.9, the card's dedicated memory at
most 6.9 GB against 7.0 (`\GPU Process Memory(*)\Dedicated Usage`). With the five ports: 39.9 ms (25.1 fps), 29
frames over 50 ms, 1 over 100 ms (the worst 303 ms) in 5,053 frames, no device loss.

The ports, taken from other larp forks for this Xeon and its 16 GB, each with its author kept:

- **DirectStorage** (larp PR #1549, Zeref): its workers capped by RAM, 4 on 16 GB or less instead of one per
  logical processor (28 here), at below-normal priority, with head-of-line fairness in staging.
- **Pipeline variants** (#1277, Bud-Open, and #1640, hederbrian): a quad-mask variant of a pipeline spends none of the
  title's wait budget and never holds its frame; the draw uses the whole-quad pipeline until the variant is made, and
  then the variant stays. `LARP_QUAD_VARIANT_WAIT=1` waits as before.
- **larp's own threads** (#1576 and part of #1587, eyyun; #1447, ExzoTikStyle): slots freed with a stamped prefix
  cursor instead of a rescan of the queue, the write watch's clean-guard scan without allocations and a fast path for
  a single block, and a submission's cross-queue touch built only when another queue asks for it.

Left out: the diagnostic switches of the arms above (kept in a stash of our larp checkout, not in the patch).

### The first start, and larp 1.2.3 (2026-12-07; release 0.4.0)

The patch now sits on larp's AMD release 1.2.3-amd.2 (`dfb8574`) instead of 1.1.12-amd (`ce34809`), and adds
upstream's shader translator speed-up (larp PR #2233, bit-exact; its cache key changes, so 0.3.x's cache is made
again). The first start was the players' main complaint: 34 to 35 minutes at the menu up to 0.3.3.

Where the time goes, counted per worker in larp's own counts line: with AMD's driver cache (`%LOCALAPPDATA%\AMD\DxcCache`)
already holding the card's code, 93 % of the workers' time is our translation to DXIL and 7 % the driver. Translation
needs no driver lock, so while the title is held at the menu it can run on more threads than play does:

| Run | Driver cache | Threads making / driver creations at once | Pipelines at the menu | RAM peak |
|---|---|---|---|---|
| 120423 | holds them | 4 / 4 | 22.8 min | |
| 125219 | holds them | 12 / 12 | 11.2 min | 9.5 GB |
| 132214 | empty for the new DXIL | 12 / 4 (as released) | stopped at 15 min, most made | |
| 133644 | the rest of the run above | 8 / 8 | 7.6 min for the last 17,470 | 9.2 GB |
| 134456 | later start | 12 / 4 | 10 s, all 84,194 from the cache | |

With DXIL the driver has not seen (the first start of every player on a new engine), the driver's compile is the
larger part: 4 threads at 100 % inside the driver, about 10 s for a large compute pipeline. So the release makes
pipelines on 12 threads at the menu on 16 GB (16 up to 64 GB, 24 above), and lets as many reach the driver at once
as play uses (4 on 16 GB, at most 8 on AMD): the RAM peak stays under 10 GB, and the compiler's own crash guard
keeps its meaning. A worker the driver's compiler crashes under gives its place back. 8 driver creations at once
were fine here (9.2 GB) but are not the default; `LARP_PRELOAD_THREADS=n` sets both counts for a test.

City1 on the release build (134456, 15 minutes): 39.2 ms in the middle (25.5 fps), 25.2 fps on average, 95 frames
over 50 ms and 1 over 100 ms (the worst 308 ms) in 23,229 frames, the card busy 89 %, no device error. Against 0.3.3's
recorded 39.9 ms over 3 minutes and 0.3.2's 39.5 ms over 15, not run by turns the same evening. House1 (140148)
entered the world and ran 2 minutes without a device error: 37.7 ms in the middle, 10 frames over 100 ms.

Not ported: larp's warm manifest (#2007, on its main branch only).

### The world-entry hang again, and the first frames that trace (2026-12-07 and 08; release 0.5.0)

After 0.4.1, House1 lost the device at its first world frame (`DXGI_ERROR_DEVICE_HUNG`, 0x887A0006) in every boot of
the 0.5.0 picks, and in one boot of released 0.4.0's own engine (223031). Rebuilt and tried again, 0.3.3's engine
entered the house twice and then lost the device once. So `LARP_WHOLE` had lowered the rate, not removed the cause,
and 0.3.3's 6 of 6 and 0.4.0's 1 of 1 were partly luck. The hang comes about 0.65 s after the first dispatch that
traces is bound, with 6 submissions in flight. The arms, each on the 0.5.0 engine with House1's save, muted, nothing
else changed (diagnostic switches made for these runs only, not in the patch):

| Arm | Entered the house |
|---|---|
| `LARP_RAY_TRACING=off` (host ray tracing off, as below tier 1.1) | 3 of 3 |
| every dispatch that traces dropped | 3 of 3 |
| the dispatches of the 7 table programs dropped, the 6 replaced ones kept | 3 of 3 |
| the 6 replaced programs dropped, the table ones kept | 3 of 3 |
| every dispatch kept, the top-level structure empty | lost |
| every dispatch kept, no structure built | lost |
| the ports of 0.3.3 off | lost |
| every reserved buffer whole | lost |
| larp's fast bind off | lost |
| one queue for everything | lost |
| UAV barriers around every dispatch that traces | lost |
| device-removed data, page faults only | 1 of 2 |
| device-removed data, full | 2 of 2 |
| D3D12 debug layer | not available on this PC (0x887A002D), lost |
| 0.3.3's engine, rebuilt | 2 of 3 |
| the dispatches that trace dropped for the first 300 frames | 3 of 3 (033640, 033949, 034306) |
| the dispatches that trace held back for the first 60 frames (the release) | 5 of 5 (034758, 035110, 035426, 035742, 040102) |

What the first frames trace does not matter: an empty scene with no structure built hangs as well, and either half of
the programs alone, held back, lets the house in. Device-removed data in full mode makes the driver slower to take
work and passes, as it did in 0.3.0. What matters is when: the first frames that trace land while the world is still
loading. With no tracing then, the device was never lost.

So larp holds back the dispatches that trace (they are dropped, as on a card below tier 1.1, and the title's
structure calls still build) for the first 60 frames that would trace, on AMD cards, and again after a stretch of 30
frames without any (`LARP_RT_HOLD_FRAMES=n` sets the count, 0 turns it off; ours, `rt.rs`). For about two seconds the
light is wrong, as with ray tracing off (the 0.6.0 subsection below); after that it is the same, checked by eye on the
house. `LARP_RAY_TRACING=off` turns host
ray tracing off altogether, for a card or driver where the hold is not enough.

House1 with the hold: 26.0 to 26.7 fps in the middle (37.4 to 38.5 ms), 23.6 to 25.4 on average, against 22.3 fps with
device-removed data on in 0.3.0. City1 with it (040419, 2 minutes, the PC in use): 40.1 ms (24.9 fps), no device
error. City1 on the 0.5.0 picks before the hold (222148, 3 minutes): 39.2 ms (25.5 fps), 13 frames over 50 ms, 1 over
100 ms, 15.9 GB private against 16.2 GB on 0.4.0.

The rest of 0.5.0 is cherry-picks from larp's pull requests, none in the shader translator, its cache or the
pipelines, so the translation cache's key is the same and 0.4.x's caches load (16 to 32 s in every boot): #2378 sparse
unmaps after the copy queue's writes, #2389 barrier scopes, #1774 the readback seqlock, #2537 realloc bookkeeping,
#2248 the title watchdog, #2231 dropped mip reads, #2988 NVIDIA's heap in `play.log`, #1450 residency priorities,
#1717 small GPU-owned copies in shared heaps, and vanya890's host RAM floor at 1/8 of RAM (768 to 4,096 MiB). Ours: a
DirectStorage request whose file bytes do not decode is read once more, and the log names the file. Left out: #1230
and #1557 (with them City1 lost the device at world entry twice, 221442 and 221829), #1448 (it rewrites the retirement
our `retire_release_at` uses), and de9b7f49 (its base is missing).

### Ray tracing off, and F11 (2026-12-08; release 0.6.0)

The launcher was to get a ray tracing switch, for 4 GB cards above all. Three ways to turn it off, on 0.5.0's engine,
muted and on the second screen:

| Way | What it gave |
|---|---|
| larp's own off, `LARP_RAY_TRACING=off`: the title's structure calls build nothing and every dispatch that traces is dropped | The light is wrong. In the house (065323, against 040102) the rooms are blown out and pink; in the city (064910, against 040419) the sky is dark with a purple cast and the whites are blown. What the tracing programs write is left as it was. The card's own memory 5,889 MB in the city against 6,339 with it on (071523), the memory shared with the card 790 MB against 901. City1 24.8 fps, House1 25.8 with 44 frames over 100 ms: no frame gained, as the frame here is the processor's |
| every program traces our empty top level and nothing is built (rays hit nothing) | City1 lost the device (`DXGI_ERROR_DEVICE_HUNG`) about 4 s into the world, after the 60 held frames (070228), as House1 had without a hold in the arms above. Not taken further |
| the title's own settings: ray-traced sun, local and distant-light shadows, moving shadows, global illumination and `bvh_quality` at their lowest (070657) | On Series S all but two are at their lowest already. City1 24.9 fps, the card at 6,484 MB: nothing to measure |

VIctory-LITE turns rays off in its own engine by answering every ray as a miss and lighting the scene with a made-up
stand-in for the indirect light (its `ambient.rs`), much larger work than a switch. So 0.6.0 keeps ray tracing on in
every profile. The launcher's Off sets larp's own off, and says what the picture looks like: it is for a card lost at
world entry, or one that runs out of memory, where half a gigabyte counts.

F11 in the game (ours, `settings.rs`): City1 (071854) with the hook that pressed it twice, 20 s apart. FSR frame
generation went on at 2x, 48.5 to 49.0 pictures a second shown with 21.1 ms between them in the middle, and off again.
Launched by `run-larp.ps1`, which sets `LARP_FRAME_GENERATION=0`, F11 says that the variable fixes it and changes
nothing; the launcher never sets that variable.

### The launcher answers a lost card by itself (2026-12-08; release 0.6.1)

0.5.0's and 0.6.0's notes told players with a card still lost at world entry to type `LARP_RT_HOLD_FRAMES=300`, or to
turn ray tracing off. A player should not have to. So when a run ends with `0x887A0005` or `0x887A0006` on an AMD card
and the world had only just shown, the launcher changes its own settings for the next start (`play.rs`,
`change_after`): the first time it sets `LARP_RT_HOLD_FRAMES=300`, ten seconds of held frames where larp's default is
two; the next time it turns ray tracing off. The Play page says which, and the Video page turns ray tracing on again.

"The world had only just shown" is read from larp's log: one of its last two counts of draws (the host's line every
five seconds) is under a thousand, a menu's or a loading screen's. All 42 runs of 2026-12-07 and 2026-12-08 that lost
the device had 0 or 1 lines with a thousand draws or more before the end, so each one would count; a run that played
for minutes in the world has dozens. A card lost later in the world, or one of another maker's, changes nothing: that
is not the fault the hold answers.

### From Potato to Ultra (2026-12-08, evening; release 0.7.0)

The owner asked for the best settings for this PC, and for the other end too: the "potato" settings players use to
run Red Dead Redemption 2 on weak PCs, where the game is made as ugly as it takes. Those players go below the menu's
lowest values by editing the settings file: the shortest draw distance, no grass, the lowest textures and a render a
fraction of the screen's size. larp's settings.ini is the same kind of file, so the question was where its lowest
values stop, and whether the frame follows them. The frame here is the processor's (the 40 ms wall above), so what
counts is how many objects the title prepares and draws, not the picture's size.

larp stopped some keys above where the title goes. The engine now offers lower values (`larp-game/src/settings.rs`):
`lod_scale` 0, 0.1 and 0.2 (0 is 50 m of detail; the title's own is 1, 1000 m), `grass_lod` 0 and 0.1,
`small_cull_threshold` 3, 6 and 8, `manual_mip_bias` 2, 3, 4 and 6, water reflections of 64x32 and 128x64, a
**potato** picture size (a quarter of the screen each way, 480x272 for 1920x1080) and texture detail **3 levels down**.
None of these touch the shader translator, so the cache is kept.

City1, 180 s in the world, muted on the second screen, each against the same evening's baseline:

| Run | Settings | Frame (middle) | Over 50 ms | Draws | Card busy |
|---|---|---|---|---|---|
| 134611 | 0.6.2's RX 7600 profile: `lod_scale` 0.35, `small_cull_threshold` 1.5, FSR performance, textures 1 down | 43.3 ms, 23.1 fps | 359 | 6,585 | |
| 133932 | `lod_scale` 0.25, `small_cull_threshold` 2, `grass_lod` 0.5 | 40.3 ms, 24.8 fps | 184 | 6,125 | 88 % |
| 173707 | 0.7.0's RX 7600 profile: Minimum's world (`lod_scale` 0.25, `small_cull_threshold` 4, `grass_lod` 0.25, decoration shift 2, particles and decals low, no motion blur or particle shadows, lens flares at an eighth), the rest the title's; FSR performance, textures 1 down | 37.9 ms, 26.4 fps | 12 | 6,288 | 90 % |
| 172522 | Minimum: also `small_cull_threshold` 4, `grass_lod` 0.25, decoration shift 2, particles, decals and global illumination low, no motion blur or particle shadows; FSR ultra performance, textures 2 down | 37.1 ms, 27.0 fps | 64 | 5,558 | 81 % |
| 173147 | Potato: `lod_scale` 0, `small_cull_threshold` 8, no grass, mip bias 4, the rest of the title's quality keys at low; potato size, textures 3 down | 33.4 ms, 29.9 fps (the 30 limit) | 11 | 3,602 | 77 % |
| 174233 | Ultra, made for 16 GB cards: `lod_scale` 1.5, `small_cull_threshold` 0.5, `grass_lod` 1.5, water 1024x512, four SSRO samples, full-size decoration, two vehicles in high detail; FSR ultra quality, full textures | 50.7 ms, 19.7 fps | 2,168 | 9,422 | 91 % |

The frame follows the world's detail, not the picture's, as the wall said it would. Minimum and 0.7.0's RX 7600
profile share the world's keys and differ in the card's work alone (the picture's size, textures, water, global
illumination): 0.8 ms apart. The count of draws is not the whole of it, as particles, decals and grass are made by the
title's jobs too. Frames over 50 ms fell from 359 to 12. Potato reaches the game's own limit of 30 frames a second in
the city, and looks the part: no trees past 50 m, wires in blocks from the small picture, flat textures up close.
Minimum and the RX 7600's profile still look like the game, trees and wires in place. No run lost the device or
stopped. Low (6 GB cards) takes the same world as the RX 7600's, with its smaller water and textures. Ultra runs on
this 8 GB card too, at 6,655 MB of a 6,890 MB budget: it is for a bigger card and processor, and was booted here only
to see that its values start and hold.

What players cut in RDR2 that this game has no key for: the number of people and cars. The title's settings file has a
`<population>` section with only its version in it; the debug tunables named "Ped Population" belong to wildlife and
relationships; the scripts set their density every frame, so holding a value as the LOD hold does would not stick. A
hook into the title's population update would, and nobody has found that function yet.

## 14. Port Gellhorn's own PC layer: the map (2026-12-08)

The aim from here: 1440p, High, ray tracing on, a base of 30 frames locked (99 % of frames within 2 ms of the target
over ten minutes, none over 100 ms), then 40, shown as 60 with frame generation; on every PC, no crash. Our own code
goes into a crate of the larp fork, `crates/gellhorn-pc` on the branch `gellhorn-pc`. Every change is judged by four
numbers: the CPU path a frame, the card's work a frame, frames off the target (with the 1 % low), crashes.

### Phase 0: the instruments

- **Trace** (`GELLHORN_TRACE=<start s>,<seconds>`, files `GELLHORN_OUT.*`): the title's waits (`WaitForSingleObject`,
  `WaitForSingleObjectEx`, `WaitForMultipleObjects`, `Sleep`) and signals (`ReleaseSemaphore`, `SetEvent`, larp's
  fence events), each with its thread, times and caller; each present and each frame-clock wait; and each job of the
  title's job system. The jobs: the worker loop (`+0x221c1f0`) calls a job through its node (`mov rcx, rbx; call
  [rbx]` at `+0x221c297`); a call there is redirected through a stub that times it. A node: `+0` its function, `+8`
  the predecessors not yet done, `+0xA` its successor count, `+0xB` its queue, `+0x10` its successors. larp's own
  waits too (`WaitOnAddress` and the wakes, through larp.exe's import slots): its locks block there. Records go into
  a ring of 64-byte slots that writers never wait on; one thread drains it.
- **Sampler**: every thread of the process that ran (the title's and larp's), aimed at 1 kHz, with its whole stack
  (the images' `.pdata`), as functions; larp's by name from its PDB.
- **gellhorn-map** reads them. For each frame it walks back from the present: a stretch of running leads to the wait
  before it, the wait to the signal that ended it on another thread, and so on to the previous present. What is left
  is the CPU path, split into running, waking, the card, polling (`Sleep` loops), pacing (the frame clock) and waits
  whose signal was not traced. It prints the four numbers, the threads and jobs on the path, the top 30 functions
  sampled on it with their callers, and writes one CSV line a frame.

### First boot: the prediction

City1, the title's own world detail (the High profile's), FSR quality at 1920x1080, 30 frames a second, the release
preset's engine lines; 30 s traced after the world shows. Expected from section 13 (the frame follows the world's
detail; 43 ms at `lod_scale` 0.35, 51 ms at 1.5): a frame of 44 to 50 ms, a CPU path of 40 to 48 ms, of which the
title's own work (running in title functions and jobs) is 60 % or more; larp, the OS waits, page faults and the
submission together under 25 %; the card 30 to 36 ms.

- Title work 60 % or more of the path: the route holds; phases 1 to 5 as planned, in the order the map's top
  functions and jobs give.
- larp, OS waits, faults or submission 30 % or more: the route changes; the new route goes to the owner first.
- The card's work at or above the CPU path: the card is the limit at High; dynamic resolution and the card's side
  come before the CPU work.

### First boot (gpc-20261208-202635): larp's own waits were not in the trace

The frame: 50.5 ms in the middle (19.5 fps), 99th 62.9 ms, none over 100 ms; 8,273 draws. The card: larp's count of
the graphics queue gives 34.4 ms a frame, but 16.9 ms of that is the queue between lists, waiting for a submission
or for the copy queue; the card's own work is **17.5 ms a frame**. The card is far from the limit at this size.

The path's walk found almost no wait it could follow (0.07 ms a frame of wakes), and only 24 % of its milliseconds
had a sample: its threads were mostly blocked in waits the trace did not see. The samples it had name them. On the
path: larp.exe 38 % of the samples' top frames, ntdll's waits 27 %, the title 19 %, the AMD driver 9 %. 21 % of the
path's samples are in `std::sys::sync::mutex::futex::Mutex::lock_contended`, 97 % of those under
`larp_gpu::heapfeed::written`: the lock of the fed heap, which every title thread takes to copy each range of the
graphics heap the title announces (`larp::heap_events::written_back` and `drawpacket_built`, larp's hooks in the
title's draw-packet jobs). Next: larp's draw translation (`larp_gpu::list::execute_indirect` into
`draw::State::bind` and `stage_lists`, 27 to 30 % of the samples). The jobs on the path: 17.8 ms a frame, 13.1 of them
one job, title `+0x25d7f80` (67 runs a frame, 67.5 ms of workers' time a frame), which builds draw packets.

So larp's own locks block in `WaitOnAddress`, which the title does not import. The trace now takes those too: larp's
import slots of `WaitOnAddress`, `WakeByAddressSingle` and `WakeByAddressAll` point at ours with a trace asked for
(`gellhorn_pc::locks`), and the sampler takes larp's threads as well as the title's.

Prediction for the second boot, the same scene: the samples cover 70 % or more of the path; the fed heap's lock is
among the path's heaviest crossings; larp's code and its waits make 30 % or more of the path. If so, the route
changes (larp's heap feed and draw translation first) and goes to the owner. If the coverage stays low, the sampler
cannot keep its 1 kHz, and the path is read from its stretches alone.

### Second and third boots (gpc-20261208-204114, gpc-20261208-205655): the map

With larp's own waits traced the walk follows them. Two boots, 30 s and 20 s traced, the same scene:

| | 204114 | 205655 |
|---|---|---|
| Base frame, middle | 50.4 ms (19.4 fps) | 51.4 ms (19.2 fps) |
| 99th, 1 % low | 64.5 ms, 15.5 fps | 61.3 ms, 16.3 fps |
| Frames off a 33.3 ms target | 100 % | 100 % |
| Over 100 ms (in the window) | 0 | 0 |
| Draws a frame | 8,595 | 8,389 |
| The card's own work | 17.8 ms | 17.6 ms |
| The graphics queue idle between lists | 16.7 ms | 17.0 ms |
| The path's crossings of the fed heap's lock, a frame | 245 | 198 |
| Its other crossings | under 5 | under 5 |
| Jobs of the title's job graph on the path | 7.2 ms | 6.1 ms |

The path spends its whole frame running (Run 49.6 and 50.5 ms; Wake 1.8 and 1.5 ms; nothing on the card's fences,
the frame clock or sleep loops), passed from thread to thread through the fed heap's lock about 200 times a frame.
It runs on the title's render threads (twelve of them, 1.6 to 6 ms each a frame, which record the command lists:
`title+0x43c4140` and `+0x43c4370` are on 64 % of the path's stacks) and on one of larp's own threads (1.9 and 2.8
ms); the job workers of the old sampler hold under 1.1 ms each. The samples cover only 9 to 10 % of the path's
milliseconds: the sampler stops each thread for its stack, and with larp's threads added it falls far behind 1 kHz.
So the shares below are of a sample, not of every millisecond.

The path's samples, by the module of their top frame: larp 46 and 48 %, the title 22 and 23 %, the AMD driver and
Direct3D 14 and 17 %, ntdll 10 and 11 %. Read as milliseconds of a 51 ms frame, larp's code is about 24 ms, the
title's about 11.5 ms and the driver's about 8. larp's part, by function on the stack:

- Draw translation, 32 %: the title's `ExecuteIndirect` and draws (`larp_gpu::list::execute_indirect`) into
  `draw::State::bind`, `stage_lists`, `list_entry_read` and the descriptor staging (`descriptor::stage::quick`,
  `take_entry_of`).
- The fed heap, 12 %: `heapfeed::written` from the title's announcements (`heap_events::written_back` 73 %,
  `drawpacket_built` 17 %, `record_rebuilt` 6 %), copying each range into upload memory under the feed's one lock
  (`Feed::queue_from`, `larp_read_in_place`).

So the frame on this PC is not the title's world work, as section 2 of the plan took from the old sampler (which saw
the job workers only). It is the recording of the command lists on the title's render threads, and in it larp's
translation of each draw and its heap feed, whose one lock makes those threads take turns.

### The route check: the route changes

The plan's rule: the route changes when larp's code, the OS layer's waits or the submission take a large share of
the path. They take about two thirds: larp about 24 ms, the driver about 8, of 51. The title's own code on the path
is about 11.5 ms. Phases 1 to 5 as written would cut world work that is not on the path; density and world detail
moved the frame before only through the draws they make, each draw costing larp's translation.

The new route, to put to the owner before anything is built (none of it touches the shader translator, so players'
caches stay):

1. **The fed heap without one lock** for every title thread: the range's place in upload memory reserved under the
   lock, its bytes copied with the lock let go, so twelve render threads stop taking turns. Stop line: the frame
   3 ms shorter, or the lock's crossings of the path under 20 a frame, in one boot with the change switched live.
2. **Draw translation cheaper**: `bind` and `stage_lists` do work per draw that repeats from draw to draw (8,400
   draws a frame); keep what did not change, as the title's own console driver would. Stop line: 3 ms of the frame.
3. **The card fed sooner**: 17 ms a frame the graphics queue waits between lists, for a submission or for the copy
   queue (9 ms behind the copy queue's fence). After 1 and 2 the card's own 17.6 ms has room under a 33 ms frame.
4. Then the plan's phases from 1 (pacing, frame generation, the picture back up), with the CPU path measured again.

### The fed heap without one lock: the prediction (2026-12-08)

The owner's answer to the route: no stop lines of 3 ms; build all of it, aim at the whole cost. The target from the
map: with the feed's lock and larp's translation off the render threads, the title's code (about 11.5 ms) and the
driver (about 8) are left, about 20 ms of CPU path against the card's 17.6 ms: a 40 fps base at High, not 19.5.

What the map says of the lock, measured on gpc-20261208-205655 (`gellhorn-map`'s new section, the waits of the
sixteen threads on the path summed by object): `heapfeed::FEED` 37.2 ms a frame in 1,009 waits a frame. The render
threads announce about 9,500 ranges and 17.4 MB a frame; each range's bytes were copied into upload memory under the
lock, so the copies of twelve threads ran one at a time.

The change (`crates/larp-gpu/src/heapfeed.rs`, `Feed::queue` with `later`): a range's place in upload memory is
cut and its copy queued under the lock, in announcement order as before; its bytes are copied after the lock is let
go. A send waits under the lock for the copies cut and not yet filled (a counter; none can be cut while it holds the
lock). The order still holds: a later announcement of the same bytes is cut after, and its bytes are read after the
title's write it follows. The check build's model and the large ranges of dedup keep taking under the lock.

The boot (one boot, the stepper `GELLHORN_STEP=20,2`): arm 0 the change on, arm 1 off, twice each, 20 s an arm, in
the same scene. Prediction: arm 0's waits on FEED under 5 ms a frame (from 37), its frame 4 to 8 ms shorter than
arm 1's (about 51 ms), and no crash, no wrong picture. Decisions: a shorter frame keeps it on and goes out in a
release; the same frame with the waits gone means the lock was only where the threads queued, and the next target is
the draw translation they then queue at.

### The fed heap without one lock: the bytes out of it (gpc-20261208-212001)

1,595 frames, the arms 20 s each, twice: arm 0 (bytes taken with the lock let go) median 48.59 ms, 90th 54.83; arm 1
(as before) 49.27, 55.00. 0.7 ms, and the waits on FEED stayed: 33.3 ms a frame in 872 waits on the sixteen threads.
The prediction was wrong about where the lock's time goes. `gellhorn-map --who` (new: the samples of every thread
with a function on the stack, by its callers and by the function on top) shows what `heapfeed::written` does: 62 %
of its samples blocked (`ZwWaitForAlertByThreadId`, `RtlWaitOnAddress`), 6 % waking the next one
(`ZwAlertThreadByThreadId`), 7 % copying. 82 % of the samples blocked in the lock are `written` itself, from the
title's write-backs (60 %) and draw packets (21 %). The sections are short; the lock is a convoy, each hand-over a
sleep and a wake of 38 µs on average, 9,500 times a frame.

### The fed heap with a queue per thread: the prediction

The change: an announcing thread cuts its pieces from upload memory of its own (4 MB arenas) and queues its copies
on a queue of its own, behind a lock only it and a send take. Every copy, the feed's and the threads', is numbered
from one counter before its bytes are read; a send takes the numbers below the count at its start, from the feed
and from each thread (a thread holds its lock from numbering to queuing, so the send waits for any it numbered
before), and sorts them by number. Of two copies of the same bytes the later numbered one read them after the other
was announced, so the last bytes stay last, as with the one lock. Dedup's and the check's state stay the feed's:
with either on, announcements take the lock as before.

The boot: `GELLHORN_STEP=20,2`, dedup off in both arms (`LARP_HEAP_DEDUP=0`; it saved 0.3 MB a frame here). Arm 0
the threads' queues, arm 1 the one lock. Prediction: arm 0's frame 3 to 5 ms shorter (the path's samples in
`written`, waits included, are 10.6 % of 48 ms), no crash, no wrong picture. A shorter frame keeps it and goes out in
a release; the same frame moves the work to the draw translation (`bind`, `stage_lists`: 34 % of the path).

### The fed heap with a queue per thread: 8 ms (gpc-20261208-213355)

1,677 frames, dedup off in both arms, the arms 20 s each, twice:

| arm | frames | median | 90th | fps |
|---|---|---|---|---|
| 0: a queue per thread | 909 | 43.43 ms | 48.50 ms | 22.8 |
| 1: the one lock | 768 | 51.47 ms | 56.36 ms | 19.2 |

8.0 ms shorter, more than the 3 to 5 the prediction gave: the lock's convoy held more of the path than the samples
in `written` show (a thread asleep in the lock leaves no sample). The waits on FEED over the whole window, both arms,
fell from 33.3 to 20.9 ms a frame and from 872 to 496 waits. No error in the log; the pictures of both arms show
the same scene, drawn the same. The card's work: 19.6 ms a frame, now the larger part of a 43 ms frame is still
the processor's.

Kept: on in the engine (no switch; the stepper's arm 1 alone turns it off). With `LARP_HEAP_DEDUP` the
announcements still went through the lock; the next section makes the two work together, so dedup stays in the
release preset (release 0.8.0). Next on the path: larp's draw translation (`bind`, `stage_lists`, about a third of
the path's samples) and the title's job objects, which now hold most of the waits.

### Dedup back, beside the threads' queues: the prediction

Without dedup the fed heap sent 29 MB a frame to the card (17 with it) in a 5-minute boot of the release's lines
(gpc-20261208-214406: 24.9 fps, 40.1 ms in the middle, no error, 4 frames over 100 ms), and larp counted the card
95 % busy: on a PC that waits for its card, the threads' queues without dedup could lose more than they win. So
dedup stays, and the threads' queues keep out of its ranges: the ranges it keeps or compares are published under the
feed's lock (`DEDUP_SPANS`), a thread reads them under a read lock held until its copies are queued, and an
announcement that meets one, or is large, goes through the feed's lock as before.

The boot: the stepper as before, dedup on in both arms. Prediction: arm 0 again about 8 ms shorter than arm 1, the fed
heap's copies about 17 MB a frame, the same picture in both arms.

### Dedup back, beside the threads' queues: 7.6 ms (gpc-20261208-215552)

1,708 frames, dedup on in both arms: arm 0 (the threads' queues) median 42.06 ms, 90th 50.19, 23.0 fps; arm 1 (the
one lock) 49.65, 55.32, 19.7 fps. The fed heap's copies 16.3 to 17.0 MB a frame (dedup: 13.8 MB of large ranges
announced, 1.9 MB of them sent). No error; the pictures of both arms the same. Next by the same table: larp's
`draw::HEAP_PICKS`, the once-a-frame pass over a heap's buffer views, which the other render threads wait for under
one lock: 16 ms a frame between them in 3.8 waits of about 4 ms.

The release's lines with dedup and the threads' queues, 5 minutes untraced (larp-20261208-220013): 24.2 fps in the
middle (41.4 ms), 22.9 on average, worst frame 309 ms, 6 frames over 100 ms, no error, 16.7 to 17.1 MB a frame.

### The heap buffer views pass without waiting for it: the prediction

`draw::State::heap_buffers` runs a heap's buffer views pass once a frame, under the one lock `HEAP_PICKS`; another
render thread that binds the same heap meanwhile waits for it in the lock (16 ms a frame between them, 3.8 waits of
about 4 ms each, gpc-20261208-215552). With larp's fast bind the pass's spans are only kept on the list for its
submission. So a thread that finds the frame's pass begun by another (`HeapPass::begin`, under the lock) keeps the
pass itself on its list (`HostList::keep_heap_pass`) and goes on; the submission takes the spans, waiting for the
pass only if it is still running (`take_heap_passes`, before the submission's own lock).

The boot: the stepper with three arms of 20 s, arm 0 both changes, arm 1 the fed heap's one lock, arm 2 the wait for
the pass. Prediction: arm 0 shorter than arm 2 by 2 to 4 ms (a share of the 16 ms of waits lies on the path), the waits
on `HEAP_PICKS` gone from arm 0's table, the same pictures. If arm 0 is not shorter than arm 2, the waits were off the
path: keep the change only if no arm shows an error, and look at what bound the frame instead.

### The heap buffer views pass without waiting for it: 0.5 ms, not kept (gpc-20261208-220928)

2,118 frames: arm 0 (both changes) median 43.11 ms, 90th 48.18, 22.6 fps; arm 1 (the fed heap's one lock) 51.12,
56.36, 19.3 fps; arm 2 (the wait for the pass) 43.63, 50.97, 22.2 fps. The waits on `HEAP_PICKS` left the table, but
the frame moved 0.5 ms, inside the noise: those waits were off the path. And the log had one error of larp's own
check of title reads (`title memory read inside a buffer the GPU owns`, in arm 1, where the change was on), a kind seen
in 3 of the 182 logs before it. By the rule written above the change is not kept.

What the path is made of now: 46 ms a frame of running on the title's render threads, each 3 to 5 ms of it, and
almost no waits between them in the trace. Of the path's samples 47 % are larp's (draw translation first:
`stage_lists`, `list_entry_read`, `bind`, `readable`), 22 % the title's, 10 % the card driver's.

### The RX 7600's profile with the threads' queues: the prediction

0.7.0's RX 7600 profile ran City1 at 37.9 ms (26.4 fps, run 173707), the processor's frame. The threads' queues took
7.6 ms off the game's own world detail, where the frame is longer; on the profile's lighter world fewer announcements
come, so the cut should be smaller but most of it should hold. Prediction: 31 to 33 ms in the middle, near the 30
frames a second limit, no error, frames over 50 ms no more than 0.7.0's 12. Under 34 ms: the release's notes give the
profile's number. Over 35: the gain is the heavy world's alone, and the notes say so.

### The RX 7600's profile with the threads' queues: 28.9 frames a second (larp-20261208-222336)

City1, 180 s in the world: 34.6 ms in the middle, 28.9 fps (28.6 on average), against 0.7.0's 37.9 ms and 26.4. 13
frames over 50 ms (0.7.0: 12), 1 over 100 ms, no error. So 3.3 ms of the 7.6 held on the lighter world: under the
prediction's 31 to 33, and the notes give the profile's number with the heavy world's beside it.

What bounds it now, from the same boot. The processor is not full: larp used 13.7 of the 28 logical processors over
60 s, all of them 50 % busy, and the ready queue was 0 in the middle (1 at most), so no thread of the path waits for a
processor. The card: larp counts it 96 % busy, and its graphics queue's time is 25.5 ms a frame, of which 9.4 ms lie
between lists in 220 stretches a frame, 7.0 ms of them a submission sent and not yet begun. The card's own work is
about 16 ms; what holds it is waiting, stretch by stretch, for submissions to begin.

### The fed heap by blocks: the prediction

The copy queue carried 5,570 copies of the fed heap a frame on the RX 7600's profile (6,641 at the game's own detail),
2.6 KB each, and every one of the 9.6 submissions a frame waited for it, 6.5 ms a frame of the graphics queue. Sorted
by where they go, the copies of a send lie mostly within 4 KiB of each other: joined over the bytes between, 129
blocks a frame, for about 1 MB more. Whether a copy queue's copy costs by its count (recording on the copy thread, the
engine's packets) or by its bytes (a PCIe 3.0 x8 bus, about 6.5 GB/s, under 42 MB a frame) is the question.

So the threads stop reading bytes when they announce: each notes its range, numbered, and a submission joins the
ranges numbered before it into blocks (4 KiB apart or nearer, never over a range the card writes or dedup keeps) and
reads each block from title memory then, after the feed's own copies. The title writes a heap range only where no
work not yet run reads it, so bytes read later are as right as bytes read at the announcement.

The boot: City1 with the RX 7600's profile, 180 s, untraced, against 34.6 ms (28.9 fps) the same evening.
Prediction: the heap's copies from 5,570 to under 400 a frame, its megabytes 15 to 17, the wait behind the copy queue
from 6.5 ms to under 3, the frame 31 to 33.3 ms. If the wait does not fall, the bus's bytes are the cost and the next
step is fewer bytes (the buffer objects' 23 MB a frame); if the wait falls and the frame does not, the processor's path
holds it. An error or a wrong picture: the change goes.

### The fed heap by blocks: 133 copies a frame, the frame the same (larp-20261208-224837)

City1, the RX 7600's profile, 180 s: 34.5 ms in the middle, 29.0 fps (28.7 on average), against 34.6 the same evening.
11 frames over 50 ms, 1 over 100 ms, no error, the pictures the same scene drawn the same. The heap's copies: 133 a
frame (5,570 before), 16.0 to 16.2 MB (14.7). The graphics queue's wait behind the copy queue: 4.1 ms a frame (6.5),
its time between lists 8.6 ms (9.4); larp counts the card 91 % busy (96).

So both: the copies' count cost 2.4 ms of the card's wait, and the bus's bytes the rest, 46 MB a frame now (the buffer
objects' 25.5, the heap's 16, the taken buffers' 4.3). And the frame did not move: on this profile the processor's
path holds it at 34.5 ms, as on the game's own detail. Kept: the card's time is lower, which a PC that waits for its
card gets.

The next boot traces the same profile with the blocks (100 s), for what the path is made of there. Prediction: as on
the game's own detail, running on the render threads, larp's draw translation the largest share of the samples; the
title's jobs about 5 ms on the path. Whatever share is largest is the next step.

### What the path is made of on the RX 7600's profile (gpc-20261208-225410)

Traced, 100 s: 35.35 ms in the middle. The path is running on the title's render threads, 3.1 to 3.7 ms of each,
handed on through the title's events (0.16 ms of waking a frame). Of its samples, larp's `draw::State::bind` is on the
stack in 39 % (about 14 ms a frame): `stage_lists` 25 % of them, `list_entry_read` 10 %, `execute_indirect`'s binds 31 %.
`stage_lists`' own code is 29 % of its samples with nothing below it, so the sampler now also keeps each sample's top
address, and `gellhorn-map --at <function>` counts the path's samples by source line. The next boot (the same profile,
traced) gives those lines: no prediction of the frame, only which lines hold the bind.

The line boot (gpc-20261208-230530, 34.91 ms) and one with `State::stand` and its helpers kept out of line
(gpc-20261208-232217, 34.96 ms): the sampler takes each thread that ran every ~11 ms (3.2 samples a frame each),
so the "9 %" of the path's samples is its rate, not blocked time. `stand` is 21 % of the path (7.4 ms): half of it
`list_entry_read` (about 35,000 entries a frame found anew, each a few cache misses: the staged view's lookup,
the slot's bits, the resource), 22 % its own loop, 17 % owed work; the bytes of the fed heap only 2 %. The title
records on eight threads already (larp's subrender, the most its byte mask holds), so the path shortens only
by less work a draw.

### Entries found again by record (prediction)

A build carries an entry from the fill before at the same root slot when its record's 32 bytes are the same.
The same record recurs across other tables of the same host list (a material's textures, the frame's constant
views), and each is found anew. `Records` remembers, per draw state, the carriable entries builds found (word and
what the walk found) by record and class, under the same part, host list, live serial, view heap and counts, and a
later build takes them as carried; one whose work is owed and that the stage reads is found anew. Arm 1 of the
stepper turns it off. Prediction: 15,000 to 25,000 of the 35,000 entries a frame taken so, `stand` a third
smaller, the frame 1.5 to 2.5 ms shorter in arm 0. Kept at 1 ms or more with no new error lines; under 0.5 ms
removed.

Result (gpc-20261208-233741, then gpc-20261208-234504 with three arms): keyed on the counts too, the memo was
emptied by every write lock opened and took nothing; keyed on the host list alone, with each slot's counts kept
and the carry's rule applied, it took 15,500 to 24,900 entries a frame, as predicted. But arm 0 (memo) ran
36.09 ms in the middle against 35.32 in arm 2 (without): the entries found again were the cheap ones (a slot
named and ready), the memo's own look-ups cost more than they saved. Removed. (Arm 1, the global feed path
of before 0.8.0, 41.33 ms.) What `list_entry_read` costs is the first sight of a slot in a host list: the
staged view taken again (`take_quicked`, 27 % of it), the resource read for its kind (32 % of its own code)
and the memory made readable.

### Staged views kept for the live period (prediction)

A slot a draw state named once stays with its view while the state is live (`stage::Live`), but each later host
list's first sight of it takes the view again (`take_quicked`, 27 % of `list_entry_read`) and reads its resource
for its kind (`is_texture_view`, a third of its own code). `Seen` now keeps, by slot (512, direct-mapped), the view
taken and its kind until the state is live anew; arm 2 of the stepper turns it off. Prediction: a third of
`list_entry_read` gone where a slot is named already, the frame 0.5 to 1 ms shorter in arm 0 than in arm 2. Kept
at 0.3 ms or more with no new error lines.

Result (gpc-20261208-235517, three arms of about 1,150 frames each): arm 0 (kept views) 33.59 ms in the middle,
90th 36.68; arm 2 (without) 33.93 and 37.07; arm 1 (the global feed path of before 0.8.0) 39.18. 0.34 ms in the
middle, 0.39 at the 90th, no error lines: kept. Of the path's samples (10,978), larp is 49 %, the title 21 %, the
driver 12 %; `State::bind` 36 %, inside it `stage_lists` 64 % (its own loop 19 % of `bind`, `list_entry_read` 42 %
of `stage_lists`). The owned buffers' copy into upload memory (`shadow::owned_upload_held`, `larp_read_in_place`)
is 5 % of the path; the heap pass's lock (`HEAP_PICKS`) under 0.1 ms.

### Release 0.8.1's gate (prediction)

The fed heap in blocks (card wait 6.5 to 4.1 ms) and the staged views kept: on the RX 7600's profile in City1, three
minutes untraced, 33.5 to 34 ms in the middle (0.8.0: 34.6), no device error, no error line; the game's own detail,
five minutes, under 41.4 ms. Released if neither is slower than 0.8.0 and no run has an error.

Result: RX 7600's profile 33.6 ms in the middle, 29.8 fps (larp-20261209-000723: 10 frames over 50 ms, one over 100,
no error line); the game's own detail 40.9 ms, 24.4 fps over five minutes (larp-20261209-001232: no error line).
Both under 0.8.0's: released as 0.8.1.

### Entries no stage reads, found at their first read (prediction)

A counter of the builds' entries found anew by their slot (gpc-20261209-*, 60 s on the profile): about 48,000 a
frame, of which 19,200 (40 %) the stage of the build does not read. Each is still found as the others are (its staged
view taken, its kind read). Now such an entry is left owed and marked unbuilt; a later stage that reads it finds it
then, and the list is put again (the draws before did not read it). Arm 3 of the stepper turns it off. Prediction:
most of the 19,200 never read, `list_entry_read` a third lighter, the frame 0.8 to 1.5 ms shorter in arm 0 than in
arm 3. Kept at 0.3 ms or more with no new error lines.

Result (gpc-20261209-004105, four arms): arm 0 34.46 ms in the middle, 90th 37.58; arm 3 (every entry found at
its build) 35.39 and 38.67: 0.93 ms in the middle, 1.09 at the 90th. Of the 19,200 entries a frame left unbuilt,
some 270 a frame are read later by another stage and found then. The same warning lines as the boots before, no
error line, the pictures as before. Kept.

### Standing lists whose stage reads nothing owed (prediction)

`stage_lists` passes a standing list without `stand` only when no entry of it is owed; one with an entry owed
that the stage does not read (now also each unbuilt entry) is lent out to `stand`, which finds nothing to do: some
7,000 binds a frame before the unbuilt entries. Now the pass asks the owed entries against the stage's reads itself.
Arm 4 of the stepper turns it off. Prediction: 0.2 to 0.5 ms in arm 0 against arm 4; kept at 0.2 ms or more with no
new error lines (it does what `stand` did there, without the lending).

Result (gpc-20261209-005455, five arms of 850 to 1,150 frames): arm 0 34.66 ms in the middle, arm 4 (lent to
`stand`) 34.58: no gain, removed. Arm 3 (no unbuilt entries) 35.49, 0.83 ms over arm 0 again. Arm 2 (staged views
not kept) 34.40, under arm 0: after the unbuilt entries the kept views' 0.34 ms is within the arms' noise (about
0.3 ms between arms of one boot).

### Release 0.8.2's gate (prediction)

The unbuilt entries over 0.8.1: on the RX 7600's profile in City1, three minutes untraced, 32.5 to 33 ms in the
middle (0.8.1: 33.6), no error line; the game's own detail, five minutes, at or under 0.8.1's 40.9 ms. Released if
neither is slower than 0.8.1 and no run has an error.

Result: the profile ran 33.4 ms in the middle (29.9 fps, run 010534; 0.8.1 33.6), 8 frames over 50 ms, no error
line. The game's own detail ran 40.2 ms (24.9 fps, run 011044; 0.8.1 40.9), 348 over 50 ms, and two lines of larp's
own check of title reads (`title memory read inside a buffer the GPU owns`, a large buffer's copy refreshed over
small fed buffers inside it). That kind is older than the change: 5 of the 197 logs have it, the first on 2026-12-06
(0.3.x), 1 of the 4 logs with the unbuilt entries. By the rule above one run had an error, so the own detail runs once
more before the release: released if that run is clean and no slower.

The second run of the own detail (run 011841): 40.1 ms in the middle (24.9 fps), no error line. Released as 0.8.2.

### What holds the bind after 0.8.2 (prediction)

A traced boot of 0.8.2's engine on the RX 7600's profile, no stepper: the path about 34.5 ms in the middle, `State::bind`
still the largest of larp's parts. No change rides on it; it picks the next cut: the largest item of larp's own on the
path, by function and by source line.

Result (gpc-20261209-014544, 75 s traced; the first try, gpc-20261209-013748, quit at 200 s while the sampler wrote
and lost its names, so `gellhorn-map` now stops at a record cut by the file's end): 34.61 ms in the middle. Of the
path's samples larp is 48.9 %, the title 22.1 %, the driver 13.5 %. `State::bind` is on the stack in 37.8 %;
the title's indirect executions (`list::execute_indirect`) in 32.2 %, its main way of drawing: 62 % of them is
`prepare_with` and its bind, 9 % the host's own call. Self: `stage_lists` 7.9 %, `larp_read_in_place` 4.4 %
(the owned uploads' copies, 87 % from `safecopy::read`), `bind` 3.4 %, `list_entry_read` 1.9 %.

### The recording threads against the job workers (prediction)

The title runs its job workers at "highest" (larp's frame-thread note); its recording threads, on which larp's
translation and the whole path run, lie lower, and on this Xeon each recording thread shares its core with another
hardware thread most of its time. The job workers' 240 ms of work a frame is off the path (2.8 ms on it). Three arms
of the stepper (`GELLHORN_STEP=10,0,4,5,6`, a new list form of it), each thread following at its next operation:
arm 4 the recording threads at least "highest", arm 5 the job workers at most "normal", arm 6 the recording threads
on the first nine cores' hardware threads and the job workers on the other five cores'. Prediction: if the path's
running stretches lose time to preemption or to a busy sibling, arm 4 or 6 is 1 to 4 ms shorter than arm 0; arm 5
the same or shorter; a job-bound frame would show as a longer arm 6. Kept (as the default, with the cores from
larp's placement) at 1 ms or more in the middle with no new error lines.

Result (gpc-20261209-015425, four arms of 1,200 to 1,460 frames): arm 0 33.78 ms in the middle, 90th 36.92; arm 4
(recording threads "highest") 33.84 and 36.76; arm 5 (job workers "normal") 33.90 and 37.09; arm 6 (cores apart)
33.28 and **33.94**, 30.1 fps. The title runs its recording threads at "normal" (one "above normal") and its job
workers at "highest" (one "time critical"): priority changes nothing, the shared cores do. In arm 6 the profile holds
its 30 cap at the 90th percentile, so the cap hides how much shorter the path got. The next boot runs the game's own
detail (about 40 ms, no cap reached) with splits of 8, 9 and 10 cores, and one with each recording thread on a core
of its own but sharing it (even hardware threads; job workers on the odd ones).

Prediction for that boot (the game's own detail, `GELLHORN_STEP=8,0,6,7,8,9`): arm 6 2 to 5 ms shorter than arm 0
in the middle; the best split kept as the default with cores counted from the host's topology. If arm 9 (a core of
its own, shared) matches arm 6, a busy sibling is not the cause and only the job workers' crowding is.

Result (gpc-20261209-020245, the game's own detail, 750 to 990 frames an arm): arm 0 40.44 ms in the middle, 90th
45.78; arm 6 (nine cores) 39.59 and 45.34; arm 7 (ten) 40.43 and 46.74; arm 8 (eight) 39.92 and 45.50; arm 9 (each
recording thread beside a job worker on one core) 41.15 and 47.46. Nine cores is the best split, 0.85 ms here; a
recording thread with a job worker on its core's other hardware thread is slower. At the heavier detail the job
workers' five cores are fuller, so the gain is smaller than on the profile. One more boot: the profile without its
cap (`LARP_FRAME_RATE=60`), arms 0, 6 and 8. Prediction: arm 6 1.5 to 3 ms shorter than arm 0 in the middle; kept
as the default if 1 ms or more there.

Result (gpc-20261209-020928, the profile without its cap, 1,770 to 1,995 frames an arm): arm 0 34.27 ms in the
middle, 90th 37.68; arm 6 (nine cores) **32.68** and 36.12, 30.1 fps; arm 8 (eight) 33.45 and 36.68. 1.59 ms in the
middle: kept. It is now the default where the host has one processor group, all its cores of one class, twelve or
more: the recording threads on the first `cores - 5` cores (nine at most), the job workers on the others, each bound
at its first operation; the job workers' hook (`gellhorn_pc::jobs`) is placed for it, trace or not. Fewer cores, a
hybrid processor, or `LARP_CORES=title`/`free` are left as they were. The stepper's arm 6 now turns it off.

The default's check (prediction): untraced, the profile holds its 30 cap (33.3 to 33.4 ms in the middle) with fewer
frames over 50 ms than 0.8.2's 8; the game's own detail 39 to 39.5 ms (0.8.2: 40.1), no error line, the log saying
the cores are split and the job workers hooked.

Result: the profile held its cap, 33.3 ms in the middle, 30.0 fps, 4 frames over 50 ms (larp-20261209-021857; 0.8.2:
33.4, 8). But the game's own detail ran **41.1 ms** in the middle (24.3 fps) with 1,100 frames over 50 ms in five
minutes (larp-20261209-022343; 0.8.2: 40.1 and 40.2, 348 and 494), and three lines of the title-read check. Ten
seconds an arm hid it: at the heavier detail the job workers need more than five cores for minutes at a time, and
then they hold the frame. The split moves the wait from one side to the other; it does not shorten the work. Set
aside: the default is removed (the stepper's list form and the map's reader stay). What is left is less work on the
path itself.

### The streamed memory's refusals at the game's own detail (prediction)

The owner reports players' 16 GB of RAM running out. The process's commit in the game's own detail is about 16.6 GB
(the memory lines, larp-20261209-022343). The title's streamed pool is held at 2,500 MB (`--stream-budget`, from
3,977), and at the own detail the title asks past it 35 to 47 million times a minute (about 650,000 refusals a
second, some 120 GB a second asked); on the RX 7600's profile 10,000 a minute. A traced boot of the own detail, no
stepper: which threads ask, how much processor time the asking takes, and whether it lies on the path. If it is a
core's worth or more, or on the path, the asking is the next cut (and a lower budget for RAM becomes affordable).

Result (gpc-20261209-023645, own detail, 42.1 ms): the refusals cost nothing that matters. `pager::alloc_map` is on
the stack in 750 of 2.2 million samples (0.03 %), a third of them in `NtAllocateVirtualMemory` (a hand-out's
commit), not in the refusals. Not a cut.

### Where the 16.6 GB go (the game's own detail, 240 s in the world)

`LARP_MEMORY_REPORT=1` and the PC's counters every 3 s (`gellhorn\run-mem.ps1`, larp-20261209-030716; its summary
now works on Windows PowerShell). In the world: private 16.8 GB at most, working set 9.2 GB (8.2 GB private), free
memory 2.0 GB at least, the PC's commit 27.0 GB (9.7 GB before larp started), pages read from disk 661 a second on
average and 10,441 at most.

| Kind | Committed | In memory |
|---|---|---|
| Write-combined: the card's allocations as the process sees them | 7,450 MB | 1,376 MB |
| The title's heaps (console addresses; the streamed pool's arena among them) | 4,412 MB | 2,888 MB |
| Process heap segments | 3,235 MB | 3,173 MB |
| Other private allocations of 1 MB and more | 1,388 MB | 1,039 MB |
| Files and other mappings at host addresses (the shader cache and pipeline files) | 5,902 MB | 610 MB |
| Views of the title's pages | 282 MB | 280 MB |
| Programs and libraries | 541 MB | 221 MB |

- The write-combined 7.45 GB are the card's memory, not the PC's: 16 heaps of 128 MB (the layer's placed buffers),
  23 of 64 MB (the streamed textures' heaps), 68 of 32 MB, the 536 MB alias pool. The card's own memory in use is
  6,771 MB and the PC's shared with the card 998 MB: together the write-combined sum. Windows charges them to the
  commit (their backing if evicted), so they explain why the commit is twice the working set, but they take no RAM
  while on the card. Cutting them means cutting the card's use, which already sits at its budget.
- The RAM the process holds is the working set's 8.2 GB private: the title's own heaps 2.9 GB (its memory, not
  ours to shrink), the process heap 3.2 GB, the rest 2 GB.
- The biggest single part of the process heap the layer can name is the translator's: 19,067 translations kept,
  854 MB, and 19,120 shader containers, 188 MB, all held after their pipelines were made (6,252 pipelines kept).
  About 1 GB of RAM that the driver no longer needs once a pipeline exists. It lives in `shader_cache.rs`, which is
  touched only in phase 4's one batch: written down for that batch (drop a translation once every pipeline made
  from it exists; read it back from the cache file if a new pipeline needs it).

Decision: no RAM cut now. On this PC 2 GB stay free and the paging is reads of mapped files at 2.6 MB a second on
average; the owner's dead-end list already holds "RAM paging (2 GB free)" for the frame. The 1 GB of translations
goes into phase 4's batch; the frame work goes on with the bind.

### The heap buffer views pass off the path (prediction)

`gellhorn-map --who` now says how much of a function's time lies on the path. At the own detail (gpc-20261209-023645)
the bind's direct lock is `draw::HEAP_PICKS`: the recording threads wait on it 18.2 ms a frame in all (5.2 waits),
and `draw::heap_pass`, the pass that runs under it once a frame per view heap at the first draw that needs it, is
5.2 % of the path (about 2.2 ms a frame; 894 of its 1,572 samples on the path). The pass is incremental: it looks
again only at the slots named since the last pass (written, released, or whose copies changed). So a thread of the
layer's own that runs it every millisecond keeps the picks current, and the pass at the first draw of a frame only
has the last millisecond's slots left: the same result, published at the same moment, with the work done off the
recording threads.

Prediction, profile at 1440p High with ray tracing, cap 60, one stepper boot with arms 0 (the background passes) and
4 (as before): arm 0's middle frame 1 to 2 ms shorter than arm 4's. 0.8 ms or more: on by default and released;
less: set aside.

Result (gpc-20261209-033456, profile, cap 60, arms 0 and 4 by turns of 30 s): arm 0 34.79 ms in the middle (90th
40.06), arm 4 34.75 (38.46): the frame is the same. The pass's own counters moved as foreseen: the recording threads'
waits on `HEAP_PICKS` fell from 18.2 ms a frame in all to 0.01 ms on the path (0.8 waits), and `heap_pass` from
5.2 % of the path to 1.5 % (both arms together). The frame did not follow because the card holds it now: busy 98 %
by the layer's count, 25.6 ms of its own work, 5.3 ms between lists, of which 2.6 ms behind a wait for the copy
queue. The pass stays on by the owner's rule for small gains (it lowers the threads' time, the frame is equal) and
is measured again, by arm 4, in the next boot, once the card's gaps are cut.

### The copy queue's bytes sent ahead of the submission (prediction)

At the profile the copy queue carries about 44 MB a frame in 8.4 batches: buffer objects 23 to 25 MB (73 copies),
the fed heap 15.7 MB (117), taken buffers 4.4 MB (8). Each batch is sent with the submission it goes ahead of, and
that submission waits for it on the card: 2.6 ms a frame stood sent and not begun behind the copy queue, 1.7 ms of
it in about one stretch a frame of 1.9 ms where the card had nothing else to do. The bytes are taken at the title's
events (a write lock's close, the heap's announcements), mostly well before the submission. A thread of the layer's
own now sends whatever waits every millisecond, under the submission lock and numbered as the next submission, so
that the copy has run when the submission comes; that submission still goes behind it. The title sees no change: on
the console the card sees a CPU write at once, so it already keeps work still to run from depending on old bytes.

Prediction, profile, cap 60, one stepper boot with arms 0 (both threads), 4 (no heap passes ahead) and 5 (copies
with the submission, as before): the wait behind the copy queue falls under 1 ms a frame, and arm 0's middle frame
is 1 to 2.5 ms shorter than arm 5's. 0.8 ms or more: on by default and released as 0.8.3; less: set aside. Arm 4
against arm 0 says whether the heap passes ahead now show in the frame.

Result (gpc-20261209-035043, profile, cap 60, three arms by turns of 30 s, 1,665 to 1,999 frames each):

| Arm | Middle | 90th | Frames a second |
|---|---|---|---|
| 0: both threads | 34.48 ms | 37.65 | 28.6 |
| 4: no heap passes ahead | 34.78 | 38.07 | 28.4 |
| 5: copies with the submission | 34.68 | 43.44 | 27.7 |

The wait behind the copy queue fell from 2.6 ms a frame to 0.65 (0.27 of it where the card had nothing else), as
foreseen; the copy queue now carries 22 batches a frame instead of 8.4. The middle frame moved 0.2 ms, under the
stop line of 0.8 ms; the mean moved 1.1 ms (28.6 frames a second against 27.7) and the 90th 5.8 ms: the copies
held up the slow frames more than the middle one. The card stays the limit: the title's present waits 25.7 ms a
frame inside the layer, and the graphics queue's timed work is 31 ms a frame (29 ms the boot before, when 2.6 ms
more of it was waiting). The heap passes ahead: 0.3 ms in the middle, 0.4 at the 90th, within the arms' noise.

Both stay on (the card's waits and the threads' waits fell; the frame is not slower in any arm). A first version
retired a readback object's upload memory at the submissions started, not at the number the copies are sent for:
sent ahead, their list runs behind the last started submission, so its memory could have gone while the card read
it. Fixed before the gate (`retire_release_at(number, ...)`, the same at a submission).

### Release 0.8.3's gate (prediction)

The copies and heap passes ahead over 0.8.2: on the RX 7600's profile in City1, three minutes untraced at its cap
of 30, 33.4 ms or less in the middle and fewer than 8 frames over 50 ms; the game's own detail, five minutes, at or
under 0.8.2's 40.1 ms; House1 at the profile, two minutes. Released if none is slower than 0.8.2 and no run has an
error line or a device error.

Result: the profile ran 33.8 ms in the middle (29.6 fps, run 041008; 0.8.2 33.4), 7 frames over 50 ms (0.8.2 8),
one over 100 ms, no error line. The game's own detail ran 39.3 ms (25.4 fps, run 041534; 0.8.2 40.1), 272 over 50
ms (0.8.2 348), no error line. The title's own submitting calls (`ExecuteCommandLists` inside the layer) take 5 to
5.7 ms a frame where they took 10 to 11.7: the copies' work left the submitting thread, which shows where the
processor holds the frame (the own detail). The profile's 0.4 ms is within the spread between boots, but by the
rule it is slower, so it is asked inside one boot at its cap.

At the profile's cap of 30, traced, arms 0 and 5 by turns (prediction): the middle frames within 0.3 ms of each other
(both at the cap), arm 0 with fewer frames off the target by more than 2 ms. Released if arm 0 is not slower in the
middle by 0.3 ms or more; else the copies ahead are left off at the cap and asked again.

Result (gpc-20261209-042241, cap 30, traced, 2,572 to 2,810 frames an arm): arm 0 35.00 ms in the middle (90th
38.62), arm 5 34.27 (38.37). With the card the limit, sending the copies ahead costs 0.73 ms in the middle; the boot
at cap 60 had it 0.2 ms the other way. The copies overlap the card's drawing now instead of standing alone ahead of
it, and the bus is shared: the layer's binding scratch and tables (109 MB) lie in the PC's memory and are read over
the same PCIe 3.0 x8 link. By the rule: not released at the profile as it is.

At the game's own detail, where the processor holds the frame, cap 60, arms 0, 4 and 5 (prediction): arm 0 0.8 to
2 ms under arm 5 (the submitting calls lost 5 ms a frame). 0.8 ms or more there: the copies ahead go on only while
the card has time to spare, and are measured again at both details; less: removed.

Result (gpc-20261209-042921, own detail, cap 60, 1,376 to 1,650 frames an arm):

| Arm | Middle | 90th | Frames a second |
|---|---|---|---|
| 0: both threads | 41.51 ms | 46.21 | 23.6 |
| 4: no heap passes ahead | 42.36 | 48.38 | 22.9 |
| 5: copies with the submission | 41.09 | 46.01 | 23.9 |

The copies ahead cost 0.42 ms here too, and 0.73 at the profile's cap: removed. Whatever the submitting thread
saved, the title's work waits on the submission lock the thread takes every millisecond, and the copies that ran
alone ahead of a submission now run under the card's drawing. The heap passes ahead, where the processor holds the
frame, take 0.85 ms off the middle and 2.2 ms off the 90th: kept, on by default.

### Release 0.8.3's gate, again (prediction)

The heap passes ahead alone over 0.8.2: the profile in City1, three minutes untraced at its cap, 33.4 ms or less in
the middle; the own detail, five minutes, under 40.1 ms; no error line, no device error. Released if neither is
slower than 0.8.2.

Result: the own detail ran 39.8 ms in the middle (25.1 fps, run 044404; 0.8.2 40.1), 253 frames over 50 ms (0.8.2
348), no error line. The profile ran 37.6 ms (run 043909) and, again, 33.3 ms with 298 frames over 50 ms (run
045127); 0.8.2 had 8. Read by 5 s: every run of the profile, 0.8.1's and 0.8.2's included, has one hitch about 65 s
into the world (City1's own event), after which 0.8.2 is back at 33.3 ms with a 95th of 34 to 36 ms. With the heap
passes ahead the 95th stays at 52 to 57 ms for 85 s (run 045127) or to the end (run 043909): frames of about 50 ms
every few frames. Not released. A traced boot over that stretch says what the passes ahead hold up there.

The traced boot over the stretch (gpc-20261209-045731, 110 s from 58 s into the world): 35.5 ms in the middle, 90th
47.5, 70 % of frames off the target. The path runs through the submitting thread of the layer (10.9 ms a frame) and
the title's own `Sleep` calls (14 % of the path); the passes ahead thread sleeps 94 % of its time and holds up
nothing the map can name. So the stepper asks it inside the stretch: arms 0 and 4 by turns of 20 s, same window.
Arm 4 at the 0.8.2 shape (95th about 35 ms) and arm 0 at 50 ms: the passes ahead make the stretch, and are fixed or
removed; both alike: the stretch is the scene's, and 0.8.2's runs were lucky in it.

Result (gpc-20261209-050320, arms by 20 s): no slow stretch this time (95th 37 ms at most after the hitch); arm 0
33.44 ms in the middle (90th 37.02), arm 4 33.46 (36.60). The stretch came in all three runs with the passes ahead
on throughout and in none of the four without them or with arms by turns. Two untraced runs of three minutes, the
stepper holding one arm for the whole run, back to back: arm 4 then arm 0. The stretch in arm 0 alone: the passes
ahead are removed or changed; in both or neither: it is the scene's.

Result (runs 050841 and 051331, one arm held for the whole run): the stretch came in both. Arm 4 (no passes ahead,
0.8.2's shape) 37.1 ms in the middle, 1063 frames over 50 ms; arm 0 (passes ahead) 35.7 ms, 956 over 50; no error
line in either. The stretch is the scene's: after City1's event the card's work grows to about 25 ms with 6 ms of
gaps between lists (the traced boot: 31 ms timed of a 33.3 ms frame, busy 97 %), and every frame that runs long
misses the cap's interval. 0.8.2's gate runs drew the lighter scene. Against the same evening's arm 4 the passes
ahead are 1.4 ms better in the middle; at the own detail 0.3 ms better in the middle and 2.2 ms at the 90th. Kept and
released in 0.8.3. The stretch itself is the next target: the card's 6 ms between lists, waiting for a submission or
a copy.

### The copy queue in the heavy stretch

In the traced stretch (gpc-20261209-045731) the card waits 3.9 ms a frame with a submission sent and held behind the
copy queue (7.9 times a frame, the longest 7.7 ms), of 6.6 ms between lists. The copy queue carries 42.8 MB a frame:
the fed heap 15.6 MB in 118 copies, of which dedup's large ranges are 1.4 MB, buffer objects 22.7 MB in 73 copies,
taken buffers 4.3 MB, pieces 0.3 MB. A buffer object goes up whole at every close of a write lock on it, 311 KB a
close on average, whatever the lock covered: a ring the title fills piece by piece under no-overwrite locks goes up
whole once per piece.

Change: a close sends only the bytes the lock covers (its pointer and size, cut to the object), and the whole object
where the lock lies outside it, at the open-use upload of a submission, in diagnostics builds and with the stepper's
arm 5 (larp-pc shadow.rs `object_written`).

Prediction, one boot of the profile, stepper 20 s between arms 0 (parts) and 5 (whole), five pictures in the last
minute: buffer objects' megabytes on the copy queue fall from about 23 to under 6 a frame in arm 0, the card's wait
behind the copy queue falls by about half in the heavy stretch, and the frame there by 1 to 2 ms; the light scene is
at the cap either way. Bytes that do not fall: the locks cover their objects, the change goes. A picture with wrong
geometry or flicker in arm 0 only, or an error line: the title writes outside its locks, the change goes. Otherwise
kept and released.

Result (larp-20261209-053727, the profile, arms by 20 s): buffer objects' bytes on the copy queue did not move with
the arms, 20 to 26 MB a frame through the heavy stretch and 17 MB after it, about 70 closes a frame of whole objects:
the title's locks cover their objects. Removed.

### The copy queue's waits for tile mappings (prediction)

The long stretches behind the copy queue come about 0.4 times a frame and last up to 7.7 ms, where a submission was
sent late. The copy worker puts a batch's wait for tile mappings (the streamed geometry's pieces, mapped on the
graphics queue behind every flight sent before them) ahead of the whole batch: the buffer objects' and fed heap's
megabytes of that batch then start only once the graphics queue has drained up to the mappings, and the submission
behind the batch waits for all of them on an idle card. Change: only the pieces' copies go behind the wait, the rest
ahead of it (larp-pc host.rs `run_copy_batch`; the stepper's arm 5 as before), and the copy line counts the waits
and the megabytes on either side.

Prediction, the profile, traced from 145 s for 110 s, arms 0 and 5 by 20 s: waits for tile mappings 0.2 or more a
frame in the heavy stretch with several MB each behind them in arm 5; in arm 0 under 0.1 MB behind them, the card's
wait behind the copy queue down by 1.5 ms or more and arm 0's frame 1 ms or more shorter in the middle or at the
90th. Fewer than 0.05 waits a frame: the stretches come from elsewhere, the change goes and the next measure is the
copy batches' own times. Kept and released if arm 0 is not slower and no error line.

Result (gpc-20261209-055059, traced from 145 s, arms by 20 s): the copy queue was told to wait for tile mappings 0.03
times a frame in two seconds of the run and never in the heavy stretch; arm 0 34.55 ms in the middle (90th 40.21),
arm 5 34.76 (40.35), the same. The late stretches behind the copy queue (2.2 to 2.6 ms a frame in 0.4 to 0.5
stretches) come from elsewhere. Removed.

### The copy worker's batches, timed (prediction)

Each batch the copy worker sends (`larp-copy`, at normal priority among the title's busy threads) is timed in three
stretches: from the submission handing it over to the worker taking it, to its signal on the copy queue, to the
copy fence reaching it (a thread of its own waits on the fence), with the batches over 3 ms counted apart. One
boot of the profile, untraced. What the slow batches spend their time on names the cut: the worker taking it late
(its priority), its recording, or the copy queue running it (its bytes, or a backlog of batches before it).

Result (larp-20261209-060023, the profile, untraced): the worker takes a batch 12 microseconds after the
submission hands it over and has its signal on the copy queue 100 later; the copy queue then needs 2.2 ms on
average (7 ms at most) to run it. In City1's light first minute the copy queue carries 0.13 MB a frame in one batch;
from the scene's event on (normal play: traffic and people) 43 MB a frame in 8.3 batches of 5.2 MB, 2.5 to 3 of them
a frame over 3 ms (9.5 MB, 4.5 ms on the copy queue). The copy queue moves about 2.2 GB a second, a third of the
bus, and runs some 18 ms of every 33 ms frame; the heavy stretch is that load. The worker and its priority are not
the cut; the bytes are.

### How many of the copy queue's bytes changed (prediction)

A measurement (`GELLHORN_COPY_DIFF=1`, larp-pc `copydiff.rs`): a copy in the PC's memory of every region that goes
up (the fed heap's 174 MB range, each buffer object and taken buffer), and each send compared with it by 256-byte
lines and 4 KiB pages. One boot of the profile past the event. Dedup's large ranges of the fed heap are 90 %
unchanged; if the threads' ranges and the buffer objects are near that too (over half unchanged by pages), sending
only the changed pages cuts the copy queue's load by as much, and that is built next. If most bytes change, the
bytes are real and the next cut is where they go (the bus).

Result (larp-20261209-061039, the profile, 150 s in the world, after the event): of the bytes that go up a frame,
buffer objects 20 to 23.7 MB, of them 0.5 MB in changed 256-byte lines and 0.55 MB in changed 4 KiB pages;
taken buffers 4.4 MB, 0.24 and 0.41 changed; the fed heap's blocks 14.9 MB, 6.7 and 8.0 changed. Buffer objects are
97 % the bytes they were the last time they went up: the title closes a write lock on a whole object and writes a
few pages of it. The measurement's copies of every region cost about 570 MB of the process's memory (17.0 GB
private against 16.5 GB without it), so a cut cannot keep the bytes themselves. The measurement is removed.

### Buffer objects' closes send their changed pages (prediction)

Change (larp-pc shadow.rs `owned_upload`, `changed_pages`, `fingerprint`): a buffer object's first close sends it
whole and keeps a 256-bit fingerprint of each of its 4 KiB pages (32 bytes a page, under a megabyte for all); every
later close reads the object page by page, fingerprints each, and sends only the pages whose fingerprint changed,
one copy per run of them, into their place in the object's copy. Objects are written by the CPU only (the GPU reads
them), so the card's copy is what was last sent. Taken buffers and the fed heap are not cut: shaders may write them.
Whole as before in diagnostics builds (the check hashes whole objects) and with the stepper's arm 5.

Prediction, two untraced boots of the profile back to back, three minutes in the world, one arm held each: arm 5
(whole) then arm 0 (pages). In the heavy stretch, buffer objects on the copy queue fall from about 21 MB to under
1.5 MB a frame, the copy queue from about 43 to 23 MB, the time submissions stand sent and not begun behind it by
about half, and the frame's middle by 1 to 2 ms with fewer frames over 50 ms. Pictures with wrong geometry or
flicker in arm 0 only, or an error line: a page went unseen, the change goes. Bytes that fall with the frame equal:
kept by the copy queue's own counter. Otherwise kept and released.

Result (the profile, three minutes in the world each, one arm held, LARP_CARD_TIMES on): arm 5 (whole,
larp-20261209-062738) then arm 0 (pages, larp-20261209-063220), the heavy stretch in both from the event on.

| In the stretch (three minutes) | arm 5, whole | arm 0, pages |
|---|---|---|
| Buffer objects on the copy queue, MB a frame | 22.8 | **0.58** |
| The copy queue's batches | 8.5 a frame, 5.2 MB each | 7.3, 2.9 MB each |
| The card's time between lists, ms a frame | 6.6 | **4.2** |
| Of it, a submission sent and not begun | 3.9 | **2.8** |
| Frame, middle of the 5 s medians | 36.5 to 37.4 ms | **33.3 (the cap)** |
| 95th percentile of the 5 s windows | 38.5 to 40.9 ms | **34.0 to 34.3** most windows |
| Whole run: middle; frames over 50 ms | 36.7 ms; 14 | **33.3 ms, 30.0 fps**; 18 |

The heavy stretch is gone at the profile: the frame holds the cap of 30 through it. The pictures of arm 0 show
the porch and the street as arm 5's do; no error line in either boot. The frames over 50 ms are the event's first
seconds and a few loading hitches, in both arms.

Result at the game's own detail (five minutes each, one arm held, back to back): arm 0 (pages,
larp-20261209-063938) 40.3 ms in the middle, 24.8 fps, 347 frames over 50 ms; arm 5 (whole, larp-20261209-064622)
42.6 ms, 23.5 fps, 485 over 50 ms and 3 over 100. No error line in either. The pages are 2.3 ms better in the middle
there too, the same evening (0.8.3's 39.8 ms was another evening's run). Kept, on by default, and released in 0.8.4.

### The fed heap's blocks send their changed pages (prediction)

After 0.8.4 the copy queue carries, a frame, the fed heap's blocks 15 MB at the profile and 19 MB at the game's own
detail (the threads' announced ranges joined, read at the send), taken buffers 4.4 MB and pieces 0.3 to 5 MB. The
blocks' bytes were measured 8.0 MB in changed 4 KiB pages of 14.9 at the profile. Taken buffers are left as they are:
shaders rewrite them in place, so the card's copy is not what was last sent.

Change (larp-pc heapfeed.rs `printed`, `read_blocks`, `mark_written`): the blocks are read page by page on the card
buffer's 4 KiB grid. A whole page whose fingerprint is that of the bytes a block last sent there whole, and that no
copy of the feed's numbered at or past that send's bound has written since (each feed copy marks its pages with its
number), is left out; a part of a page goes and forgets the page. What goes up is the bytes that were compared, read
once. The card's own writes stay out of the blocks as before (`cards_own`), the assumption the large ranges' dedup
has run on since 0.8.0. Whole in diagnostics builds and with the stepper's arm 6.

Prediction, the game's own detail, five minutes each, one arm held, back to back: arm 6 (whole blocks) then arm 0.
The fed heap's bytes fall from about 19 to under 11 MB a frame; the submission thread's added reading and
fingerprinting costs under 1 ms of its time; the frame's middle 0.5 to 1.5 ms shorter. A frame equal with the bytes
fallen: kept by the copy queue's own counter, unless the frame is longer. Pictures wrong in arm 0, or an error line:
removed.

Result (the game's own detail, five minutes each): arm 6, whole blocks (larp-20261209-071530), 38.4 ms in the middle,
292 frames over 50 ms; arm 0, pages (larp-20261209-072215), 39.4 ms, 956 over 50 ms, the 5 s windows' 95th
percentile 51 to 64 ms against 42 to 56. The fed heap's bytes fell as predicted, 18.8 to 11.8 MB a frame, but its
copies rose from about 140 to 205 a frame, and the submission thread now reads every block page by page,
fingerprints it and copies what goes twice: the frames it sends late are the long ones. Removed. The blocks' bytes
are cut only where the work is not on the submission thread's path (read where they are announced, or by a thread
of their own ahead of the send).

### The game's own detail after 0.8.4, traced (prediction)

One traced boot of the game's own detail (two minutes traced, card times on), to choose the next cut. Expected: the
frame about 39 ms, the card's work about 26 ms a frame and its time between lists down from 8 ms (0.8.3's map) to
about 5; larp about 44 % of the path's samples, `stage_lists` its top function. If the card's work and gaps fill
90 % of the frame or more, the next cut is on the card's side (what it waits for between lists); if not, it is the
binding of each draw on the render threads.

Result (gpc-20261209-073137, two minutes traced, 2,840 frames): the frame 41.1 ms on the traced path (39.9 untraced
over the run), the card's work 25.6 ms a frame and 8.3 ms between lists, the card about 34 of 41 ms busy or waiting
between lists. Between lists: 3.9 ms a submission not yet sent (the card idle for the processor, one stretch a frame,
up to 12 ms), 2.2 ms a submission behind the copy queue, 1.3 ms behind the layer's copies back. The copy queue's
batches run near the bus's speed (about 5 GB/s once begun); at the own detail it carries 19 MB of the fed heap's
blocks, 4.5 MB of taken buffers and 0.3 to 5 MB of pieces a frame, about 4.4 ms of its time, so the copy queue has
at most about 2 ms left to give here. `stage_lists` stays the path's top function of larp's (6.3 % of its samples),
`larp_read_in_place` next (3.8 %, a third of it the blocks' reading on the submission thread). Next: the
processor's path, the render threads' binding of each draw.

### One recording thread holds the frame (prediction)

`gellhorn-map` gained `--path <frame>` (one frame's walk in time order), `--spans` (each frame, the title's
threads' time run inside it) and `--when <function>` (when in the frame a function's samples fall). On the traced
own-detail boot (gpc-20261209-073137) the path of a typical frame is 3 ms of job workers and the phase starter, then
**one recording thread running 29.5 to 30.3 ms without a break**, then 0.7 to 2 ms of the phase starter and 0.7 to
3 ms of the submission thread. Across the frames the longest recording thread runs 32.5 ms in the middle and the
eight's mean is 23.0: one thread has about 9.5 ms more than the mean, a different thread each frame. Its stacks
hold `title+0x15b4ab0` in 42 % of its samples against 0.2 % on the other threads (with `title+0x248ca90`,
`+0xdc0130`, `+0x248d000`), and twice the others' share of indirect executions; those samples fall from 16 to 40 ms
after the present, after the thread recorded other phases from 2 to 16 ms. So one render phase of about 14 ms is
recorded by one thread, and begins late.

The title's call of each render phase (`frame_render_phase_invoke`, title+0x43c3890, larp's Tracy hook) now also
times each phase by its number when `GELLHORN_PHASES` is set: calls, ms a frame, the longest call, when it began after
the frame's first phase. One untraced boot of the game's own detail, 150 s. Prediction: one phase (a g-buffer or
shadow cascade part) of 10 to 15 ms a frame, begun 12 to 18 ms after the frame's first. If it begins that late while
the threads that take phases are free from the start, the order in which the threads take phases is the cut (the
heavy one first, its lists still sent in the title's order), worth up to the 9.5 ms by which the longest thread
exceeds the mean; if the phase waits for something to begin, the cut is splitting it.

Result (larp-20261209-075723, 150 s untraced, 37.6 ms in the middle): per frame, phase 67 (four calls) 18.1 ms,
**lighting 16.9 ms in one call begun 15.7 ms after the frame's first phase**, cascade shadows 2 15.6 ms begun at
11.5, g-buffer trees 13.2 at 4.1, phase 78 11.3 at 7.2, scene water 11.0 at 16.2, g-buffer batch lod 10.5 at 4.7,
cascade shadows 1 8.2 at 10.8; the rest under 6 ms each. The starts follow the title's list. The title's recording
threads (`frame_subrender_worker_main`, title+0x43c4140) take jobs from one ring of 128 under a lock, first in first
out (title+0x9c3ba30, last taken at +0x9c3be4c, count at +0x9c3be50); `frame_run_render_phases` pushes a run's
parallel phases there in its list's order, a null job for each thread after the run, then waits for the jobs in
order and sends each one's list (a job keeps its list at +0x10; its phase number is at +8). So which thread records a
job, and when, does not change the order the card gets the lists in. The heavy phases are taken when they come up,
lighting last of them, and its thread runs some 9.5 ms past the others.

### The recording threads take the heaviest phase first (prediction)

The call that takes the queue's lock before a thread takes its next job (title+0x43c42ac) now calls larp's
`take_locked`: the lock, then the queued job of the run (up to its first null) whose phase recorded longest on
average (each phase's µs kept from the phase call's hook) goes to the front if it is 8 ms or more; the others keep
their order. Default on (`LARP_PHASE_ORDER=0` leaves the title's order); the stepper's arm 7 leaves it too. One boot
of the game's own detail, traced 180 s with arms 0 and 7 alternating every 20 s. Prediction: arm 0 4 to 8 ms
shorter in the middle than arm 7, the longest recording thread's time inside a frame (`--spans`) down from 32.5 to
26 ms or less, the card's wait for a submission not yet sent the same or longer. Kept at 2 ms or more with no error
line and no hang; a hang or a wrong picture removes it.

Result (gpc-20261209-081153, 180 s traced, arms 0 and 7 alternating every 20 s): arm 0 (every heavy job first) median
38.81 ms, 90th 45.09, 2504 frames; arm 7 (the title's order) 39.91 ms, 90th 44.46, 1967 frames: 1.1 ms, under the
2 ms the prediction asked. The order moved as meant: lighting begun 2.2 ms after the frame's first phase (16.6 in
arm 7), cascade shadows 2 at 2.2 (12.3), and the run's last phase ends about 27.7 ms after the first began (34.7). Two
things took most of the 7 ms back. The heavy phases record longer when they all run at the start (lighting 24.5 ms
against 18.0, cascade shadows 2 19.1 against 17.0, scene water 14.8 against 12.1), and the light phases that come
first in the list wait behind them (phase 67's four jobs begun 17.2 ms after the first against 7.0), so the title's
sending thread (`title+0x2481e90`, larp's `queue::execute`, about 11.5 ms of `ExecuteCommandLists` a frame, its
reads of the fed heap blocks the most of it) gets the first lists late and sends the frame's lists after the
recording ends: the frame's path after the last recording thread is 5 to 7 ms of it in arm 0, 1 to 2.5 ms in arm 7.
The card did the same work in both (25.0 ms a frame, 7.5 ms more between lists).

### Two heavy phases first a frame (prediction)

Only the two heaviest queued jobs go first each frame (the count is reset when phase 62 begins); the rest keep the
title's order, so six threads keep taking the light jobs that come first and the sender is fed as in the title's
order. Arms in one boot, 20 s each over 240 s traced: 0 (two a frame, the default), 5 (four), 6 (every heavy one, as
above), 7 (none). Prediction: arm 0 3 to 5 ms shorter in the middle than arm 7 and 2 ms or more shorter than arm 6;
the frame's path after the last recording thread back to 1 to 2.5 ms. Kept at 2 ms or more against arm 7.

Result (gpc-20261209-082907, 240 s traced, arms by 20 s; the first 20 s, arm 0's, were still the world's loading at
about 33 ms and are left out): arm 0 (two a frame) 36.88 ms in the middle, 90th 42.40, 1043 frames; arm 5 (four)
40.81 and 49.63; arm 6 (every heavy one) 39.63 and 45.18; arm 7 (the title's order) 40.88 and 46.05. Two a frame is
4.0 ms under the title's order in the middle and 3.6 ms at the 90th. Frames over 100 ms: one or two in each arm, of
the sending thread and the world's loading (a 3.25 s frame 4 s into the window, 16 draws a frame then); no error
line, no hang. Kept, two a frame; arms 5 and 6 removed, arm 7 leaves the order.

### Release 0.8.5's gate (prediction)

Two heavy phases first over 0.8.4, untraced: the RX 7600's profile in City1, three minutes, at its cap (33.3 ms in
the middle, 0.8.4 33.3) with fewer frames over 50 ms than 0.8.4's 347 at most; the game's own detail in City1, five
minutes, 37 to 38 ms in the middle (0.8.4 40.3); the own detail in House1 and in the cell (`Cell1`), two minutes each,
to check other scenes' phase lists for a hang. No error line, no device error in any. Released if neither City1 run
is slower than 0.8.4's and none hangs.

Result: the RX 7600's profile in City1 ran 33.3 ms in the middle, its cap (30.0 fps; run 084223), 5 frames over
50 ms, none over 100. The game's own detail in City1 ran 36.3 ms (27.5 fps over five minutes; run 084710; 0.8.4 40.3),
378 frames over 50 ms, 8 over 100. House1 at the own detail 33.7 ms (29.7 fps; run 085352), the cell 33.4 ms (29.9
fps; run 085741). No error line and no device error in any. Released as 0.8.5.

### Buffer objects' pages read under their own lock (prediction)

0.8.4's close of a buffer object reads every page of it and compares fingerprints (some 23 MB a frame) under
`OWNED_SENDS`, the one lock every upload of objects and taken buffers takes, and the submitting thread takes it at
every submission. The traced boots after 0.8.5 have `owned_upload` at 5.7 % of the path's samples and the path passes
from job worker to job worker through that lock several times a frame (0x7ff73f54dd18, `OWNED_SENDS`), early in the
frame where the game's jobs run. Now the close takes the object's own lock first and reads and compares under it
alone; `OWNED_SENDS` is taken only to cut the piece and queue the upload. The stepper's arm 6 reads under
`OWNED_SENDS` as before. Prediction: arm 0 0.5 to 1.5 ms shorter in the middle than arm 6 at the game's own detail,
the path's passes through `OWNED_SENDS` gone from its top waits. Kept at 0.3 ms or more with no error line.

Result (gpc-20261209-091627, 180 s traced, arms 0 and 6 by 20 s): arm 0 35.53 ms in the middle, 90th 41.84; arm 6
(read under `OWNED_SENDS`) 35.83 and 41.64. The path's passes through `OWNED_SENDS` went from 3.6 a frame (the boots
before) to 1.1. 0.3 ms, at the line the prediction drew and inside the arms' noise; frames over 50 ms 61 in arm 0
against 28 in arm 6, over 100 ms 11 and 7. Kept for the lock's own counter, not released alone. The frame now: the
card about 96 % busy by larp's count (28.5 to 30 ms on the graphics queue, 4.6 to 6.5 of it between lists), several
5 s windows at the cap's 33.3 ms. A frame's path: the game's jobs and the phase starter about 4 ms, one recording
thread 22 to 27 ms (the eight threads now end near together: busy 24.2 to 24.4 ms a frame each), the sender about
2 ms.

### One, two or three heavy phases first (prediction)

Arms of the count moved a frame: 0 (two, 0.8.5), 8 (one), 9 (three), 7 (none); 20 s each over 240 s. With the
recording threads ending near together, the count matters less than before: prediction 0, 8 and 9 within 0.5 ms of
each other, 7 3 to 4 ms longer. The count that is best by 0.5 ms or more becomes the default. The same boot samples
larp's memory (working set, private bytes, the system's commit charge) every 5 s, for players' reports of 16 GB
filled, and the processors' use for 60 s.

Result (gpc-20261209-094235, 240 s traced, 20 s per arm): two moved (0) 35.94 ms in the middle, 90th 42.24; three (9)
35.70 and 41.41; one (8) 37.32 and 42.79; none (7) 39.50 and 44.28. Three is 0.24 ms ahead of two, under the 0.5 ms
line: two stays, the arms for one and three are taken out again. The first boot of this pair (gpc-20261209-092607)
lost its frame table to a full disk.

### larp's memory on the owner's PC

Players report 16 GB of RAM filled. Sampled every 5 s through the boot above (own detail, City1): larp's working set at
most 9.6 GB, its private bytes at most 17.2 GB; the system's commit charge at most 27.6 GB of 16 GB of RAM, free
physical memory at least 1.5 GB. larp's own line at the same time: host copies of title memory 794 MB; the card's
count of the PC's memory shared with it 1.16 GB. A walk of larp's address space 337 s in (working set then 8.4 GB):
- mapped 6.2 GB committed, almost all of it two views at host addresses: one of 4.2 GB with 17 MB resident and one of
  1.7 GB with 255 MB. By the memory map of the morning ("Where the 16.6 GB go") these are the cache files (the
  pipelines' and the shaders'): backed by their files, so no commit charge, and their pages clean.
- private 16.7 GB committed. The title's own heaps at its addresses (0x9_0000_0000, 0xd_2f20_0000 and their
  neighbours) about 4 GB committed, 2.9 GB resident. Upload and read-back heaps (write-combined, 128 MB each) about
  2.5 GB committed, few of them resident in the working set (the card's count above has them). 4190 allocations under
  64 MB each: 8.4 GB committed, 4.0 GB resident, owner not yet known.
- the images (larp, the title, the drivers) 0.5 GB.

The process's default heap (`HeapSummary`, a measure taken once and removed: its walk held the heap for 7 s and made a
6.7 s frame): 3.69 GB committed, 3.43 GB of it given out, so about 260 MB free and kept; giving free memory back
(`HeapOptimizeResources`) is worth no more than that. The loaded textures' pages of the streamed arena are already
given back to the system after their place (`crate::streamed::give_up`). What is left that the layer can cut is the
translations and containers the shader table keeps (about 1 GB, `crates/larp-gpu/src/pipeline.rs`), which the plan
keeps for phase 4's one batch.

### Transient lists built twice in a recording (a measure)

Where the path's time goes now (gpc-20261209-094235, the game's own detail): `larp_gpu` on the stack in 70.5 % of the
path's samples. `list::` (the title's commands on the recording threads) 40.7 %, of which the bind 27.3 % and the
table lists (`stage_lists`) 18.2 %; the calls into the runtime 11.2 % and the driver 10.7 %; the sender's
`queue::execute` 10.0 %. A list cache by content would serve a transient list whose words were built before in the
same recording (host list, live serial, staged slots unmoved, view heap). Counted for one boot (profile,
larp-20261209-102730): 1,216 to 1,245 of 11,000 to 11,350 transient lists a frame, 11 %: at most about 0.7 ms of the
path. Not built; the counter is removed.

### The profile without its cap after 0.8.5 (prediction)

The RX 7600's profile (1440p, FSR Quality, High, ray tracing) at `LARP_FRAME_RATE=60`, traced 120 s: before 0.8.4 it
ran 32.68 ms in the middle with the cores split (34.27 without). Prediction: 29 to 31 ms now, the card 85 to 92 %
busy. Decision: the card at 95 % or more makes the card's work the next target for 40; under it, the path's
translation work stays the target.

Result (gpc-20261209-103309): 32.83 ms in the middle, the card 95 % busy by larp's count. Of the card's 29.57 ms
timed, 5.99 are between lists: 2.58 behind waits for the copy queue, 1.65 a submission not yet sent, 1.30 and 0.83
behind the layer's texture uploads and mip copies. The copy worker's batches: about 8 a frame, 2.6 MB each, 0.8 ms
from handing over to the fence; one a frame of 15.6 MB takes 3.5 ms, and the graphics queue stands behind it. The
card's own work is 23.58 ms a frame (42 fps); the waits are the next target.

### The copy batch of 15.6 MB (prediction)

The fed heap sends 15.63 MB a frame, nearly all in one batch. Prediction: the frame heaps' flip carries 10 to 14 MB
of it (per-frame allocations, new bytes each frame); the cache write-backs and transient pages the rest.

Result (larp-20261209-104822, the fed heap's line at info for one boot): the frame heaps' flip sends nothing. Transient
pages released at the title's enqueues send 10.9 to 11.0 MB a frame in 83 to 84 copies (whole 128 KiB pages); cache
write-backs 3.7 MB in 6,486 ranges. The prediction was wrong.

### The fed heap's copies sent at the enqueues (prediction)

A thread of the feed's own (`larp-feed`, `heapfeed::send_soon`, `Host::heap_early`) takes what the threads announced
as soon as an enqueue of the title's lists releases its transient pages, and hands it to `larp-copy` then, rather than
at the next host submission; the submission goes behind it as behind any copy before it. The stepper's arm 8 is the
old way. Profile uncapped, arms 0 and 8 alternating every 15 s in one boot. Prediction: the card's wait for the copy
queue falls from 2.6 ms a frame to under 1, the frame from 32.8 ms to 30.5 to 31.5 in arm 0. If the title submits
right after it enqueues, nothing changes, and the transient pages must go up at their retirement instead.

Result (gpc-20261209-110254): arm 0 (sent at the enqueues) 32.18 ms in the middle, 90th 41.09, 30.8 fps on average;
arm 8 (at the submissions) 32.53, 90th 49.97, 28.5 fps. By arm, from the card-time lines: the wait for the copy queue
1.06 ms a frame against 2.48, the card's time between lists 2.96 against 5.34, a submission not yet sent 0.36 against
1.52. The card is now 97 % busy; its own work, about 25 ms a frame, holds the frame. Kept (769fe892).

Gate (runs 111430 to 112957): profile City1 30.0 fps (cap), 5 frames over 50 ms in three minutes; own detail City1
36.9 ms (27.1 fps), 104 over 50; House1 33.3 ms and Cell1 33.4 at the profile; no error line.

### Sent at the enqueues, at the game's own detail (prediction)

The own-detail gate run (36.9 ms) is 0.6 ms over 0.8.5's (36.3), where the thread that sends the lists holds the
frame and the feeder's reads may hold it at the lock they share. Arms 0 and 8 in one boot, own detail, uncapped.
Prediction: arm 0 equal to arm 8 within 0.5 ms in the middle, and better at the 90th percentile.

Result (gpc-20261209-113403, arms 0 then 8; gpc-20261209-114219, arms 8 then 0): own detail arm 0 38.02 and 36.61 ms in
the middle, arm 8 37.13 and 35.97; 90th 44.30/42.28 against 43.35/42.71. The wait for the copy queue fell (1.46 and
1.38 against 1.71 and 1.72), but the card's own work rose by about as much: copies running beside the lists slow
them, as both share the link to the PC's memory. By arm, the card's time timed: 29.87 against 29.26 ms (profile),
33.62 against 33.26 and 32.35 against 31.56 (own detail). Reverted (e11a6763). What helps the card here is fewer
bytes over the link, not their moving in time.

### The title's async compute against two more recording threads (prediction)

With eight recording threads larp turns the title's async compute off (twelve track slots for every context); the
card runs everything on its graphics queue, 25 to 28 ms a frame, 94 to 97 % busy. `LARP_SUBRENDER_WORKERS=5` leaves
the title's five threads and its async compute on. Profile uncapped, one boot each. Prediction: with five, the
compute queue takes 3 to 6 ms a frame of the card's work beside the graphics queue, and the frame, card-bound, runs
1 to 3 ms faster; if the recording threads then hold the frame, it runs slower.

Result (larp-20261209-114939, five threads): the compute queue took 3.6 to 3.9 ms a frame, the graphics queue timed
27.2 to 27.7 with 7.7 to 8.4 between lists, and the frame ran 35.6 ms in the middle (32.8 with eight and no async
compute): the five threads hold it. Eight threads with async compute need track slots for the added threads' second
contexts; not done.

### The transient pages' unchanged chunks (a measure, then a prediction)

Measured (larp-20261209-115757, a fingerprint per 4 KiB chunk at each release, removed): of 2,650 to 2,725 chunks a
frame of released transient pages, 1,586 to 1,635 (60 %) hold what they held at the page's last release; 11 to 14
are all zero. Built: a send's blocks put up of the pool's chunks only those whose fingerprint
(`shadow::fingerprint`, 256 bits) changed since a send last put them up (`heapfeed::pool_runs`); every other copy of
the feed's into the pool forgets the chunks it writes. Arm 8: whole. Prediction: about 6.5 MB a frame less over the
link, the card's wait for the copy queue from 2.5 to under 1.5 ms, the frame 1 to 1.5 ms faster uncapped at the
profile, the pictures as before.

Result (larp-20261209-120643, profile uncapped, arms of 15 s in one boot): the dedup sent 1,078 to 1,094 of 2,670 to
2,698 chunks a frame (4.4 MB in place of 10.9), yet arm 0 ran 36.3 ms in the middle against 33.9 with arm 8 (whole
pages). The card's wait for the copy queue stayed (2.46 against 2.58 ms) and the time between lists grew (9.69
against 6.27): reading and fingerprinting 11 MB a frame on the submission thread, under its lock, costs more than the
link saves. Removed. Fewer bytes over the link only pays where the bytes are not read again on the CPU to find them.

### Where the render thread sleeps (a measure)

The trace of larp-20261209-120643 (gpc-20261209-120642): the CPU path is the title's render thread for the whole
frame, and 40 % of its samples are `NtDelayExecution` under `SleepEx` called by the AMD driver (amdxc64) inside
larp's `Host::execute_late`, with `RtlQueryPerformanceCounter` beside it: the driver polls and sleeps inside a call
larp makes while it submits. larp's own count: the title's ExecuteCommandLists 12.3 to 13.5 ms a frame inside
(8 calls, the longest 7 to 8 ms), its present 20.6 to 21.5 ms; yet the card is idle about a third of the frame
(work 23.9 ms of 33.9). Measure: each host ExecuteCommandLists (graphics, copy), Signal, Wait and the swap chain's
Present timed, per frame. Prediction: one of them holds 10 ms or more a frame; that call is the lever.

Result (larp-20261209-123538, profile, uncapped): the swap chain's Present holds 20.3 to 21.3 ms a frame (one call);
the host's ExecuteCommandLists 1.2 ms (11.5 graphics, 7 copy), Signal 0.1, Wait 0.1. The layer's swap chain has two
back buffers: a present waits until the card has finished the frame before it, so the render thread is at most one
frame ahead, and the card runs dry at each frame's start until the next frame's lists come.

### Three back buffers (prediction)

Built: three back buffers (arm 8: two, made again at each arm change). Prediction: the Present's wait falls from 21
to under 10 ms a frame, the card's time between lists from 6.3 to under 4 ms, the frame 3 to 6 ms faster uncapped at
the profile (33.9 to about 29), one frame more of input latency (about 30 ms at 30 frames a second).

Result (larp-20261209-124241, gpc-20261209-124241, arms of 15 s): three back buffers 32.06 ms in the middle, two
32.00; the Present held 18.4 and 18.3 ms a frame. The back buffers are not what the present waits for. Removed.
Measure next: the graphics submissions the card has not finished, right before and right after the Present.
Prediction: close to zero after (the present waits for the card to finish the frame it shows).

Result (larp-20261209-125222): 9 graphics submissions the card had not finished right before the Present, 3.1
right after; the Present held 18.5 to 20.9 ms. The present waits until the card is nearly through the frame it
shows. The driver's settings (read only): `KMD_DeLagEnabled = 1`, Radeon Anti-Lag on for every program; Anti-Lag
sleeps in the Present so the CPU does not run ahead of the card, and this title's lists come through its frame, so
the card runs dry at each frame's start.

### Radeon Anti-Lag off for the process (prediction)

Built: at each game tick, the driver's Anti-Lag 2 interface (`AmdExtD3DCreateInterface`, the one larp's Anti-Lag 2
option uses) told off; an application that speaks Anti-Lag 2 takes the driver's Anti-Lag 1 off. Arm 8: told quiet
(0) instead. Prediction: in arm 0 the Present holds under 5 ms, the card's time between lists falls by 2 ms or more,
the frame 3 ms or more faster uncapped at the profile; latency one frame more, as any game without Anti-Lag.

Result (larp-20261209-125935, gpc-20261209-125935, arms of 15 s): arm 0 (told off) 34.61 ms, arm 8 (quiet) 33.71;
the Present held 20.3 and 20.5 ms, 3.1 submissions in the air after it in both. Telling the driver off changes
nothing. Next, Anti-Lag 2 on (`LARP_ANTILAG2`): with it on the driver's Anti-Lag 1 is surely off and the wait moves
to the tick's start. Prediction: if Anti-Lag 1 is the Present's wait, the Present falls under 5 ms; if the Present
still holds about 20 ms, the wait is the swap chain's or the system's, not Anti-Lag.

Result (larp-20261209-130550, Anti-Lag 2 on, no stepper): the Present 0.29 to 0.32 ms, 13.5 submissions in the air
before it and 12.5 after; the frame 32.1 ms in the middle (31.2 fps) against 33.6 to 34.4 in the boots before. The
Present's wait was the driver's Anti-Lag 1. Next, three arms in one boot: 0 Anti-Lag 2 on at every tick, 4 told off
at every tick after it was once on, 8 quiet (the driver's own Anti-Lag 1). Prediction: arm 4 the fastest (no pacing
at all, the CPU runs ahead as far as the title lets it), arm 0 1.5 ms faster than arm 8.

Result (larp-20261209-131148, gpc-20261209-131148, arms of 15 s): Anti-Lag 2 on 31.67 ms in the middle and 34.61
at the 90th (31.4 fps); told off after on 32.68 and 49.22 (its Present 19.3 ms: told off, the driver's own comes
back); quiet 33.82 and 49.55 (Present 19.9). With Anti-Lag 2 on the Present held 1.0 ms, 10 submissions stayed in
the air after it, and the card's time between lists fell from 5.55 to 2.33 ms. Built: Anti-Lag 2 on by default
(the option's default; off in the settings or the menu gives the driver's own back). The measures removed.

Gate prediction (the release build, against 0.8.5): the profile holds its 30 in City1 with fewer frames over 50 ms
than 0.8.5's 5; the title's own detail under 36.3 ms in the middle; House1 and Cell1 at or under 33.7 and 33.4; no
error lines.

Gate result (release build, Anti-Lag 2 on by default): the RX 7600 profile 33.3 ms in City1 (its cap of 30), 4 frames
over 50 ms in three minutes (0.8.5: 5); House1 33.3 (cap); Cell1 33.3 (cap); the title's own detail in City1 37.3 ms,
214 frames over 50 ms and 2 over 100 in five minutes. The same evening, the same build told Anti-Lag 2 off
(`LARP_ANTILAG2=off`, larp-20261209-134517): 36.8 ms, 514 frames over 50 ms, 5 over 100. At the title's own detail
the frame is the sender's, not the card's, so the middle stays (0.5 ms, inside a run's spread) and the stutter falls
to less than half. No error line in any run. Kept.

Memory, sampled in that run: larp's private bytes 9.8 GB just after the world showed, 14.8 GB at the end of five
minutes in City1 (working set 6.4 then 8.9 GB); the PC (16 GB) had 5.4 GB free at the start. Players with 16 GB and a
small page file run out of memory; next, where the 14.8 GB are.

### Memory over fifteen minutes (prediction)

Release 0.8.6 (patch fe550c6c), the title's own detail, City1, 900 s in the world, `LARP_MEMORY_REPORT=1` and
`gellhorn\run-mem.ps1` every 3 s. Prediction: larp's private bytes rise fast for the first five minutes (9.8 GB at the
world's first frame, 14.8 at five minutes) and then level off under 17.5 GB; if they still rise by more than 1 GB in
the last five minutes, something grows without a bound and is the first cut.

Result (larp-20261209-141032, 900 s in City1 at the title's own detail): larp's private bytes 15.3 GB already at the
menu and the load (working set 8.4 GB, pages read from disk 16,374 a second on average there), 16.4 GB 60 s into the
world, then 17.0 GB at most to the end; working set at most 9.6 GB, the PC's free memory at least 1.4 GB, pages read
from disk 563 a second on average in the world, 30 frames over 100 ms in fifteen minutes. Prediction right: no
growth without bound; the size is taken at the load. By the memory map at 11 minutes: write-combined (the card's
allocations) 7,562 MB committed, 1,585 in memory; the title's heaps 4,436 and 3,003; the process heap 3,330 and
3,317 (the shader table's translations 854 and containers 188 of it); other private allocations of 1 MB and more
1,400 and 1,322 (single ones of 256, 252, 128, 128, 128, 82 and 51 MB); mapped files 5,902 and 610.

Next, an instrument of our own: who holds the process heap's other 2.3 GB and those big blocks. `memsites` (build
feature of `gellhorn-pc`, `crates/gellhorn-pc/src/memsites.rs`): a global allocator that keeps the stack of every
block of 8 KiB and more and logs once a minute the stacks holding the most bytes alive. Prediction: Rust's blocks
alive come to 3 to 4 GB, the shader table's at the top, and among the next five a store of whole title buffers or
pages.

Result (larp-20261209-142934, 420 s, the memsites build): Rust's blocks of 8 KiB and more 1,630 MB alive, smaller
357 MB: about 2.0 GB of the 4.7 GB the process heap and the big private blocks hold. By stack (`gellhorn-map
--names`): the shader table's translations 842 MB (`shader_cache::decode` from `pipeline::translate`, 14,751
blocks); the title's audio memory 251 MB in one block (`larp_hle::modules::audio::ApuAlloc`); the title's `XMemAlloc`
82 MB; the pipelines' lists of shaders 85 MB (`pipeline::created::ListedShaders::resolve`) and compute creation 53 MB;
the fed heap's written-back buffers 45 MB; the host view heap 25 MB; the rest under 10 MB each. Prediction wrong:
Rust holds 2.0 GB, not 3 to 4. The other 2.7 GB are not Rust's: the card's driver and D3D12's runtime allocate from
heaps of their own. Next, the same build also keeps the heap calls of `amdxc64.dll` and `D3D12Core.dll` (their
import slots, in this process only). Prediction: the driver holds 2 GB or more, most of it made by pipeline creation.

Result (larp-20261209-144407, 300 s, the driver's heap calls kept): `amdxc64.dll` 1,490 MB alive, Rust's 2,005 MB
(blocks of 4 KiB and more 1,705, smaller 300); `D3D12Core.dll` imports no `HeapAlloc` by that name, so it is not
counted. The process heap and the big private blocks hold 4,788 MB: about 1.3 GB stays unnamed (the driver's own
`VirtualAlloc`, other modules, the instrument's 64 MB table). Prediction partly right: the driver holds 1.5 GB, not
2, and pipeline creation made most of it. By stack (`gellhorn-map --names`):

| Holder | Alive | Made by |
|---|---|---|
| The shader table's translations | 842 MB in 17,208 blocks | `shader_cache::decode` from `pipeline::translate` |
| The driver, graphics pipelines | 291 + 267 + 189 MB (the last in 3,574 blocks, one per graphics pipeline kept) | `pipeline::blobs::pipeline` from `unless_on_disk`, `Pending::make` |
| The driver, mesh and other pipelines | 62 + 46 + 40 + 25 + 17 + 15 MB | `pipeline::host::mesh_pipeline`, `pipeline::host` |
| The driver, at device creation | 256 + 128 MB in two blocks | `host::create` |
| The title's audio memory | 251 MB in one block | `larp_hle::modules::audio::ApuAlloc` |
| The pipelines' lists of shaders | 96 + 75 MB | `pipeline::created::ListedShaders::resolve` |
| The title's `XMemAlloc` | 82 MB | `larp_hle::modules::xmem` |
| The fed heap's written-back buffers | 45 + 9 MB | `heapfeed.rs:969` |

So about 2.0 GB of the RAM larp holds are the 6,256 pipelines it keeps and their translations: the driver's
pipelines about 0.95 GB, the translations 0.84 GB, the lists 0.17 GB. The translations are needed only to make a new
pipeline from a shader already met, and the shader cache on disk holds them: dropping the decoded bytes once their
pipelines exist and decoding again on need gives back 0.84 GB without changing the cache. Both live in
`crates/larp-gpu/src/pipeline/` and `shader_cache.rs`, which the plan's rule 4 keeps for phase 4.

**The translations' code read back from the disk (patch after f25e0449).** The owner's word of 2026-12-09 ("don't stop
your current work") opens `pipeline/` for this cut. A translation's host code (`HostShader::dxil`) now moves into
`pipeline::Code`: the first pipeline made from it takes it, and from then on it lives only while a pipeline being made
holds it (`Weak`); the next pipeline reads it back through `shader_cache::host_shader`, a hit on disk. Replacements'
code, and all code when no cache folder is open, stay kept as before. Prediction for City1, 300 s at the title's own
detail with `LARP_MEMORY_REPORT=1`: the process heap falls from 3,320 MB to about 2,500 MB; the memory line says code
kept for good about 0 MB and a few thousand read-backs, under 3 s summed over the threads; the frame as before (the
memsites boot gave 35.6 ms, slowed by its own stacks); no error lines.

Result (larp-20261209-151014): the process heap 2,488 MB against 3,320, **832 MB less**; code kept for good 6 MB (the
replacements'); the frame 35.4 ms (28.2 fps) against 35.6, worst 165 ms; no error lines. 29,353 read-backs in 10.4 s
summed over the pipeline threads, 0.35 ms each. But the world showed after 329 s against 79: the boot's
`shader_cache.rs` had a new function, and that file is part of the cache's key, so every shader was translated again.
That file is now left as it was (a translation through the cache is counted there, which says the cache is on), so
players keep their caches.

**Gate for 0.9.0, the 60 cap.** The owner's word of 2026-12-09: the aim is 60 on High and every frame over 30 counts,
so the preset's cap goes from 30 to 60 (the launcher lifts an old 30 once) and the gate runs at it. Prediction: world
in about 80 s again (the old cache entries hit); profile City1 about 31.5 ms (0.8.6 uncapped: 31.7); own detail about
35.5 ms; house and cell over 30 fps; no error lines.

Result: no error lines in any boot; world in 68 s; profile City1 30.8 fps, own detail 27.9, house 30.8, cell 33.9.
The profile is 0.6 fps under 0.8.6 uncapped (31.4): within the spread between boots, not checked apart.

### Port Gellhorn's look in the game (prediction)

The in-game menu (F10), the performance panel (F9) and a toast at the top while the pipelines are made, all painted on
the CPU in the launcher's look (its fonts through GDI) and laid over the frame as the old panels were. The panels
repaint on their own thread four times a second and only when they change; the toast is small (about 500 x 124 pixels
at 1080). Prediction: the toast shows "Preparing shaders for this PC" with a filling bar at world entry and leaves once
they are made; nothing else changes: the same frame rates as 0.9.0 within the spread (profile City1 about 30.8 fps), no
error lines. A boot never opens F10 or F9 (no input), so those two are checked in pictures and tests only, and the owner
sees them live.

Result (gate, 0 errors in each): world in 67 to 70 s; profile City1 30.2 fps (0.9.0: 30.8), own detail 27.2 (27.9),
house 31.3 (30.8), cell 37.6 (33.9). Two a little under 0.9.0 and two over, by up to 0.7 fps either way in the city:
the spread between boots, no cost of the panels seen. The engine's saved frames were read before the panel was drawn,
so no picture showed the toast; they are read after it from here on.

**A picture boot, the panel on from the start** (`LARP_PERF_OVERLAY=medium`, City1, 60 s in the world, pictures asked
for through the entry). Prediction: the toast in the pictures as the pipelines are made, the F9 panel in every one
after, its frame rate near 30; no error lines.

Result: the toast showed ("Carregando shaders salvos", 84288 / 84288) and the panel in every picture after it, 31.1
fps and no error lines; the saved frames are now read after the panel. The panel's 1% low read 3 a minute into the
world: the lows counted the loading screen's frames of 1.3 and 3.7 s. Frames of a second or more now count for the
longest only. Another boot with that, pictures saved whole (on demand): prediction the same, the lows near 20.

### Frame generation's pictures on a queue of their own (a measure, then a fix)

Measured by a helper with its own instrument (`GELLHORN_PACING=1`: each present's time and when it reached the
screen), City1, FSR 2x, the window at 155 Hz. Every copy and present went on the graphics queue behind all the title
had sent; the card runs about 31 ms of a 37 ms frame behind the title, so the title's own picture reached the screen one
refresh before the next generated one, which mostly took its place: 22 to 43 pictures shown a second of about 54
presented, 12 to 33 never shown, the gap between shown pictures 6.5 to 25.8 ms in the middle, 71 at the 90th and up to
523 at the 99th, its deviation 25 to 93 ms. The fix: the swap chain presents on a high-priority queue of ours
(`ResizeBuffers1`, the same buffers), each picture sent at its step through fence waits across the queues, two sets
of pictures so the next is made while the last shows. After: 58 to 61 shown a second of as many, none lost, the gap
19.3 ms in the middle, 25.8 at the 90th, 26.0 at the 99th, deviation 4.7 to 6.9 ms; the title at 29.6 to 30.1 frames
a second (27 before). One device removal (0x887A002B, access denied) on the way, when a frame without frame
generation was written on the graphics queue while the buffers presented on ours: such frames now go through ours.
`GELLHORN_FG_QUEUE=0` keeps the old path. Not tried: NVIDIA and Intel cards, DLSS frame generation, MVFG, 3x and up,
exclusive fullscreen, F11 while playing.

**Gate for 0.10.0** (frame generation off, as the profiles start), then one boot with FSR 2x and the measurement on.
Prediction: the gate as the last one (profile City1 about 30.5, no error lines); with frame generation about 59
pictures shown a second, the title near 30, no device removed.

Result (0 errors in each): world in 62 to 70 s; profile City1 30.9 fps, own detail 28.2, house 31.2, cell 31.3. With
FSR 2x and the measurement on: the title at 29.2, 56.8 pictures shown a second of 56.8 presented, none lost, 19.3 ms
apart in the middle, 19.5 at the 99th, deviation 2.8 ms. The cell ran 33.9 in 0.9.0 and 37.6 in the gate before
frame generation's queue came in; with frame generation off that queue is not used, so the cell runs once more.
Prediction: 33 or more.

Result: 31.0. Twice 31 against 33.9 and 37.6. Arms next: frame generation's queue switched off by its variable
(`GELLHORN_FG_QUEUE=0`); if the cell comes back to 33 or more, its code costs with frame generation off.

Result: 31.1, so not the queue. The one other change since the 37.6 gate is the saved frames: read after the panel,
those asked for whole. Arm: no saved frames at all (`LARP_CAPTURE` unset). Prediction: back to 33 or more if they cost.

Result: 31.1 with no saved frames either. Arm: 0.9.0's own engine (its release build) in the cell now, the same day
and settings. Prediction: 31 too if the cell moved for a reason outside the engine; 34 if 0.10.0's engine lost it.

Result: 35.0 on 0.9.0's engine, but not in the same scene. Its pictures show the bathroom the cell save has always
loaded into (0.9.0's gate: 4,022 draws a frame, 33.9 fps; the UI gate: 2,867, 37.6); every 0.10.0 boot of the cell
save (four) shows the living room and its TV, the very view of the House1 save, at 4,788 to 4,877 draws, 31.0 to 31.3.
In that view 0.10.0 runs as 0.9.0 does (House1: 31.2 against 30.8). So no cost of the engine is seen; why the cell
save now wakes in the living room is not known yet (the saves are copied anew each boot, the same files, and the one
start key is pressed at the same moment). Until it is, the cell's number is the living room's.

### Frame generation's generation on a compute queue of ours (prediction)

With FSR 2x the title ran 28.0 to 29.2 frames a second (35.5 to 34.2 ms) against 30.9 without it: frame
generation costs the card 2 to 3 ms a frame, all on the graphics queue, between the title's frame and its next. Built
(`GELLHORN_FG_ASYNC`, on unless 0; the stepper's arm 8 is the old way): the frame is copied in and FSR's preparation
runs on the graphics queue as before; FSR's generation (its optical flow and interpolation, all compute work) runs on a
compute queue of ours beside the title's next frame, as AMD's own swap chain runs it with `allowAsyncWorkloads`; the
pictures go back to rest on the queue they are shown on. City1, FSR 2x, the pacing measurement on, arms 0 and 8 of
15 s in one boot. Prediction: arm 0 1.0 to 2.0 ms a frame shorter than arm 8 in the middle (about 30 against 28.5
frames a second), pictures shown twice the title's frames with none lost, the gap between shown pictures at the 99th
percentile no worse than 2 ms over arm 8's; no device removed, no error line. Stop line: under 0.5 ms, set aside.

Result (larp-20261209-185714, gpc-20261209-185714): arm 0 33.84 ms in the middle, 90th 50.20; arm 8 34.33, 90th
35.67. The shown pictures' gaps in arm 0: 34 to 46 ms at the 95th percentile, 48 at the 99th (arm 8: 19 and 19.6).
The card makes a frame's first generated picture about 36 ms after the title's present in both arms (the card runs a
frame behind), and the list that put the pictures back to rest went on the queue they are shown on at the present,
waiting there for the generation: the frame before's last picture, sent there later at its step, stood behind it. That
list now goes on that queue only at a set's first show, or before it is written again. Same boot again. Prediction:
arm 0 0.5 to 1.5 ms shorter than arm 8 in the middle, its 90th and its pictures' 95th and 99th percentiles as arm 8's.

Result (larp-20261209-190621): arm 0 34.31 ms in the middle, 90th 36.54; arm 8 34.53, 90th 36.63; the pictures' gaps
as arm 8's (19 ms at the 95th percentile, 19.2 to 24 at the 99th), the generated picture made 37 ms after the present
in both. 0.22 ms: under the stop line. The card is full: the generation beside the next frame takes the units the next
frame would have used. Set aside, the code removed. Frame generation's 2 to 3 ms come back only by less work on the
card.

### What the card's own timestamps cost (prediction)

Every test boot since phase 0 runs with `LARP_CARD_TIMES` (`gellhorn\run-pc.ps1`): a timestamp at each list's start
and wherever the draws change pipeline, about 1,450 kinds a frame, each written when the work before it has drained.
Players run without it. City1, FSR 2x and the pacing measurement as the 0.10.0 gate's boot (the title at 29.2, 34.2 ms
in the middle), with the timestamps off. Prediction: the title 1 to 3 ms a frame shorter (31.5 to 33 ms), pictures
shown twice the title's frames, none lost. If so, every number since phase 0 is the instrumented build's, and the
gate's numbers are said apart from the players'.

Result (larp-20261209-191149): the title 33.2 ms in the middle (30.1 frames a second, 30.5 on average) against 34.2
with the timestamps; 58.1 to 60.2 pictures shown a second, none lost, 18.5 ms between them at the 95th percentile and
19.3 at the 99th; 9 frames over 50 ms in two minutes. The timestamps cost about 1 ms a frame. With frame generation a
player's City1 at the RX 7600's profile (1080p, render 1280x720) shows 58 to 60 pictures a second. From here the test
boots run without the timestamps unless a boot is about the card's time (`run-pc.ps1 -CardTimes`); numbers before
this are the instrumented build's, about 1 ms a frame slow.

### The render size against the card's time (prediction)

The card holds the frame now, so a smaller render size under FSR should give it back, which is what dynamic
resolution (phase 1, item 2) would use to hold the lock. The same boot as above at FSR's performance mode (render
960x540 at 1080p, a 0.56 share of the pixels). Prediction: if most of the card's work goes with the pixels, the title
from 33.2 ms to 27 to 29; if under 1.5 ms shorter, the render size is not the lever and dynamic resolution is set aside.

Result (larp-20261209-191623, render 960x544): the title 29.9 ms in the middle (33.4 frames a second, 33.5 on
average), 63 to 66 pictures shown a second, 17.4 ms between them at the 95th percentile, 18 at the 99th; no error line.
3.3 ms shorter for 44 % fewer pixels: about a quarter of the card's frame goes with the pixels. The render size is a
lever for the lock.

### Sixty locked with frame generation at 1440p (prediction)

The goal's own case: the owner's screen (2560x1440), the RX 7600's profile (FSR performance: render 1280x720),
frame generation 2x, the title capped at 30 (`LARP_FRAME_RATE=30`, its own frame interval), so that every title frame
gives two pictures 16.7 ms apart. At 1080p the same render size ran 33.2 ms uncapped with frame generation; at 1440p
FSR and the generation have 1.8 times the pixels. Prediction: the title holds 30 most of the time but not all (about
34 ms uncapped), so 55 to 59 pictures shown a second and 90 to 97 % of the gaps within 2 ms of 16.7. Locked (99 %
within 2 ms) would mean the profile already meets the goal at 1440p.

Result (larp-20261209-192148 was the same at 1080p, the file's resolution not read: 60.0 pictures shown a second,
17.1 to 17.3 ms apart in the middle, 20 to 21 at the 95th percentile on the 155 Hz screen, the title holding its 30).
At 1440p (`LARP_RESOLUTION=2560x1440`, larp-20261209-192621): the title 34.6 ms in the middle (28.9 frames a second),
55 to 58 pictures shown a second, none lost, 17.4 to 18.1 ms apart in the middle, 19 to 20 at the 95th. The 1080p
case holds the goal; the owner's 1440p is 1.5 to 2 ms of the card's frame short of it.

### The title's settings by their cost on the card (prediction)

An instrument: `GELLHORN_SWEEP=<key>=<value>;...` gives the stepper's arm 10 + k the k-th key's value live, through
the settings manager as the menu does, writing nothing; every other arm has the file's. At 1440p, FSR performance,
frame generation 2x, uncapped, arms of 10 s with the file's own between each: the RX 7600 profile against each of
rt_directional_shadows low, rt_local_shadows low, volumetrics_quality low, lighting_quality low, bvh_quality low,
ssro_sample_count 1, directional_screen_space_shadow_quality 0, shadow_grass_shadows low, water_quality low,
tree_quality low, timecycle_quality low, shadow_long_shadows off. Prediction: one or two of them give back 1 ms or more
of the title's frame (the ray-traced shadows or the volumetrics most likely), the rest under 0.5 ms; whichever gives
1 ms with no change seen in the pictures goes into the profile.

Result (larp-20261209-193525, eight arms only: the stepper held eight then, now thirty-two): the title's own values
already have rt_directional_shadows, rt_local_shadows and bvh_quality low, so those arms changed nothing (34.72 and
34.80 ms against 34.75). volumetrics_quality low 34.88 ms and lighting_quality low 34.85: no gain to be seen.

Second sweep (prediction): the render scale live, as the menu changes it (the layer asks the title's frame reset):
upscaler_mode balanced (0.58) and ultra performance (0.333) against performance (0.5), and four of the title's
values that differ from low: ssro_sample_count 1 (2), rt_dynamic_shadows off, water_reflection_ssr off,
alpha_transmission low (high). Prediction: balanced 1.5 to 2 ms longer, ultra performance 2.5 to 3.5 ms shorter;
each change of the scale holds one or two frames over 100 ms (the reset makes the render-size targets again); the
four values under 0.5 ms each. If a reset costs under 100 ms, a governor that steps the scale every few seconds is
the route; if more, the scale has to change without the reset.

Result (larp-20261209-194800): the first live change of the scale (balanced) took the shown rate from 60 to 9.6 and it
never came back: 9 frames a second for the rest of the run, 41 ERRORs from the regions. The card's memory in use went
from 2.4 GB to 6.0, then 8.0 to 9.6 GB against a budget of 7.2 GB and stayed over it: the frame reset the layer asks
for keeps the old render size's memory. The four other values were not measured; the run was lost. So the upscaler
and its mode now change at the next start (`Opt::when`), with the menu saying why, until the reset gives its memory
back; the governor waits for that.

### F10 and F9 in the game, as a player sees them (prediction)

Until now the menu showed Port Gellhorn's look only when its file (`menu_style.ini`) said `style = new`; with no file,
every player's case, F10 opened larp's classic panel. The pictures of 0.10.0's notes came from a test that paints the
look alone, never from the game. Now the look is the menu unless the file says `classic`. A test's hook
(`GELLHORN_SHOW_UI=<seconds>`) opens the menu as F10 does and gives way to F9's medium panel 15 s later; pictures of the
whole screen while it runs. Prediction: the menu in Port Gellhorn's look over the city, then the medium panel.

Result: both as predicted, but hard to read over the bright city. Measured on the screen pictures against one without
them: the menu's ground let about a fifth of the game through (0.71 to 0.87 opaque), so its small muted text came to
3.75:1 at worst against what was behind it; F9's card was 75 % opaque (0.53 to 0.97 measured), its muted text 3.0:1
at worst, its labels 8 to 9.5 px at 1080p, and its memory lines in an engine's words ("alias pool, shared", "fed
graphics heap"). Changed: the menu's ground whole by default (the one other choice lets a tenth through), F9's card
92 % opaque, its labels 11 px and its figures a step larger, three memory lines in plain words ("world textures",
"frame textures", "driver and others", "the rest") and no "copied" figure, a meter of ours, not a player's. Again
(larp-20261209-203140, 0 ERRORs): over a scene of #cdb28e the menu shows #171035, nothing of the game; F9's card
0.95 to 1.0 over the bright points. The muted text now 6.8:1 at worst in the menu and 6.4:1 in F9 (4.5:1 needed).

### The game's window as a player starts it (prediction)

The game's window had no icon of its own: the title registers its class with none. Now the thread that names the
window gives it Port Gellhorn's mark (the launcher's icon, the toast's sun) for the title bar, the taskbar and Alt+Tab.
The boot takes the player's path for what F10 shows: upscaler, its mode and frame generation in `settings.ini` as the
launcher writes them (fsr, performance, 2x), none fixed by a variable, the keyboard's glyphs (`LARP_CONTROLS=mnk`).
Prediction: the mark at the window's top left within a second of the first frame; F10's upscaler rows bright and
changeable, with their names in the PC's language, keys instead of a gamepad's buttons; no ERRORs.

Result (larp-20261209-210043, again larp-20261209-211658 after the fix below, 0 ERRORs each): the mark at the window's
top left, as predicted. The title rendered 960x544 into 1920x1080, 30 frames a second, 60 shown with FSR 2x. The
upscaler rows were bright and marked for the next start, but the upscaler read "fsr": the menu named only the test's
stand-in values ("AMD FSR"), never the file's. It now names products by their own names (AMD FSR, NVIDIA DLSS,
DittoSR), and the second run shows "AMD FSR". The buttons at the menu's foot stayed a pad's: the test's start press
comes from a pad, and the menu shows the last device's; a key press switches it to keys (read in the code, not seen).

### Doubled pictures with frame generation (prediction)

The owner sees doubled edges with frame generation while playing, strongest at the bottom and the screen's edges,
not in cutscenes, as in every port with it. Two causes fit before any test: inputs that do not match the picture
(motion vectors of another size or scale than the frame, or another frame's), or the presents: every picture goes to
the screen at interval 0 with tearing allowed, so on a screen whose refresh is not variable a generated picture and
the title's tear into each other, a band of the screen showing a picture half a frame apart. This boot reads the
inputs as the generation gets them (the first frame's line at debug), on the player's path in City1.
Prediction: render 960x544, motion vectors 960x544 with a scale of about 960 and 544 (pixels from the texture's
units), the picture 1920x1080, no plane over it. If the vectors' size or scale disagree with the render size, they are
the cause; if they agree, the presents are.

First boot (larp-20261209-233830): the line came out at no level a release build shows; it is now info, and AMD's
own pages settle the rest. FSR frame generation 3.1.6 "has been designed for an input framerate of at least 60
FPS"; below it "generated frames may result in visual artifacts severe enough to negatively impact the user
experience" (FSR SDK, frame interpolation swap chain). Its 4.0 for 30 needs a Radeon RX 9000. And without v-sync
"noticeable tearing artifacts", "even with VRR enabled". larp presents every picture at once with tearing allowed;
with frame generation on, its presents now wait for a refresh (`host::present_args`).
Prediction for the second boot (`GELLHORN_PACING=1`, the player's path, City1): the inputs line shows the sizes
above; about 60 pictures shown a second as before (none lost to the wait), the steps between them whole refreshes
of the test screen; no ERRORs.

Result (larp-20261209-234639, 0 ERRORs): inputs as predicted, so they are not the cause: render and motion vectors
960x544 (the title's vectors are in pixels, scale 1), depth inverted with the planes swapped (10000, 0.15), field of
view 37.8 degrees, the picture 1920x1080 with one plane over it, the interface, which frame generation never moves
(it is copied apart and laid over each picture). With the wait: 60.0 pictures shown a second, none lost, each 2 or
3 refreshes of the 155 Hz test screen (13.0 ms into a generated picture, 19.3 into the title's), as AMD describes
for v-sync below half the refresh. On this screen the window is composed by Windows, so its pictures never tore:
0.10.0's boots there show the same whole refreshes. Tearing comes where the picture goes to the screen directly,
the whole screen (Alt+Enter, the launcher's Full screen).
Prediction for a boot at the whole screen (`LARP_DISPLAY_MODE=borderless`): the same 60 a second, none lost, no ERRORs.

Result (larp-20261209-235134, 0 ERRORs): 60.0 shown a second at the whole screen, 0 to 0.4 never shown.

The owner's two pictures while driving (FG on, 25 and 26 a second) show what the doubling is: a band along the
bottom, about 70 of 1080 rows, the road repeated under a straight line across the whole width, and a sign half seen
at the left edge. Driving ahead, the road near the camera moves down and out of the picture: at the generated
picture's time, the bottom rows hold road the title's newer picture no longer has (it went past the edge), only the
older one. FSR's generation finds no motion there and fills the gap from its neighbours. The band is as tall as half
a frame's motion at the bottom, so it grows as the frame rate falls. The PS5 port's generator, ported into larp as
MVFG, names the same thing ("a line and a box along the bottom and right") and takes such texels from the picture
that has them. A pass of that shader now does it after FSR's generation (`mvfg::border`): where the texel at the
generated time has left the newer picture, the older one's moved half a step; where it was not in the older one yet,
the newer one's. Elsewhere FSR's picture stays.
Prediction for a boot on the player's path in City1 (standing, little moves): the pass compiles and runs (its line
once), 60 shown a second as before, no ERRORs; nothing to see standing still. The band itself is for the owner's
driving.

The owner drove the build instead (gellhorn-20261210-001008, the launcher's own settings: High, FSR at 1472x832 for
1920x1080, 2x): the pass compiled and ran ("edges mended ... first time"), 0 ERRORs, 35 to 48 shown a second; the band
still showed (a picture at 19 a second). Card memory in the same run: up to 7,692 MB of a budget of 7,238 MB, and
1,478 MB of the PC's memory in the card's use: High's full texture detail does not fit 8 GB.
A second build painted the generated pictures with the title's motion (LARP_FG_LOOK=1: red across, green up or down,
blue where mended). The owner's three pictures while driving: the motion is there up to every edge (no empty rows),
and the part mended is a band about 60 rows high along the bottom and 30 to 50 columns at each side, where the band
showed. So the place was right and the content wrong: it was moved by the motion of the texel at p in the newer
picture, while the texel there at the generated time is one that has since gone past the edge, nearer the camera and
faster (the road's speed on screen grows with the square of its height under the horizon: a quarter more 30 rows
further down). And the part ended in a line 4 pixels wide.
Now the texel's place in the newer picture is found along that picture's own motion (four steps), carried on past the
edge along its slope there; and the mended part fades in from 8 pixels inside the edge to 8 past it.
Prediction for the owner's drive: no straight line along the bottom, no repeated road or sign at the edges; 35 to 48
shown a second as before; 0 ERRORs.

### Settings suggested from the world's own measure (prediction)

The owner's word of 2026-12-10: F10 suggests settings, from High with FSR at its sharpest ("ultra quality") and
frame generation 2x, as the owner plays on an RX 7600. Suggested from what the world measures, not from a table: the
host's frame lines with a thousand draws or more (the world; loading screens draw fewer) give the title's frames a
second on average and the most of the card's own memory in use against its budget. Changes: FSR where no upscaler
runs, FSR at ultra quality, frame generation 2x where it is off, textures a level further down while the card's
memory went past its budget (the owner's High run: 7,692 of 7,238 MB), and the cap at 30, 40 or 60 by the rate the
PC holds (55 and 38 a second the steps). The toast says once a run, after the pipelines' toast, to press F10; the
first F10 asks; the answer is kept in the menu file. F10's restart (R, R3 on a pad) under the launcher: the game
leaves with code 82 and the launcher starts it again.

**Gate for 0.10.2** (FSR generation's edges, its presents on the vertical blank, F10's restart and suggestions).
Prediction: frame rates as 0.10.1 within the spread (profile City1 about 30.5 fps), no error lines; the boots open no
menu, so the prompt and the restart are for the owner's hands and the menu pictures.

Result (gate, 0 errors in each): profile City1 32.3 fps (0.10.1: 31.8), own detail 28.1 (29.2), house 32.5 (32.4),
cell 35.1 (32.4); world in 116 s for the first boot (the others 64 to 83 s). Within the spread between boots but for
the cell, which has moved between 31 and 37.6 before.

### The title's list calls only written down (prediction)

The owner's word of 2026-12-10: no more small cuts in someone else's translation; the game should run as a native PC
version would. Our own map says where that is: of the processor's path, larp's translation of each list call is
48.9 % (about 17 ms of 34.6, `State::bind` and `execute_indirect`'s preparation), the title's own code 22.1 %, the
driver 13.5 % (gpc-20261209-014544). A native renderer records a call in a few instructions; on the console a call
writes a few words into the list's memory and the card reads them when the list runs. A survey of the other ports
(C:\vt-pr\notes, private) found the same done for larp: PR #2837 on our exact base and its continuation #3863
(JonasGMorsch), where the title's list calls only write their arguments into a stream of words and eight threads of
ours translate the streams in order, beginning while the title still records; a submission waits only for its own
lists. Its measure on the nearest processor to ours (a Xeon E5-2696 v3, Haswell, 18 cores, with an RX 6800, 720p):
15.5 to 36.6 frames a second, the 99th percentile 92 to 42 ms. Taken into our engine from those commits (source read,
nothing of theirs run; their lighter heap feed left out, ours has queues per thread), with #3863's fixes: a lock per
persistent global table while the title rewrites it, upload blocks never null, the streams' pool at 8 MiB. On by
`LARP_DEFER_LISTS=1`; `auto` tries both ways while the game runs.
Prediction for one boot of the profile in City1, 180 s (against this gate's profile boot, the same evening): the title's
recording threads fall from about 30 ms of running a frame to under 15; the frame from about 32.8 ms (30.5 fps) to 24
to 28 ms (36 to 41 fps), where the card's own work (about 24 ms) takes over as the limit; no error lines. If the frame
moves less than 2 ms, the translating threads are the new limit (eight threads against the title's eight), and their
count or placement on the processor is the next cut.

Two of the survey's memory items for 8 GB cards come in the same build. AMD's driver gives each committed buffer at
least 256 KiB, so the 64 KiB host copies of title memory took four times their size (about 1 GB on an 8 GB card);
larp's ea37180b (#3169) places copies of up to 192 KiB four to a 256 KiB heap on AMD cards under 10 GB (measured
there: an RX 6600 XT 8 GB, 407 MB less card memory, the 99th percentile 67 to 53 ms). And the alias pool's heap, the
title's render targets and depth buffers, gets their residency priority (#4650: an 8 GB card while driving fell to
7.7 frames a second without it, 18 to 20 with it). So the boot runs two arms, `LARP_DEFER_LISTS=0` and `1`.
Prediction for arm 0 against the gate's profile boot: card memory in use 300 to 900 MB lower, the frame the same or
up to 1 ms shorter (the profile was near its budget); arm 1 as above.

Result, arm 0 (larp-20261210-092716, 0 errors): card memory in use 6,308 MB against the gate's 6,702 (−394 MB, the
packed copies' line in the log); the middle frame 32.0 ms (31.3 fps), but the release's signing step compiled the
launcher's tests during this boot (my mistake: it ran outside the lock), and its second half fell to 9 to 12 frames
a second, so its frame is not a measure; it is run again. Arm 1 (larp-20261210-093205) never reached the world: about
50 s in, right after ray tracing's start lines, the title stopped at 11 draws a frame (the presenter alone) for 17
minutes, the process holding 8,184 MB against arm 0's 5,598 at that point. Killed by hand.

Next boot, a diagnosis: `LARP_DEFER_LISTS=1` with every thread's stack printed at 90 s (`LARP_STACKS`), the run
ended at 120 s. Prediction: the title's submitting thread waits at a submission for lists no thread of ours can
finish, because a translating thread waits on something one of our own hooks holds (the fed heap's per-thread
queues, the phase-order hook on the title's lock, or frame generation's `submitted_as`), or the reverse.

Result (larp-20261210-095411): this time the world came, after 67 s, 0 errors, and the stacks did not print before
the run's end. In the world: 31.3 to 32.2 frames a second, middle 31.2 ms (32.1 fps), the same as without the
deferral (arm 0's clean first half, 31.0 to 32.2; the gate's 32.3). Card memory 6,316 MB (the packed copies). So on
this PC, at 1920x1080 with AMD FSR at quality, the recording threads are not the frame's limit any more: larp counts
the card busy 91% of the time. The deferral is dropped (no gain here, and one boot of two hung before the world);
its port is kept outside the tree for a weaker processor later. The packed copies and the pool's residency stay.

### The title's async compute back, its five threads freed by the deferral (prediction)

Read again from 2026-12-09's card times at the profile: with larp's eight recording threads (async compute off,
larp-20261209-114219) the graphics queue ran 32.0 ms a frame, about 4.4 of it between lists, so about 27.6 ms of work;
with the title's own five threads and its async compute (larp-20261209-114939) the graphics queue ran 27.4 ms with 7.8
between lists, about 19.6 ms of work, and the compute queue 3.7 ms beside it. The compute moved off the graphics queue
was 3.7 ms, yet the graphics queue's work fell by about 8: run in line, the compute also cost the graphics work around
it (each turn between drawing and compute drains the card). The card's whole work went from about 27.6 to 23.3 ms; the
frame did not follow only because five threads recording and translating could not keep up (35.6 ms).

The deferral takes the translation off the recording threads, which then only write down words. So the two together:
`LARP_SUBRENDER_WORKERS=5` (the title's five threads, its async compute on) with `LARP_DEFER_LISTS=1`, the profile,
City1, no timestamps. Prediction: the frame 25 to 28 ms (36 to 40 frames a second) against the gate's 31 ms, the card
then the limit at its new 23 to 25 ms of work plus gaps; if the frame stays at or over 31 ms, the five threads still
hold it even writing words, or the deferral's translating threads do. A hang before the world, as in the arm above,
ends the boot at 300 s and is looked for in that log.

Result, five threads with the deferral (larp-20261210-103013, no error lines): the world came, and the frame ran 34.0
ms (29.4 frames a second, 28.5 to 30.1 over the run) against the gate's 31.2, with larp counting the card about 100 %
busy (91 % with eight threads and no async compute). Refuted: on this card the title's async compute beside the
drawing takes the units the drawing would have used, and the whole is about 3 ms longer. The graphics queue's
shorter time in 2026-12-09's boot was the drawing's time stretched less, not less work. Async compute stays off.
The same five threads without the deferral (larp-20261210-103636): 33.9 ms (29.5 frames a second), card 94 % busy,
53 frames over 50 ms; the deferral was not what held it.

Gate for 0.10.3 (packed copies, the alias pool at its targets' residency; nothing else changed in the engine).
Prediction: City1 profile 32 to 33 fps, card memory in use 300 to 500 MB under the 0.10.2 gate's 6,702 MB, own
detail, house and cell as in 0.10.2 within a frame a second; no error lines.

Result (0 errors in each; card memory in use at the run's end against the 0.10.2 gate's same boot):

| Boot | 0.10.2 | 0.10.3 |
|---|---|---|
| City1, profile | 32.3 fps, 6,702 MB, 10 frames over 50 ms | 32.1 fps, **6,125 MB**, 17 |
| City1, the game's own detail | 28.1 fps, 6,785 MB, **168** over 50 ms | **28.9** fps, **6,383 MB**, **18** |
| House1 | 32.5 fps, 6,626 MB, 70 over 50 ms | 32.6 fps, **6,266 MB**, 42 |
| Cell1 | 35.1 fps, 6,670 MB, 114 over 50 ms, 13 over 100 | **37.3** fps, **6,335 MB**, 45, **0** over 100 |

290 to 580 MB less of the card in use; where the card was nearest its budget (the own detail, 93 %), nine in ten of
the frames over 50 ms are gone. Released as 0.10.3.

### Packed half floats, run as single floats (a measure first)

The card holds the frame now (31 ms, larp counting it 91 % busy; neither the deferral nor the title's async compute
moved it), so the next cut is less work on the card for the same picture. The translator turns each of the console's
packed 16-bit float instructions (`v_pk_fma_f16`, `v_pk_mul_f16`, `v_pk_add_f16`, min, max: two half floats in one
register, one instruction on the console's card) into about twenty single-float ones (`emit/lower.rs`, `packed16`:
for each half a shift and a mask per operand, a conversion to f32, the operation, a conversion back, then the two
halves packed again). DXIL has native 16-bit floats (shader model 6.2) and AMD's compiler packs pairs of them into
the same `v_pk_` instructions on an RX 7600. How much it would give depends on how many of the heavy programs'
instructions are packed ones.

The measure: one boot with an empty cache of its own (`LARP_CACHE_DIR`), so every program is translated, and
`LARP_SHADER_SAVE` keeping each program as the title gave it and as translated. Then, without the game, the
heaviest programs of the card's time (pixel 4a399c417a239bc8, 659fe9cae59dbd88, 19acd330dacc8f32, 59b1ba494f18c894
and compute f8425d3c03df62a0, 39f0e9aeb156a61c) are disassembled and their packed instructions counted. Prediction:
the boot reaches the world after 10 to 40 minutes (translation and pipelines made afresh); packed 16-bit float
instructions are 5 to 20 % of the heaviest programs' instructions. Under 3 % in all of them: the change is not
worth every player's translating again, and it is set aside.

Result (larp-20261210-104125, no error lines; the menu after 270 s, the world after 442 s with every program
translated; 18,870 programs saved). The packed instructions alone are a small share, but every instruction that
writes a half is not:

| Program | Card time | Vector ALU (console) | Writing a half: scalar + packed halves | Translated DXIL | Narrowings in it |
| --- | --- | --- | --- | --- | --- |
| pixel 4a399c417a239bc8 | 0.87 ms | 271 | 67 + 12 | 4,960 | 91 |
| pixel 659fe9cae59dbd88 | 0.67 ms | 475 | 171 + 56 | 12,307 | 233 |
| pixel 19acd330dacc8f32 | 0.63 ms | 3,998 | 60 + 0 | not read | |
| pixel 59b1ba494f18c894 | 0.44 ms | 473 | 166 + 56 | not read | |
| compute f8425d3c03df62a0 | | 389 | 88 + 144 | 11,310 | 208 |
| compute 39f0e9aeb156a61c | | 11,597 | 2 + 0 | 14,624 | 2 |

The translator narrows each f32 result to a half on its bits (`f16_bits`: rounding to nearest even, denormals,
overflow and NaN by integer compares and selects), about 40 instructions each, because D3D's `f32tof16` may round
toward zero. In 659fe9cae59dbd88 that is about 9,300 of its 12,307 instructions: three quarters of the program is
rounding. DXIL's native halves (shader model 6.2, `-enable-16bit-types`) have `fptrunc`, which rounds to nearest
even by definition: one conversion. Toward zero (`v_cvt_pkrtz_f16_f32`, the title's packed exports) is the same
conversion stepped back by one where it went past the value, about 8 instructions.

Built: `LARP_NATIVE_F16` (on by default where the device answers `D3D12_OPTIONS4.Native16BitShaderOpsSupported`;
`0` turns it off), the module's flags, feature bits and data layout as DXC writes them for 16-bit types, and the
choice in the translation cache's key. First check offline, no game: `larp translate --validate --pipelines` over
the 18,870 saved programs, off and on, counting IR instructions, validator results and pipelines the driver made.
Prediction: on, 25 to 45 % fewer IR instructions over all programs, every program that validated off validates
on, the same number of pipelines. Then one boot at the profile, City1 (a cold cache for the new key): the frame
2 to 6 ms shorter than the 0.10.3 gate's 31.1 ms (32.1 fps; card 91 % busy). Under 1 ms: the halves were not where the card's
time goes, and it ships only if the picture is the same.

First offline result, the four heaviest programs alone (`larp translate --validate --pipelines`, DXIL counted with
`dxc -dumpbin`): all four validate and the AMD driver makes all four pipelines, off and on.

| Program | DXIL instructions off | on |
| --- | --- | --- |
| pixel 4a399c417a239bc8 | 4,963 | 1,325 |
| pixel 659fe9cae59dbd88 | 12,343 | 3,027 |
| pixel 19acd330dacc8f32 | 16,340 | 15,693 |
| compute f8425d3c03df62a0 | 11,273 | 2,953 |

(19acd330dacc8f32's own weight is elsewhere: 761 `v_mul_legacy_f32`, each a product, two compares, an or and a
select, since DXIL has no product where zero wins.)

A second level built beside it: `LARP_NATIVE_F16=2` (the default) also computes the halves' sums, differences,
products and multiply-adds as halves (scalar and packed; the maximum, minimum and median keep the f32 path, whose
order of -0 and +0 DXIL's FMax and FMin do not give; MODE rounding toward zero keeps it too). Level 1 is the
narrowing alone. The DXIL barely changes in count at level 2 (4,963 / 12,343 / 11,273 at 0; 1,325 / 3,027 / 2,953
at 1; 1,339 / 3,023 / 2,889 at 2): each half operation loses its two widenings and its narrowing, and the driver
can use the card's 16-bit instructions on the halves where they lie. All four validate and make pipelines at each
level. The whole saved set at level 2 is checked the same way before the boots, which compare levels 2 and 0 from a
cold cache each (the key changed for both).

The whole set at level 2 (eight processes, 61 minutes, the pipelines being most of it): 18,870 programs, 18,863
emitted (7 not, of two kinds the translator already refused), and the AMD driver made a pipeline of every one
emitted. The validator's 116 complaints are all of kinds that are not about halves (mesh output size over 32,768,
signatures not matching the module's); over the first two of the sixteen folders, level 0 gives the same 15
complaints, program for program.

Result, City1 at the profile (no error lines in any; the same evening; 180 s in the world each):

| Boot | Level | Menu after | Frame (middle) | fps (middle / average) | Card busy | Over 50 ms |
| --- | --- | --- | --- | --- | --- | --- |
| larp-20261210-124539 | 2, cold | 1,540 s | 27.4 ms | 36.5 / 35.9 | 97 % | 12 |
| larp-20261210-131542 | 2, warm | 46 s | 26.7 ms | 37.5 / 36.6 | 93 % | 15 |
| larp-20261210-132043 | 0 | 278 s | 31.2 ms | 32.1 / 32.0 | 100 % | 9 |

4.5 ms less a frame, 17 % more frames, at the top of the prediction's 2 to 6 ms. The pictures of the last minute
(frame-10059 against frame-23870) show the same light, shadows and colours; only the passing traffic differs.

The price is one slow first start: the translations of every program with halves are new, so is the DXIL the
driver compiles, and its cache has none of it. With this PC's list of 88,210 pipelines from earlier runs, the menu
came after 1,540 s, beside the 11 minutes of a first try stopped early (about 2,000 made, kept). Level 0 needs no
new compile (its DXIL is as before; only the translation cache's key changed), so its first start was 278 s.

The release gate at level 2 (no error lines in any):

| Place | 0.10.3's gate | Level 2 |
| --- | --- | --- |
| City, profile (133155) | 32.1 fps | 36.0 fps (27.8 ms), 11 frames over 50 ms |
| City, the game's own detail, 5 minutes (133643) | 28.9 fps, 18 over 50 ms | 30.0 fps (33.3 ms), 46 over 50 ms, 2 over 100 |
| House (134339) | 32.6 fps | 33.6 fps (29.8 ms), 74 over 50 ms, none over 100 |
| Prologue's cell (134732) | 37.3 fps | 35.8 fps (27.9 ms), 51 over 50 ms, 2 over 100 |

The cell lower and more long frames than 0.10.3's gate of the morning. Prediction for the same evening's A/B
(Cell1 and House1 at level 0, then Cell1 at level 2, 120 s each): level 0 is 2 to 5 ms slower in both; if the
cell at level 0 is as fast as at level 2, the cell's number is the evening's spread, not the halves, and the long
frames are counted against level 0's own.

| Boot | Place, level | Frame (middle) | fps | Over 50 / 100 ms | Card busy |
| --- | --- | --- | --- | --- | --- |
| larp-20261210-135232 | Cell, 0 | 25.9 ms | 38.6 | 47 / 2 | 92 % |
| larp-20261210-135632 | House, 0 | 30.9 ms | 32.4 | 50 / 0 | 99 % |
| larp-20261210-140021 | Cell, 2 | 29.8 ms | 33.6 | 84 / 3 | 96 % |
| larp-20261210-140406 | House, 2 | 29.4 ms | 34.0 | 39 / 0 | 98 % |

Wrong for the cell: level 2 is 2 to 4 ms slower there (27.9 and 29.8 ms against 25.9, and 0.10.3's 26.8 of the
morning), while the house gains 1.5 ms and the city 4.5. Something the cell draws got slower. Next: the card's time
by program (`LARP_CARD_TIMES`) in the cell at level 0 and level 2. Prediction: one to a few programs carry the 2 to
4 ms, programs with packed or scalar half arithmetic (level 2's part), not the narrowing alone.

Wrong again, the other way: with the card's times on, level 0 ran the cell at 32.2 ms (larp-20261210-140849) and
level 2 at 27.3 ms (141238). Of the programs in both runs' heaviest forty, none is slower at level 2 by more than
0.15 ms a frame; the heavy ones are faster (a pixel program 1.26 to 1.01 ms, a compute one 0.87 to 0.57). The card's
graphics queue held 29.5 to 30.1 ms a frame in every 150-frame window at level 0, and at level 2 24.5 ms, falling to
18.6 in the last two windows: the cell's own scene moves under the boots, by more than the halves' difference. Over
five cell boots, level 0 25.9 and 32.2 ms, level 2 27.9, 29.8 and 27.3. The cell is no place for an A/B of a few ms;
the city's spot is (level 0 31.2 ms both in the morning and the evening, level 2 26.7 and 27.8).

Long frames, the game's own detail in the city, 5 minutes, the same evening (prediction: level 2 has no more frames
over 50 ms than level 0; the morning's 18 against 46 was two boots apart):

| Boot | Level | Frame (middle) | fps (middle / average) | Over 50 / 100 ms | Card busy |
| --- | --- | --- | --- | --- | --- |
| larp-20261210-141714 | 0 | 34.2 ms | 29.2 / 29.2 | 116 / 2 | 98 % |
| larp-20261210-142413 | 2 | 33.6 ms | 29.8 / 29.3 | 123 / 2 | 94 % |

Held: the long frames are the evening's, at both levels (the morning's 0.10.3 had 18). At the game's own detail the
processor's path is the limit, so the halves give 0.6 ms there; on the RX 7600's profile, where the card is the
limit, 4.5. Released as 0.11.0 at level 2. The cost is one long first start for every player (the driver compiles
the new DXIL), said in the notes. Next on the card: `v_mul_legacy_f32` (fmul, two compares, an or and a select
each; 761 in one heavy program) and the -0 ordering of min and max (about 8 instructions each), both in the same
batch of translator changes, to spend one more first start on.

### Where the card's 27 ms go after 0.11.0 (a measure first)

The card's time by what ran (`LARP_CARD_TIMES`, about 1 ms a frame of its own), City1 at the RX 7600's profile,
level 2, 180 s in the world. Prediction: the card's graphics queue holds 24 to 26 ms a frame; 3 to 5 ms of it is
time between lists, the card waiting for the processor's submissions or for the copy queue; the heaviest programs
are the compute f8425d3c03df62a0 and 39f0e9aeb156a61c and the lighting pixel programs, none over 1.5 ms. Whichever
is larger, the waits or one program family, is the next target.

Result (larp-20261210-144528, 28.6 ms with the times on, 35.0 fps): the graphics queue 24.5 to 25.3 ms a frame in
1,425 to 1,461 kinds; 3.9 ms of it between lists, of which 1.7 ms a submission held behind its wait for the copy
queue, 1.1 ms between the lists of one submission, 1.0 ms after the layer's copies back, 0.8 ms with the next
submission not yet sent. The heaviest program is compute 39f0e9aeb156a61c at 0.66 ms, then FSR (0.60), compute
8bbcbda6008eaa37 (0.55) and the ray-tracing structure builds (0.53); the card's work is spread over some 1,400 kinds.
So the copy queue's wait is the largest single part. Its batches: 9.9 a frame of 2.1 MB, 457 microseconds on average
from the handing over to the fence reaching it, 6 GB a second: the bytes' trip over PCIe 3.0 x8, which is why the
uploads on the graphics queue cost more there (section 13). The bytes are the fed heap's (15.7 MB a frame in 128
copies), taken objects' (4.4) and buffer objects' (0.6). Of the fed heap's, only ranges of 1 MB and more are compared
with what went up before (`LARP_HEAP_DEDUP`, 13.8 MB announced, 1.5 sent); the threads' blocks go up whole.

`LARP_HEAP_PAGE_DEDUP=2` (new): each block goes up as the pieces of its 4 KiB pages of the card buffer that differ
from what a block last sent there, by a 64-bit hash of each piece kept per page; a copy of the feed's own forgets the
pages it writes before the blocks of its send. Prediction, City1 at the profile, 180 s, level 2, 0, 2: the blocks'
changed pages are under half their bytes, the copy queue's bytes a frame fall by 5 MB or more, and the frame is 0.5
to 1.5 ms shorter at level 2; no picture differs.

| Boot | Level | Frame (middle) | fps | Over 50 ms | Card busy |
| --- | --- | --- | --- | --- | --- |
| larp-20261210-150508 | 2 | 27.5 ms | 36.4 | 11 | 99 % |
| larp-20261210-151409 | 0 | 26.5 ms | 37.7 | 13 | 95 % |
| larp-20261210-151851 | 2 | 28.2 ms | 35.5 | 9 | 98 % |

Half right: of 14.6 MB a frame in the blocks, 7.7 MB are changed pages (53 %), so 6.9 MB a frame less go over
PCIe, in 171 copies instead of 128. But the frame is 1 to 1.7 ms longer. Either the copies' count costs the copy
queue more than the bytes saved, or the compare's own time (each block read into memory of ours, hashed, the changed
pieces copied again: about 2 ms of the sending thread's a frame) holds the submissions. Prediction for one boot with
the card's times at level 2: the wait behind the copy queue is under 1.0 ms (1.7 at level 0), and the time with the
next submission not yet sent grows by about as much; then the compare goes off the sending thread or is dropped.

larp-20261210-152437 (level 2, the times on), against 144528 (level 0): the wait behind the copy queue 1.07 ms (1.73),
the card between lists 2.50 ms (3.90), after the layer's copies back 0.41 (1.04), the next submission not yet sent
0.09 (0.82): the compare does not hold the submissions. The copy worker's batches 1.54 MB (2.12), 392 microseconds
to the fence (457). But the graphics queue held 27.3 to 28.3 ms a frame (24.5 to 25.3), its work 25.2 ms against
21.0, over 6,400 to 6,900 draws a frame against 6,000 to 6,200: another scene at the same spot (traffic and people
come as they come), its heavier programs the mesh ones (ff2afa5e9a460ff0 0.64 ms against 0.27). So the frames above
hold the scene's spread as much as the switch. Four more boots by turns (0, 2, 0, 2), draws a frame counted with each.

Stopped before those: the pictures of every level 2 boot are wrong. 152437's last minute has a blue band across the
screen and dithered, dotted edges over the people and the trees; 151851's the dotted edges. Level 0's (151409) and
0.11.0's are clean. So the card buffer does not hold what a block last sent there: the card writes more of the fed
heap than the title's frame heaps 4 and 5, most likely where the title's processor sets a range to the same bytes
each frame (a counter to zero, a table to its start) and its GPU work then changes it. A whole send puts those bytes
back each time; a compare by what was sent cannot know they changed. The card's extra work in 152437 (its mesh
programs 0.3 to 0.4 ms longer) fits that too. Refuted and taken out; nothing of it is in any release. The fed heap's
bytes stay whole. (Larp's own `LARP_HEAP_DEDUP` of ranges of 1 MB and more rests on the same premise; its pictures
have been right since 0.8.x, so its ranges are not of that kind, but it is the first suspect if a picture breaks.)

### Sixty locked at 1440p after 0.11.0 (prediction)

Before 0.11.0 the owner's screen size was 1.5 to 2 ms of the card's frame short of the goal (larp-20261209-192621:
the title 34.6 ms in the middle with frame generation, 55 to 58 pictures shown a second). 0.11.0 took about 4.5 ms
of the card's frame in the city. The same case: City1, the RX 7600's profile, 2560x1440, FSR performance (render
1280x720), frame generation 2x, the title capped at 30, three minutes, no timestamps. Prediction: 59.5 to 60
pictures shown a second, none lost, 95 % or more of the gaps within 2 ms of 16.7. If so, the goal's first row holds
at the profile on the owner's screen, and the next step is the same at the title's own detail (High); if under 59,
the card's frame at 1440p is measured with the timestamps to see what is still short.

Result (larp-20261210-154124, 0 errors): the title 36.5 ms in the middle (27.4 frames a second), 53.6 to 55.2
pictures shown a second, none lost, 18.3 to 19.1 ms between them in the middle, 19.4 to 20.3 at the 95th; card busy
99 %. Missed, and further from the goal than 0.10.x's 34.6 (another evening, another scene at the spot). Against the
same profile at 1080p with no generation (26.5 ms this afternoon) the owner's screen with generation adds about 10 ms
of the card's frame. Next boot: the same with the timestamps, to see how much of that is the generation, the
upscaler's larger output and the title's passes at the output size.

Result (larp-20261210-154624, the timestamps on, 37.9 ms): the graphics queue 33.2 ms a frame against 24.5 to 25.3
at 1080p with no generation. Of the 8 ms more: FSR's upscaling 1.21 ms (0.60), about 1.5 ms of the title's programs
that run at the output size, and the rest where the queue had work and did not run it: 2.67 ms "a submission sent
and not begun, no wait put on the queue" (0.18 at 1080p) and 2.80 ms after the layer's copies back (1.04). FSR's
frame generation is recorded on the graphics queue at the title's present, in a list with no timestamps, so its
work lands in those two stretches: about 3 to 4 ms a frame, in line with the title's work.

One boot to price the generators (prediction): the same case, the profile with `frame_generation = 2x` in the file,
the stepper's arms of 20 s three times: arm 0 FSR's generation, arm 11 none (`frame_generation=off`), arm 12 the
layer's own from the title's motion vectors (`frame_generator=mvfg`, no optical flow). Prediction: none 32 to 33.5
ms, FSR 36 to 37.5, MVFG 1 to 2 ms under FSR. If MVFG is that much cheaper and its pictures hold, it is the
generator for this card's profile; if FSR costs over 3 ms and MVFG as much, the generation's work is the target.

Result (larp-20261210-160609; the stepper moved only while the trace recorded, so it now reads the clock itself and
runs without a trace): FSR 37.1 ms in the middle (8 lines of 5 s), none 33.1 (12), MVFG 36.8 (9); 49.8 to 55.2 shown
a second with either generator. MVFG is not cheaper: the generation costs about 4 ms of the title's frame at 1440p
whichever makes it. With its list now timed (`layer: frame generation`, larp-20261210-161522): 2.46 ms of the
graphics queue a frame for FSR's (the title's picture copied in, FSR's preparation and generation, the edges
mended), the rest the shows on their own queue. Even run beside the title's work on the compute queue, it would leave
1440p at about 35 ms, short of 30 locked; at 1080p the profile already holds its 30 with generation. Not built now.

### The views every compute program with group barriers makes coherent (prediction)

The translator marks every unordered-access view of a compute program that writes views, reads them and has group
barriers as globally coherent on AMD cards (`LARP_COHERENT_VIEWS`, larp's #1119: mouths tearing in 0aa7934094794dbf,
since a work group runs on a WGP of two CUs with separate vector caches). Coherent, each read of those views skips
the CU's vector cache, also of views the program only reads. One boot with it off, City1, the profile, 180 s, the
timestamps on, against larp-20261210-144528 (the same build's card times, 24.5 to 25.3 ms of graphics queue). The
first start translates again (the switch is in the cache's key; most programs' DXIL is unchanged, so the driver
compiles only the changed ones). Prediction: the graphics queue 0.3 to 1.5 ms shorter, from the compute programs
with group barriers; if 0.5 ms or more, the marking is narrowed to the views a program writes (a translator change,
batched with the next); if under 0.3, the marking stays as it is.

Result (larp-20261210-162710, `LARP_COHERENT_VIEWS=0`, 0 errors): the graphics queue 24.8 to 25.3 ms a frame, 25.04
on average over the last six counts against 24.86 with the marking; the frame 28.7 ms against 28.6. Nothing to take:
the coherent views cost the card nothing measurable here, and they stay.

### Sixty shown at 1440p from the 1080p profile's render size (prediction)

The 1440p boot with frame generation (larp-20261210-154124) rendered at FSR's quality, 1712x960: 1.78 times the
pixels of the profile's 1080p at quality (1280x720), which runs 26.4 ms without frame generation (larp-20261210-164734).
At 1440p with FSR at performance the title renders 1280x720 again, and only the passes at the output's size, FSR's
upscale and the generation grow. One boot: City1, the profile with `resolution = 2560x1440`, `upscaler_mode =
performance`, frame generation 2x, cap 30, 180 s. Prediction: 31 to 33 ms a frame of the title's (26.4, about 2 ms of
output-size passes at 1440p, about 4 of generation), 57 to 60 shown a second, no errors. If it holds, the RX 7600's
1440p profile is FSR at performance with generation: the goal's 60 at 1440p, from the same rendered pixels as its 1080p.

Result (larp-20261210-170340, 0 errors): rendered 1280x720 into 2560x1440, the title's frame 33.3 ms in the middle,
its cap of 30 held (30.0 a second on average), 12 frames over 50 ms in three minutes, none over 100; shown 59.6 to
60.0 a second, 16.8 ms apart in the middle; the card 93 % busy, against 99 % at quality (larp-20261210-154124, 36.5
ms, 53.6 to 55.2 shown). The picture at the minute's end matches quality's at the same place (frame-6954 against
frame-6332 of that boot). The goal's first row, 30 held and 60 shown at 1440p with ray tracing, holds in City1 at
FSR performance. Next: the same in House1 and the cell and over a longer run, then a 1440p choice in the launcher
(it holds the Series S's 1920x1080 for now).

House1 at the same settings (larp-20261210-171037, 0 errors): 33.5 ms in the middle but 28.4 a second on average,
62 frames over 50 ms, one over 100; shown 54.6 to 58.1. The house misses the held 30 where the city keeps it.
Cell1 (larp-20261210-171436, 0 errors): 33.3 ms in the middle, 28.8 on average, 100 frames over 50 ms and 14 over
100, the card 86 % busy (the processor's stalls, as at 1080p); shown 54.2 to 60.3. City1 over ten minutes
(larp-20261210-171832, 0 errors): 33.3 ms in the middle, 29.9 a second on average, 17 frames over 50 ms, none over
100, the card 97 % busy, shown 59.6 to 60.0 in the last half minute. The city holds the goal's first row for ten
minutes; the house and the cell are 1 to 2 ms of the card's frame short, the cell's long frames the processor's.

### The player's picture at 2560x1440 (prediction)

The launcher holds Series S at 1920x1080, though larp sizes the UI memory for 2560x1440 on Series S as well
(`legacy_ui_size`, larp-hle settings.rs) and every 1440p boot above reached the world without an error. The
RX 7600's profile renders at FSR performance: 960x540 into 1920x1080 today, 1280x720 into 2560x1440 on a 1440p
monitor. Two boots of City1, 180 s each, the profile's world detail (scratchpad settings-profile.ini), FSR
performance, no generation, cap 60: one at 1920x1080, one at 2560x1440.

Prediction: 1080p 21 to 24 ms; 1440p 27 to 29 ms, near the gate's 26.4 at 1080p quality (the same 1280x720
rendered) plus FSR's larger output and the passes sized from it; no error in either. If 1440p lands under 30 ms,
the launcher takes the main monitor's 2560x1440 by itself from the RX 7600's profile up: a sharper picture on the
monitor it is shown on, for about a fifth of the frame rate.

Result, both 0 errors: 1920x1080 (larp-20261210-173042, 960x544 rendered) 26.6 ms in the middle, 37.6 a second, 8
frames over 50 ms, the card 87 % busy; 2560x1440 (larp-20261210-173536, 1280x720 rendered) 27.6 ms, 36.2 a second,
10 over 50 ms and one over 100 (101 ms), the card 98 % busy. The 1080p half was wrong: at 960x544 the frame is the
processor's (the card idles 13 %), so the 1440p picture costs 1 ms, not a fifth. The launcher now takes 2560x1440 by
itself on Series S where the main monitor has it, from the RX 7600's profile up (0.12.0), and offers both sizes.

### FSR's generation beside the title's next frame (prediction)

At 2560x1440 FSR's generation holds 2.46 ms of the graphics queue a frame, and the house and the cell miss the
held 30 by 1 to 2 ms of the card's frame. By the time it runs, all it reads is ours: the title's picture copied in,
our copies of depth and motion vectors. `GELLHORN_FG_BESIDE` (on unless 0): the graphics queue copies the picture
in and turns the generated picture to be written; a compute queue of ours waits for that and runs FSR's preparation,
its generation and the edges' mend; the queue the pictures are shown on puts them back to rest once made. The
title's next frame meanwhile runs on the graphics queue. Two boots of House1, 180 s each, 2560x1440, FSR
performance, generation 2x, cap 60 (uncapped base), one with it off and one on.

Prediction: on, the title's frame 1.0 to 2.0 ms shorter in the middle than off (2.2 ms leave the graphics queue;
half or more of it fits in the card's idle units), as many pictures shown a second as frames made twice, no error,
and the generated pictures as right as before (the last picture of each boot compared).

Result, House1, both 0 errors: off (larp-20261210-175814) 33.5 ms in the middle, 29.0 a second on average, 104
frames over 50 ms, card busy 99 %, shown 56.1 to 59.3 with 95 % of the gaps under 19.6 ms; on (larp-20261210-180310)
33.1 ms in the middle but 27.9 on average, 1,291 frames over 50 ms, card busy 94 %, shown 53.9 to 57.4 with the
95th percentile of the gaps at 37 to 40 ms. Wrong as built. In both, the first generated picture is made 36 to 37
ms after the title's present: the card runs a whole frame behind, so the generation starts as late either way. The
fall of the card's busy share says the graphics queue waited: at the usual priority the compute queue's lists are
starved by the title's frame, and the next graphics list of ours waits for the last of them. Next: the compute queue
at high priority, one boot, the same case. Prediction: the frames over 50 ms back near 100, the middle 0.5 to 1.5 ms
under off's 33.5.

Result: wrong. High priority (larp-20261210-181005) 32.9 ms in the middle, 28.2 a second on average, 1,434 frames
over 50 ms; off again (larp-20261210-181451) 33.5, 28.3, 141. The host's present times tell why: on, the times
between presents go 8.5 to 65 ms, one to the next changing by 20 to 25 ms in the middle; off, 22 to 67 and 0.7 to 1.0
ms. Short and long frames in turn: the list that put the pictures back to rest went on the queue the pictures are
shown on at the title's present, ahead of the last frame's own picture, still to show; that picture waited behind it
for this frame's generation, and the title's frames with it. Next: the pictures put back to rest in the first list
that shows one of them, which waits for the generation anyway. Prediction: present times as steady as off's (change
from one to the next under 2 ms in the middle), the middle 0.4 to 1.0 ms under off's, frames over 50 ms near off's.

Result: held. On (larp-20261210-182439) 32.8 ms in the middle, 28.9 a second on average, 92 frames over 50 ms, card
busy 96 %, 57.7 to 59.2 pictures shown a second with 95 % of the gaps under 18.6 to 20.3 ms, present times changing by
0.8 to 1.2 ms one to the next; off (larp-20261210-182919) 33.6, 28.8, 89, 99 %, 57.1 to 57.3 shown, 19.3 to 19.6,
0.7 to 1.0. Both 0 errors, the last pictures alike. The generation beside the title's frame takes 0.8 ms off its
middle and gives 1.5 more pictures shown a second; the card's busy share falls by 3 points, room the title's frame
does not yet use. On by default. Check before release, City1 and Cell1 at the same settings, 180 s each.
Prediction: City1 30 held, 60 shown, as at 0.12.0; Cell1's average 28.8 or better and no error in either.

Result: held. City1 (larp-20261210-183435) 33.3 ms in the middle, 30.0 a second on average, 9 frames over 50 ms (12
at 0.12.0), card busy 90 % (93), 60.0 shown a second; Cell1 (larp-20261210-183925) 33.3, 29.3 on average (28.8), 99
over 50 ms and 1 over 100 (100 and 14), 58.3 to 58.9 shown (54.2 to 60.3). 0 errors; the one warning in each is the
swap chain refusing to move back at the window's close, as before. Released as 0.12.1.

The same split was tried a day before at 1920x1080 ("Frame generation's generation on a compute queue of ours"):
0.22 ms in the city, under that try's stop line, and set aside. At 2560x1440 the generation's work grows with the
picture (2.46 ms of the graphics queue against about 1.2), and beside the title's frame it gives back 0.8 ms of it.

### Where the house's card time goes at 1440p with the generation beside (a measure first)

House1 misses the held 30 by 1 to 2 ms of the card's frame. One boot with the card's times (`LARP_CARD_TIMES=1`),
House1, 2560x1440, FSR performance, generation 2x, cap 60, 180 s. Prediction: the graphics queue 30 to 32 ms a
frame; the time between lists under 2.5 ms (the generation no longer on that queue: 4.5 at 1440p quality before);
`layer: frame generation` (the picture copied in) under 0.3 ms; FSR's upscaling about 1.2 ms; no title program
over 1.1 ms. Decision: if the stretches between lists with no wait put on the queue still hold over 1 ms, those are
the target (the card idle while it has work); otherwise the passes that grow with the output's size, by how much
each grew from 1080p (larp-20261210-144528).

Result (larp-20261210-190415, 0 errors; 33.6 ms in the middle with the times on): the graphics queue 32.3 to 32.4 ms
a frame in 1,432 kinds; between lists 2.6 ms, of which 0.53 with no wait put on the queue and 0.55 behind the copy
queue; `layer: frame generation` 0.23 ms; FSR's upscaling 0.84; the heaviest title program a draw with pixel program
48e74d16cbfa45e3 at 1.24 ms. The prediction held in its parts, but the largest single item was not in it: `layer:
uploads into texture objects` 2.72 to 2.85 ms a frame, in 5 lists a frame, the longest 2.5 to 4.0 ms. Those are the
video planes larp writes back from the title's Bink player into its texture objects (`host.rs` `object_send`): the
house's television plays a 1920x1080 movie, and each plane goes up from upload memory over PCIe on the graphics queue
ahead of the title's lists, which wait behind it. The city has no screen in view; the house has. So the next target
is those uploads: off the graphics queue onto the copy queue, where they cross PCIe beside the title's work.

First a count, for the bytes and for uploads of a movie frame already up: one boot, House1, the same settings, 120 s,
`LARP_LOG=info,larp_gpu::texevents=debug` (the video planes' line). Prediction: about 5 planes uploaded a frame, 5 to 8
MB a frame; the write-backs of the same set as the player's last under a third of them. Decision: if a third or more
re-send a set already up, skip those first (no upload at all); the copy queue for the rest either way.

That count boot was stopped (the owner's word, 2026-12-10): the fix was built straight away and one A/B boot measured
both.

### The video planes on the copy queue (result)

`GELLHORN_VIDEO_STAGE` (on unless 0, engine 6daea75b): each submission's video-plane bytes go on the copy queue into a
pooled card buffer of ours, the graphics queue goes behind that copy, and its list copies the planes into the textures
from the card's own memory. Prediction: up to 2.5 ms off the graphics queue; stop line 0.5 ms of the frame.

House1, 2560x1440, FSR performance, generation 2x, cap 60, 120 s each, same evening, `LARP_CARD_TIMES=1`:

| | Stage on | Stage off |
|---|---|---|
| Middle frame | 33.2 ms | 33.9 ms |
| Average | 29.1 fps | 28.0 fps |
| Frames over 50 / 100 ms | 62 / 1 | 50 / 0 |
| Graphics queue a frame | 30.89 ms | 32.28 ms |
| `layer: uploads into texture objects` | not among the six largest | 2.77 ms |
| Between lists | 3.64 ms (1.70 behind a wait for the copy queue) | 2.48 ms |
| Video planes on the copy queue | 27 copies, 14.4 MB a frame | none |
| Errors | 0 | 0 |

Kept and released (0.12.2): 0.7 ms off the middle, 1.1 fps on the average, the graphics queue 1.4 ms lighter. The
crossing still costs the graphics queue 1.7 ms of waiting, because each submission's planes go up just before the list
that reads them: sending them one submission ahead, or skipping planes the title writes back unchanged (14.4 MB a frame
is about two full sets), is the next step there.

### The shader cache only grows

A player's word: the launcher's engine page would not get the new engine with 7.7 GB free, since it asked for 10.
This PC's cache (larp's test runs): translations 7.4 GB in 157,228 files, of which those written from 6 to 9 December
are 3.6 GB and no engine reads them now; pipelines 0.72 GB, 0.48 of it the driver's blobs. larp keys each translation
on its translator (`build` in `shader_cache.rs`: the translator's sources, that file, the switches) and never deletes
one, so every release that changes the translator leaves its translations behind (0.86 GB for the City1 runs here, 1 to
2.5 GB for a player who has been further), and a driver update leaves its whole folder of blobs
(`blobs-windows-v1-<adapter>-<driver>-<mode>`; the host refuses another driver's blob).

Built in the launcher (0.11.1): the engine's stamp names its translator (a hash of the patch's changes to
`crates/larp-shader/src` and `shader_cache.rs`) and since when its translations are (kept over an engine of the same
translator; for one of an older launcher, the time it was put in place, so nothing that may be this translator's is
taken for dead). Before a start the launcher deletes, once for each such time, the translations written before it, and
the blob folders of other drivers once the driver in use has one. The ready-made engine asks for 3 GB free (an engine
is 0.13 GB, three while one is put in place, and a new translator's first start writes up to 2.5 GB); a build still
asks for 10. Two tests check it; not yet run on a player's PC. The gate of this release's engine (only instruments changed
since 0.11.0, off for players), City1 at the profile, 180 s (larp-20261210-164734): 26.4 ms (37.9 fps), 13 frames over 50 ms, none over 100, no errors.
