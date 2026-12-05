# The title's own settings: map, routes and the pc8 plan

Cleaned from a helper's report of 2026-12-05 and checked against up5's code (learned.md, "Claims checked").
Title: `game_scarlett_master.exe` 1.0.2.1. Offsets `+0x...` are image offsets in the title; `coll+0x...` are
offsets in the settings object, the numbering of `title_quality::KNOBS`. Game data read for this work stays
outside the repository; only setting names and small values are written here.

## How Series S or X is chosen

- The engine tells the two apart in two places only: the registry value the title asks
  (`HKLM\...\OEM\ConsoleMode`, 0x64 for X, 0x60 for S; `victory-hle/src/modules/xsystem.rs:149-169`) and the
  title's memory figure (`victory-gpu/src/console.rs:22-27`). Series S output is forced to the console's own size
  (`apps/victory/src/run.rs:194-210`).
- The title itself only asks "is this a Series S" (device type 6). Every level, pool and render size follows from
  that answer. A third device type would mean nothing to it.

## Where the values come from

1. At start the settings object (`rage__fwSystemSettingsCollection`: graphics at coll+0x10, advanced graphics at
   coll+0x90, video at coll+0x1d8) holds defaults that match one PSO resource in `data.rpf` (measured by the helper;
   that this resource fills it is guessed).
2. `settings.xml` is read into the same object. It holds non-enum members only: the build has no names for enum
   values, so enum levels cannot be in the file (`title_quality.rs:13-17`).
3. On a Series S the title sets the enum levels and some floats in code (guessed: no data instance holds the S
   values).
4. Apply (+0x22434a0) copies members into renderer globals; about 50 listeners remake targets when members change.
5. About 40 s into a run the LOD start-up (+0x1df5040) stores 1.0 into the LOD scale global, so a `lodScale` from
   `settings.xml` is lost (`victory-loader/src/detail.rs:16-19`).

So run 5 of 12-01 ("settings.xml changed nothing") had three reasons: `lodScale` overwritten, the submitting thread
the limit at 60 to 65 ms, and no grass or far LOD in the first room. Motion blur and particle shadows were most
likely taken, with no visible effect at that limit (guessed).

Files: up5 reads `C:\vt-pr\updata\7952987A\storage\settings\settings.xml`; the base build reads
`%LOCALAPPDATA%\revictory\data\...`. Both hold the same values, written by the title as Series S.

## Series S against the defaults

Enum members (not in `settings.xml`), live levels from earlier runs' settings-probe lines:

| Member (coll+) | Default | Series S | Note |
|---|---|---|---|
| directionalShadowQuality (0x50) | 0 | 1 | 0 is 1,536 a cascade, 1 is 1,280: S has the smallest (`title_quality.rs:22-23`) |
| localShadowQuality (0x68) | 0 | 0 | 384 a tile, the smallest |
| globalIlluminationQuality (0x58) | 0 | 1 | entry 0 of the GI table is the cheap one (`rt_preset.rs`) |
| hair, lighting, particle (0x60, 0x64, 0x70) | 0 | 1 | |
| mirror, reflection (0x6c, 0x74) | 0 | 2, 0 | |
| volumetrics, water (0x88, 0x8c) | 0 | 4, 4 | |
| texture (0x84), tessellation (0x80) | 0 | 1, 0 | X has 2 and 2 |
| taa (0x7c) | 1 | 2 | |
| computeScratch (0xcc) | 0 | 0 | the smallest |
| scalingMode (0x144) | 0 | 0 | not in `KNOBS`; only in `docs/title-patch-candidates.md` |

Non-enum members where Series S differs from the default (from `settings.xml`):

| Member (coll+) | Default | Series S |
|---|---|---|
| grassLod (0xc8) | 1.0 | 0.8 |
| waterReflectionResX, Y (0x1a0, 0x1a4) | 1024 x 512 | 512 x 256 |
| manualMipBias (0x1d0) | 0.0 | -1.5 (sharper, larger texture levels) |
| shadowParticleShadows (0x159) | false | true |

Equal to the default: asyncComputeEnabled true, transferQueuesEnabled true, texLodScale_Global 1.0,
maxTexUpgradesPerFrame 5, ssroSampleCount 2, motionBlur true, lensFlaresScreenResDivExponent 2,
decorationResolutionShift 1, lodScale 1.0, smallCullThreshold 1.0, vrsEnabled false.

## Routes to change a setting

| Route | How | Holds for | Limits |
|---|---|---|---|
| A. Enum stores at load (`VICTORY_TITLE_QUALITY`) | the getter thunk (+0x504c1b0) and apply (+0x22434a0) store our values into the object; `mov dword [reg+disp32], imm32` | enum members today (`title_quality.rs:50-80`) | 32-bit stores only; a 4-byte store over a one-byte member hits its neighbour (0x158 and 0x159, 0x140 and 0x141) |
| B. Apply-site stores and a hold | the copy into the renderer global replaced; a thread keeps the global | lodScale, smallCullThreshold, vehicleLodBias (`detail.rs:31-76`) | one traced site per member |
| C. Data table at load | GI preset entry 1 rewritten (`VICTORY_RT_PRESET`, `rt_preset.rs`) | GI | our numbers, not the title's |
| D. Streaming limits at load | pool limit and job caps (`stream_limits.rs`) | texture pool | under 3,072 MB breaks loads |
| E. Live request | our hook in the title's settings update requests a changed copy; listeners remake targets (`settings_hook.rs`, `victory-hle/src/title_settings.rs:339-365`) | any member, live | after start; whether the title then writes `settings.xml` is unknown |
| F. Edit `settings.xml` | game closed | non-enum members | writes the owner's storage: owner's yes; `lodScale` overwritten |
| G. `-profileSettingsPreset=<name>` | title argument | a whole preset | names unknown |
| H. Archive byte overlay | does not exist (`files.rs` maps drives only) | data files | not built |

**Choice:** A extended to typed members (float, int, byte), with B, C and D as they are, under one switch
`VICTORY_TITLE_PROFILE=pc8` (`VICTORY_PROFILE` is taken by the stack sampler). E only to measure several members
in one run.

## The pc8 draft, checked

Device type stays Series S, 1280x720 drawn, 1920x1080 shown. Aim, in order: card memory (the measured lever,
about 4 ms of card work per GB of windows over the bus), then GI, then pixels after the upscaler, then
street-only detail. "AB" below means a live swap through route E (new code); until it exists, turns.

### Card memory first

| # | Member | S | pc8 | Expected (G unless marked) | Picture | Proof |
|---|---|---|---|---|---|---|
| M1 | manualMipBias (0x1d0, float) | -1.5 | -0.5 | fewer large texture levels held, if the streamer uses the bias: hundreds of MB | slightly softer | turns, 3 pairs, memory line first |
| M2 | textureQuality (0x84, enum, route A today) | 1 | 0 | a smaller texture set, if the level caps the top level | softer | turns, apart from M1 |
| M3 | texLodScale_Global (0xd8, float) | 1.0 | 1.5 | lower levels sooner with distance; direction not verified | softer far | one boot; if memory does not drop, 0.75 once to learn the direction |
| M4 | maxTexUpgradesPerFrame (0x110, int) | 5 | 2 | lower peaks while streaming; nothing steady | later sharpening | boot, cutscene part |
| M5 | decorationResolutionShift (0xb4, int) | 1 | 2 | tattoos and decals at half size: tens of MB | softer decals | boot with `-stats` |
| M6 | `VICTORY_POOL_SMALL=1` | on | on | -1.2 GB (M, RESEARCH.md:750-759) | none | done |
| M7 | texture pool limit | 3,977 | 3,977 | keep: under 3,072 MB the cast did not load (M) | none | none |

### Card time in the room

| # | Member | S | pc8 | Expected | Picture | Proof |
|---|---|---|---|---|---|---|
| T1 | globalIlluminationQuality (0x58, enum, route A today) | 1 | 0 | the title's own cheap GI: 2 layers for 4, budget 12 for 24, extra passes off; 1 to 4 ms (G). GI passes 0.72 to 0.84 ms each now (M, RESEARCH.md:1919-1923) | flatter indirect light | backlog B3 |
| T1b | `VICTORY_RT_PRESET=performance` or `nort` | off | instead of T1, not with it | our own numbers in entry 1 | noisier GI | backlog B3 |
| T2 | asyncComputeEnabled (0xa0, byte) | true | false | the layer already runs the title's compute on the drawing queue (RESEARCH.md:1296-1297), so this changes only how the title splits and waits on its own submissions; sign unknown | none | AB if a listener takes it, else turns |
| T3 | transferQueuesEnabled (0x174, byte) | true | false | copies on the main queues; sign unknown | none | turns, T2 fixed |
| T4 | scalingMode (0x144, enum) | 0 | 3 (3/4) | passes after the upscaler at 1440x810 for 1920x1080: 0.5 to 1.5 ms (G) | softer final image | needs scalingMode added to `KNOBS`; crash risk unverified (on Series S `VICTORY_FFX_SCALE` 0.5 made FidelityFX's jitter phase count 0 and the title divided by it, `resolution.rs:69-73`; a different path, the same kind of risk); AB through the render-size listener (+0x26192a0) |
| T5 | ssroSampleCount (0x168, int) | 2 | 1 | 0.2 to 0.5 ms | noisier occlusion in reflections | AB |
| T6 | motionBlur (0x11c, byte) | true | false | 0.2 to 0.4 ms | no motion blur | AB |
| T7 | shadowParticleShadows (0x159, byte) | true | false | small | no smoke shadows | AB |
| T8 | lensFlaresScreenResDivExponent (0x118, int) | 2 | 3 | tiny | blockier flares | AB, with T5 to T7 |
| T9 | other enums | S | S | nothing in the room (M, RESEARCH.md:1445-1449); shadows and scratch already the smallest | none | streets only |

### Streets (need a street save, backlog B9)

| # | Member | S | pc8 | Expected | Picture | Proof |
|---|---|---|---|---|---|---|
| S1 | lodScale (route B, `VICTORY_LOD_SCALE`) | 1.0 | 0.75 | fewer draws outdoors | nearer pop-in | turns |
| S2 | smallCullThreshold (route B) | 1.0 | 1.5 | fewer small draws | small props vanish sooner | turns |
| S3 | grassLod (0xc8, float) | 0.8 | 0.6 | less grass | shorter grass distance | AB |
| S4 | waterReflectionResX, Y | 512 x 256 | 256 x 128 | smaller reflection target | blurrier water | AB |
| S5 | population density | none | none | no such setting; density lives in popcycle data and needs route H | | not in pc8 |

Left out on purpose: `vrsEnabled` (the translator would need the title's shading-rate commands),
`rtDynamicShadows` false (may bring back raster shadow passes), a third device type, a pool under 3,977 MB.

## Build steps

1. `title_quality.rs`: `Knob` gets a kind (enum with max, int with range, float with range, byte); `KNOBS` gains
   scalingMode and the non-enum members above; `Store` gets a width; `stores_code` emits `c6 80/81 disp32 imm8`
   for one-byte members; `parse` reads floats. Tests: the byte-store encoding, a float stored as its bits, the
   fake-image run already in the file.
2. The switch in `apps/victory/src/run.rs`, before the patch block: `VICTORY_TITLE_PROFILE=pc8` refuses to start
   unless the console is Series S, sets defaults for unset variables only (an explicit variable always wins, so
   single members can be compared), and logs one line with what it set.
3. Launcher: a `pc8` choice under Series S (`launcher/choices.rs:154`), passed at `launcher.rs:570-571`.
4. AB on the title's path: `VICTORY_TITLE_AB=<member>=<a>|<b>,...,<seconds>` in `title_settings.rs`, with phase
   marks the existing AB reader understands.
5. The `settings.xml` guard: after the first boot with a typed store, compare `settings.xml` with `.orig`. The
   enum-only patch never writes back (`title_quality.rs:34-35`); typed members might. If the title wrote pc8
   values back, keep A for enums and use E for the rest, or let the launcher restore the file when pc8 is off
   (owner's yes).

## Order of proof

1. One run with AB: T1 (after backlog B3 has settled GI), then T4, then T5 to T8 as a group, T6 alone if the
   group wins.
2. Turns, 3 pairs or more, with `-stats`: M1, then M2, then M3, memory and windows lines first, frame second.
3. Turns: T2, then T3.
4. Street save: S1 to S4.
5. Only winners stay in pc8; each kept member gets one line in RESEARCH.md with its run numbers.

## What needs the owner

Every member that changes the picture (all but M4, M6, M7, T2, T3); making pc8 a launcher default or adding it
to `presets\rx7600.txt`; any write to `settings.xml`; the street save; any release that carries pc8.
