# Port Gellhorn

*Leonida's forgotten town, and this PC port: GTA VI on the hardware nobody planned for.*

[ReVIctory](https://github.com/ReTerryDavis/ReVIctory) on a PC far below what it asks for: a
Radeon RX 7600 with 8 GB, a 14-core Xeon E5-2680 v4 from 2016 and 16 GB of RAM, on Windows 10.
ReVIctory runs the Xbox Series build of Grand Theft Auto VI on Windows from your own copy. It asks
for 32 GB of RAM at the very least, and it was made on an RX 9070 XT.

As cloned it can't draw on Windows 10, and the first run that did draw showed a black world at 9
frames a second. Now it shows **30 to 40 frames a second** with FSR frame generation, the HUD kept
out of the made frames, from **15 to 20 rendered**. This repository is what got it there: one patch on top of a pinned ReVIctory
commit, a launch script with this PC's settings, and every run's numbers, the ones that failed
too.

> This repository has no game files, no code of the game and no executable. You need your own
> copy of the game, with its files readable on disk. Nothing here decrypts anything or goes
> online.

- [Benchmark](#benchmark)
- [What the runs found](#what-the-runs-found)
- [Install](#install)
- [Use](#use)
- [How it works](#how-it-works)
- [What the patch changes](#what-the-patch-changes)
- [What didn't work](#what-didnt-work)
- [Frame generation](#frame-generation)
- [Known problems](#known-problems)

## Benchmark

| | |
|---|---|
| Graphics card | Radeon RX 7600, 8 GB, driver 32.0.31041.1004, on PCIe 3.0 x8, no Resizable BAR |
| Processor | Xeon E5-2680 v4, 14 cores and 28 threads, every core alike |
| Memory | 16 GB DDR4-2400 in two of the board's four channels |
| System | Windows 10 22H2 (19045), game on an NVMe drive |
| Settings | Series S profile: 1280x720 rendered, 1920x1080 shown by the game's own upscaler; diag build |
| Place | Standing in the first gameplay room of the prologue, 4,400 to 4,600 draws a frame |

Each row adds to the one above it. Every figure is from that run's own log, per frame.

| Step | Frames a second | Frame | Submit thread | Card busy |
|---|---|---|---|---|
| ReVIctory as cloned (not run: its own check and its issue 168 say so) | none: Windows 10's Direct3D 12 refuses every pipeline | | | |
| The Agility SDK loaded from `victory.exe` | 9, the world black | 107 ms | 64 to 75 ms | 84 to 88 % |
| Pipelines warmed, 20 translator threads, short caches | 13.4 | 74.8 ms | 60 to 65 ms | 87 % |
| Texture pool at 2,048 MB, quality one step lower | 14.5 to 15.5 | 65 to 70 ms | 59 to 64 ms | 93 to 99 % |
| Shaders translated with `VICTORY_LEGACY_MUL=data` | 13.2 | 76 ms | 66 to 71 ms | 77 to 84 % |
| Big default-allocator blocks write-watched | 14.4 to 15.5 | 65 to 69 ms | 56 to 59 ms | 84 to 86 % |
| The last run of 2026-12-01 | 15.2 to 15.6 | 64 to 66 ms | 54 to 59 ms | 77 to 80 % |
| Texture pool at 3,072 MB, FSR 4 asked for, frame generation (play-20261202-152458) | 17.1 to 18.5 | 54 to 58 ms | 52 to 54 ms | 95 to 100 % |
| What shaders write to big copies stays on the card (play-20261202-153918) | **18.3 to 18.7** | **52 to 55 ms** | 47 to 51 ms | 95 to 100 % |

The last two rows are from a PC that was in other use for part of the day. The last step was also
swapped on and off every 10 seconds in one run (play-20261202-161206): 52 to 58 ms a frame with it
and 57 to 65 without, faster in all ten pairs.

The texture pool is at 3,072 MB because at 2,048 MB the cutscene's cast freezes (see
[Known problems](#known-problems)).

The room's view changes what a frame costs: the same spot gave 2,300 to 6,300 draws a frame
between runs. Read a difference under about a tenth as nothing. That is why the row with the data
shaders is slower than the one above it: the card got lighter, and the scene got heavier.

For scale, what other projects report for themselves, at the Series X profile, which is heavier
than mine:

| Project | PC | Frames a second |
|---|---|---|
| ReVIctory | RX 9070 XT 16 GB, Ryzen 9 9950X3D, 64 GB | 25 to 30 while driving |
| [Leonida Continued](https://github.com/ProjectLeonida/mandy) | RTX 4060 Ti 16 GB, Ryzen 5 7600X, 32 GB | 16 to 18 standing |
| Leonida Continued | RX 6800, 6 cores, 32 GB | 14 to 16 walking downtown |

A frame here still takes almost twice what 30 frames a second allow, on both sides at once: the
thread that hands the game's work to the card needs 47 to 51 ms, and the card about 51. The card's
time has no single pass to cut: 1,317 kinds of work, the costliest 3.3 ms. At 960x540 instead of
1280x720 (44 % fewer pixels) it still needs 46 ms, so most of it does not follow the picture's size.
In the prologue's cutscene the card waits for the processor instead, 20 to 60 ms a frame.

## What the runs found

Found on 2026-12-01 and 2026-12-02, each from the log or the pictures of a run. The details are in
[RESEARCH.md](RESEARCH.md), section 9c.

| Found | Before | Now |
|---|---|---|
| Windows 10's own Direct3D refuses every pipeline | No picture | Draws, with the Agility SDK in `victory.exe` |
| The game's big memory blocks were compared whole, 2.1 times a frame | Submit thread 66 to 71 ms | 56 to 59 ms |
| What shaders write came back to the processor every frame, and the game rarely reads it | 57 to 65 ms a frame | 52 to 58 ms, faster in ten of ten pairs |
| No thread had its priority on a processor whose cores are all alike | 72.1 ms a frame | 66.6 ms |
| The thread that mixes sound also decoded it | Sound at 68 to 97 % of real time | 97 to 100 % |
| The cutscene's cast freezes with a texture limit of 2 GB | Frozen in 2 of 2 boots | Right in 6 of 6, at 3 GB |
| The stand-in for traced light made haze and halos | Haze in every room of the cutscene | Gone, the game's own light |
| Game time runs slow below 15 frames a second | 72 % of real time in the cutscene | 93 % with a switch, off until driving is tried |
| Frame generation did not run with the Series S profile | 15 to 20 shown | 30 to 40 shown |
| Where the card's time goes | Unknown | 1,317 kinds of work, the costliest 3.3 ms. 44 % fewer pixels save 5 ms of 51 |
| What limits the cutscene | Unknown | The processor: the card idles 20 to 60 ms a frame while textures load |
| Small textures each take 64 KiB of the card's memory | 6,606 MB of the card in use in the cell, 92 % of its budget | 5,370 MB, 72 %, with `VICTORY_POOL_SMALL=1`. One run, right pictures; not the default yet |
| How fast the PC and the card exchange data | Unknown | 6.9 GB a second, all that PCIe 3.0 x8 gives. Inside the card 89 to 129 |

| The card reads 3 GB of the game's memory out of the PC's RAM | 51 ms of the card a frame in the cell | 45 ms with 1 GB of it on the card (`VICTORY_CARD_WINDOWS_MB=1024`), 44 with 2 GB. One run each; not the default yet |

The last two go together: packing the small textures makes the room, and the game's memory fills it.
The cutscene ran at 13.5 to 15.9 frames a second with the packing (11.6 to 13.5 without), the cell at
19.1 to 20.0 with both. The thread that hands work to the card is now the limit there again.

## Install

It needs git, [rustup](https://rustup.rs) and the Visual Studio Build Tools with *Desktop
development with C++*.

```powershell
git clone https://github.com/luannzin/port-gellhorn
cd port-gellhorn
.\setup.ps1 -Game 'D:\path\to\the\folder\with\game_scarlett_master.exe'
```

`setup.ps1` clones ReVIctory at commit `925ac0a` into `base\`, applies `patches\rx7600.patch`,
fetches Microsoft's D3D12 Agility SDK 1.621.0 from nuget.org, and builds. The first build takes a
few minutes.

## Use

From `base\`, in this order. The game stays closed for the first two.

```powershell
.\scripts\play-rx7600.ps1 -Shaders
.\scripts\play-rx7600.ps1 -WarmAll
.\scripts\play-rx7600.ps1 -Exe 'D:\...\game_scarlett_master.exe' -Log -SkipIntro
```

- **`-Shaders`** translates the game's 25,985 shaders. It took 358 seconds here.
- **`-WarmAll`** makes every pipeline earlier runs recorded, so the driver has them before a run
  asks. The first run has nothing recorded: its world is black for minutes while the driver
  compiles. Play once, close the game, then warm. 83,579 pipelines took 858 seconds here.
- **`play-rx7600.ps1`** is ReVIctory's `play.ps1` with this PC's settings. Each one has its reason
  and its measurement in a comment in the file, and so does each one I left out. Every other
  option of `play.ps1` passes through, and `-More @{ NAME = 'value' }` wins over the script.

Close the browser and anything else that holds memory first. With 12.5 GB free the game fits, and
with less Windows starts paging. The page file here is fixed at 32 GB since 2026-12-02; no run has
measured what that changes.

## How it works

None of this part is mine. ReVIctory loads the Xbox Series build's own x86-64 code into its
process and answers what the game asks of the console. It implements the console-only system
DLLs, `xgameruntime.dll`, `xmem.dll` and `d3d12_xs.dll` among them, with DirectStorage and audio.
The console's Direct3D 12 command lists, which arrive through `d3d12_xs`, are translated to PC
Direct3D 12, and the game's RDNA 2 shaders are recompiled to DXIL ahead of time. Console and PC
differ most in memory: the console's processor and graphics chip share one, a PC's don't, so
everything one writes and the other reads has to be noticed and copied. Most of a frame's cost on
this PC is that.

The patch here doesn't change how any of it works. It makes it start on Windows 10 and removes
costs that only show on a PC like this one.

## What the patch changes

Thirty-six files of ReVIctory changed or added, 1,739 lines added and 204 taken out, with
ReVIctory PR #11 (frame generation on Series S) applied. In the order they mattered:

- **The Agility SDK from the executable.** `victory.exe` exports `D3D12SDKVersion` and
  `D3D12SDKPath`, and `build.rs` copies `D3D12Core.dll` beside it. Windows 10's own runtime stops
  at shader model 6.5 and refuses the heap flags every host pipeline uses.
- **Write-watched memory for big allocations** (`VICTORY_ALLOC_WATCHED_KB`, `xmem.rs`). The
  game's default allocator took its blocks from the host heap, which isn't write-watched. One
  buffer of 21 MB there was compared whole 2.1 times a frame, 11.7 ms, to find the 0.15 MB that
  had changed. Blocks of 1 MiB and more now come from write-watched memory. The submit thread went
  from 66 to 71 ms down to 56 to 59.
- **Priorities on a processor whose cores are all alike** (`cores.rs`). ReVIctory sorts its
  threads onto the fast cores and gives them their priority there. On this Xeon no core is faster,
  so no thread was ever registered, and the submit thread ran under the game's own job workers.
  Swapped every 12 seconds in one run: 66.6 ms a frame with it, 72.1 without.
- **What shaders write to big copies stays on the card** (`VICTORY_CARD_KEEP_MB`, `host.rs`; 4 in
  the script). 17 to 22 MB a frame came back from the card into write-combined memory, which the
  processor reads slowly and the game rarely reads, and two buffers were 78 % of it. It is 4 to 6 ms
  a frame in the first room. It takes for granted that the game never reads those bytes; the
  prologue's cutscene and the room are right with it, and no other place has been tried.
- **The frame recorder with the new runtime** (`replay/hook.rs`, `replay/record.rs`). With the
  Agility SDK 1.621 a command list changes its method table when it closes. The recorder put its
  copy back only after a reset, and crashed at the first close.
- **Command allocators given back at a reset** (`VICTORY_LIST_PARK`, `host/rec.rs`). It works, and
  it saved no memory here, so the script leaves it off.
- **SSE4a instructions replaced at their first fault** (`console_insn.rs`). `extrq` and `insertq`
  were emulated in an exception handler on every pass; now 0 faults a second.
- **The sound's pace in the log, and Opus off the mixer's thread** (`dsp.rs`, `apu.rs`,
  `VICTORY_APU_ASYNC`). See [Known problems](#known-problems).
- **The light stand-in's bounds without its light** (`VICTORY_AMBIENT=bounds`, `ambient.rs`), and
  in diagnostics builds `VICTORY_AB` can swap `VICTORY_AMBIENT` and `VICTORY_AMBIENT_ALPHA`, and
  frames captured with `VICTORY_CAPTURE` carry the switches in their names.
- **A save that reads when an old version of it can't be deleted** (`xgamesave.rs`). ReVIctory
  deletes older versions as it reads, and one that was in use failed the whole read. Two runs here
  failed to read the player's save three times each with "os error 32", most likely from this: an
  empty folder of an old version is still there. It now stays for the next read, and a test covers
  it. Not run in the game yet. A third run failed with another error, not explained.
- **Game time that keeps to the clock below 15 frames a second** (`VICTORY_SIM_MAX_STEP_MS=100`,
  `frame_rate.rs`, off; the two places in the game were found by
  [El1xr](https://github.com/kylepelham/El1xr/pull/474), GPL-3.0). The game moves its time by at
  most 1/15 s a frame, so it runs in slow motion below that rate. Over part of the prologue's
  cutscene the game ran at 72 % of real time without it and 93 % with it, and in the first room
  at 88 and 97 %. One run each way. No driving has been tried with it: physics takes longer steps.
- **A switch not measured yet, off**: `VICTORY_ANISOTROPY=2` to `16` filters the game's plain
  wrapped textures anisotropically.
- **Two tries at the dark speckles, both off.** `VICTORY_BVH_MISS=1` lets ray tests answer without
  reading the ray-tracing structures, which nobody builds here (after rorodev6's
  victory-nvidia-megafork and VIctory-NVIDIA 8e53c2c5 by Stas Darevskiy, by way of VIctory-SandBar).
  One run, no errors and no loss of speed; whether the speckles go is not shown.
  `VICTORY_QUAD_GUARD=1` gives 0 for a pixel neighbour that did not run (after VIctory-xmem 0bab220
  by ramc1312). Not run yet. Both are another set of translations and need `-Shaders` and
  `-WarmAll` with the same `-More`.
- **The game's detail distances held** (`VICTORY_LOD_SCALE`, `VICTORY_SMALL_CULL`,
  `VICTORY_VEHICLE_LOD_BIAS`, `VICTORY_WORLD_DIST_SCALE`, `detail.rs`, off; the places in the game
  were found by ToLIManl's VIctory-Hydra ecbd78be7, and that they must be held by itsachudknocklife's
  VIctory-xmem df5e808). No gain in the first room, which has little to cut. Not tried on a street.
- **More in the log**: how much of the submit thread's time is presenting, and profiles of the
  processor's threads with function names.

## What didn't work

Each of these got a run of its own. The numbers are in [RESEARCH.md](RESEARCH.md), sections 9a and
9c.

| Tried | Result |
|---|---|
| `lodScale` 0.5, `grassLod` 0.4, motion blur off in `settings.xml` | No change: the console build doesn't take them |
| `VICTORY_OUTPUT=1280x720` | The game divides by zero when the world loads: its upscaler has tables for 1080p only |
| Windows of title memory on a 1 MiB grid | 4,370 MB of copies over 2,402 MB of memory, and the device was lost at the limit on shared memory |
| Quality levels lower than one step | No further gain. Global illumination above 2 or ambient lighting above 3 stops the game at start |
| Windows of title memory in the card's memory | The card's memory at 98 %, the submit thread 3.7 ms slower. With the texture pool at 3,072 MB: 101 to 104 % of the card's budget and 3 to 4 frames a second |
| Texture pool at 1,536 MB | The story's loading screen holds 2.1 to 2.7 GB of textures. At 1,536 MB the game loads and drops the same ones without end (2,350 batches a second), which I first took for a stuck menu |
| Texture pool at 3,072 MB while loading, 1,536 MB in play | Loads in ten seconds, then 17 to 20 frames a second in the cutscene. But the diner scene is never shown: its voices play over the prison cell. In the cell itself 48.5 to 51 ms a frame against 52 to 54 in seven of seven pairs, with about 5 % fewer draws and no sunlight on Lucia |
| A sixteenth of the texture changes the game makes a frame | 14 to 19 frames a second in the cutscene, with the wrong clothes on Lucia and walls missing in the cell. A sixteenth of the bytes alone: 6 to 18, as without |
| Frame generation on a compute queue | The card's driver closes the game when the world starts, both times |
| 960x540 rendered | 19.0 to 19.9 frames a second for 18.1 to 18.5, and a coarser picture |
| Four light passes in every second frame | 1.3 to 3.1 ms a frame, not kept: lights drawn half as often can flicker |
| The ray-tracing preparation left out, no waits between the card's jobs, larger groups of work, the card's memory line at 62 % | Nothing, or mostly under 1 ms |
| Meltdown and Spectre mitigations off in the kernel | The submit thread 54 to 59 ms against 56 to 59: nothing, so they belong back on |
| `VICTORY_ASK_SPREAD`, `VICTORY_SUBMIT_PREP`, `VICTORY_JOIN_BARRIERS_MORE`, `VICTORY_LIST_PRIORITY`, `VICTORY_TITLE_FREE`, `VICTORY_ASK_NORESET`, `VICTORY_JOIN_BORROW`, `VICTORY_LANE_CORE`, `VICTORY_LAND_HELPER`, `VICTORY_ASK_NEAR`, `VICTORY_LANE_PRIORITY`, `VICTORY_UNDER_WIDE` | Nothing, or a few ms worse, in the room, where the card is the limit |
| `victory replay` for the card's time | It needs 8.6 to 9.5 GB of card memory for one frame: over the budget of an 8 GB card, so its times aren't the card's |

## Frame generation

ReVIctory's own FSR frame generation now runs with the Series S profile too (ReVIctory PR #11,
applied here), with the HUD kept out of the made frames: `-Fsr4K quality -FrameGen`. In run
play-20261202-003320 the game rendered 15 to 20 frames a second through the prologue's cutscene
and first rooms, up to 23, and the screen showed 30 to 40, every made frame with the HUD-less
picture. The owner's overlay showed 35 to 40 in the cutscene, and they felt little or no input
lag. With an outside frame limiter at 30 shown frames (15 rendered) the picture was smoother still.
From outside the game, AMD's AFMF 2 in the driver or Lossless Scaling over the borderless window
(`-Borderless`) also double it, but they make frames over the HUD too. Either way the game still
reacts at the rendered rate.

The upscaler behind it is FSR 3.1.6 unless `-FsrVersion 4` is given. With it FSR 4.1.2 loads on the
RX 7600 (run 101028, the same cutscene, shared memory up to 7,310 of 7,449 MB). No picture has been
compared at full size yet.

## Known problems

- **15 to 20 frames a second rendered**, not 30; 30 to 40 only with frame generation.
- **The picture is below the consoles'.** It is the Series S profile at 1280x720, upscaled, and
  the title's ray-traced light has no structures to hit (see Light and air).
- **Characters in the prologue's cutscene stopped following it** with the texture limit at 2 GB
  (`VICTORY_TITLE_TEX_POOL_MB`): Lucia stood idle and the waitress was gone, in the owner's run of
  2026-12-02 01:18 and in 2 of 2 boots on 2026-12-02. With the limit at 3 GB the cast was right in
  6 of 6 boots, judged from pictures, and at 4 GB in one boot the owner watched. The preset now has
  3 GB. The cutscene costs 3 to 5 frames a second against the frozen runs. One run from before,
  005820, had 2 GB and an animated cast, and why the limit freezes the cast is not known; the
  measurements are in [RESEARCH.md](RESEARCH.md), section 9c. Shared memory peaks at 7.2 to 7.3 GB
  of its 7.45.
- **Sound** broke up and dragged where the title's mixer thread ran out of processor: it also
  decoded the Opus packets it queues, and at 95 % busy the sound ran at 70 % of real time. The
  decoding now runs on a thread of its own (`VICTORY_APU_ASYNC`, on; `0` turns it off). Swapped
  every 20 s through the prologue's cutscene, the sound ran at 97 to 100 % of real time with it
  and at 68 to 97 % without. The owner listened to the cutscene with it on and called it good.
- **Light and air** had soft bright halos around lamp-lit faces and a bright haze in rooms. The
  title ray traces its indirect light in its own compute shaders, ReVIctory's builder for their
  structures is off (it cost some 40 ms a frame on an RX 7900 XTX), so every ray misses and
  ReVIctory adds an estimate of the light from what the screen shows (`VICTORY_AMBIENT`, 0.8 in
  its script). Swapped every 20 s through the prologue's cutscene, that added light made the
  halos and the haze, and without it the title's own light was right in every room the cutscene
  showed. The script here now keeps only the stand-in's bounds on missed reflections and glass
  (`VICTORY_AMBIENT=bounds`, new); F7 adds light back while playing where a place is too dark.
  Places outside the cutscene are not checked yet.
- **Dark speckles** show in places, and the owner still sees them. The pictures of the cutscene and
  the first room have none at half size, so nothing here can tell yet whether `VICTORY_BVH_MISS=1`
  removes them. With the ray-tracing preparation left out, the room's walls fill with such specks.
- About 280 draws a frame are left out in the test room. They are the ray-tracing structure
  builder's stages, which is off, so nothing is missing from the picture for it.
- **A place seen for the first time stutters** until a warm has made its pipelines, and entering
  a new room drops the frame rate for some seconds before it settles.
- Everything [ReVIctory lists](https://github.com/ReTerryDavis/ReVIctory#status) for itself.

## Credits

All of the layer is [ReVIctory](https://github.com/ReTerryDavis/ReVIctory)'s, which is a fork of
[VIctory](https://github.com/Marvisak/VIctory) by Marvisak and builds on the people its README
names. [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) was read as a reference. Parts after
other forks name theirs in [What the patch changes](#what-the-patch-changes), all GPL-3.0. The patch
and the measurements here were made with [Claude Code](https://claude.com/claude-code).

## License

GPL-3.0-or-later, as ReVIctory. See [LICENSE](LICENSE).
