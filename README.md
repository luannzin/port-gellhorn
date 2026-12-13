# Port Gellhorn

**English** | [Português](README.pt-BR.md)

## [⬇ Download port-gellhorn.exe](https://github.com/luannzin/port-gellhorn/releases/latest/download/port-gellhorn.exe)

One file, nothing to install. Open it: it checks the PC, asks for your copy of the game, downloads the engine by
itself and starts the game.

*Leonida's forgotten town, and this PC port: GTA VI on the hardware nobody planned for.*

![The launcher's first page: a pixel-art sunset over water with palm trees, "Greetings from Port Gellhorn" and a Start button](launcher/pictures/welcome.png)

[ReVIctory](https://github.com/ReTerryDavis/ReVIctory) on a PC far below what it asks for: a
Radeon RX 7600 with 8 GB, a 14-core Xeon E5-2680 v4 from 2016 and 16 GB of RAM, on Windows 10.
ReVIctory runs the Xbox Series build of Grand Theft Auto VI on Windows from your own copy. It asks
for 32 GB of RAM at the very least, and it was made on an RX 9070 XT.

As cloned it can't draw on Windows 10, and the first run that did draw showed a black world at 9
frames a second. Release 0.2.0 renders about **27 frames a second** in the first room (22 in release 0.1.1),
24 to 28 in the city standing still and 8 to 16 in the prologue's cutscene. Release 0.3.0 moves the engine to
[larp](https://github.com/gamingwithhomie/larp), and 0.5.0 renders **about 25 frames a second** in the same city spot standing still and
about 26 inside a house, with interiors lit by real ray tracing and no pipeline made while playing. On AMD cards it
holds the first traced frames back so the device is not lost as the world first shows, and from 0.6.1 the launcher
answers by itself if it is lost anyway. FSR frame generation shows about double that, with the HUD kept out of the
made frames; F11 turns it on and off in the game. The launcher picks a quality profile for the PC, down to 4 GB cards
and 8 GB of memory, and 0.7.0's profiles run from **Potato**, the game made as ugly as it goes and at its 30 frames a
second in the city here, up to Ultra; the RX 7600's own renders **36.0** there in 0.11.0 (32.3 in 0.10.2), 33.6 inside a house and 33 to 38 in the prologue's cell, by its scene, with the cap at 60: the aim is 60 on High, and every frame over 30 is shown (30.8 in 0.9.0; 30.0, its old cap, through the heavier scene a minute in from 0.8.4 to 0.8.6; 31.4 uncapped in 0.8.6, where the driver's own Anti-Lag no longer holds the card back; 0.9.0 also takes 832 MB of memory back; at the game's own world detail 27.5 in 0.8.5, 24.8 in 0.8.4; 29.9 in 0.8.2 and 0.8.3 outside that scene, 29.8 in 0.8.1, 28.9 in 0.8.0, 26.4 in 0.7.0). Release 0.10.0 brought Port Gellhorn's own look into the game ([settings on F10, a performance panel on F9 and a toast while shaders load](#in-the-game)), though F10 still opened larp's panel until 0.10.1, which also makes both readable over a bright city; its frame generation shows every made picture at its step ([58 to 61 a second, from 22 to 43](#frame-generation)). Release 0.11.0 has the card run the console's 16-bit float math as real 16-bit math, not as 32-bit math rounded by hand ([4.5 ms less a frame in the city](RESEARCH.md#packed-half-floats-run-as-single-floats-a-measure-first)). Release 0.12.0 shows **2560x1440** on a monitor that big: 36.2 frames a second in the city on the RX 7600's profile against 37.6 at 1920x1080, and with frame generation 60 shown from 30 held over ten minutes there ([the runs](RESEARCH.md#the-players-picture-at-2560x1440-prediction)). This repository is what got it there: one patch on top of a pinned
larp commit (a ReVIctory commit up to 0.2.0), a launcher with this PC's settings, and every run's numbers, the ones
that failed too.

> This repository and its releases have no game files and no code of the game. You need your own
> copy of the game, with its files readable on disk. Nothing here decrypts anything. Only the
> launcher goes online, for its own downloads.

- [What this is and how it runs](#what-this-is-and-how-it-runs)
- [Status](#status)
- [Launcher](#launcher)
- [Benchmark](#benchmark)
- [What the runs found](#what-the-runs-found)
- [Install](#install)
- [Use](#use)
- [How it works](#how-it-works)
- [What the patch changes](#what-the-patch-changes)
- [What didn't work](#what-didnt-work)
- [Frame generation](#frame-generation)
- [Known problems](#known-problems)

## What this is and how it runs

From release 0.3.0 the engine is [larp](https://github.com/gamingwithhomie/larp), from its channel for AMD cards:
its release 1.2.3-amd.2, commit `dfb8574` (from release 0.4.0; 0.3.x was 1.1.12-amd, `ce34809`), GPL-3.0-or-later. Up to release 0.2.0 it was ReVIctory with my patch, and every
number from [Status](#status) down is from that engine. larp is another fork of VIctory. Like ReVIctory it loads the
Xbox Series build's own code and answers what the game asks of the console. Unlike my patch on ReVIctory, it feeds the
game's graphics memory to the card without page guards or comparing copies, traces real rays, and makes every
pipeline at the game's menu.

How a play starts here:

1. `setup.ps1`, or the launcher's Build, clones larp at that commit and applies `patches\larp-rx7600.patch`: my own
   fixes and the changes of other larp forks I ported, each off in larp unless the preset below turns it on. It builds `larp.exe` and puts beside it Microsoft's D3D12 Agility SDK 1.621.0
   in `D3D12\` and AMD's FSR 2.4.0 files in `fsr\`. Each of those files must have its SHA-256 and its maker's
   signature. The build also compiles larp's replacement shaders, with the Windows SDK's dxc. The launcher can instead
   download the same engine ready-made from its own release (`engine-v<version>`), signed by me. No file of NVIDIA's is fetched or packed.
2. The launcher starts `larp.exe run game_scarlett_master.exe --execute --console series-s` with the values of
   `presets\larp-rx7600.txt`: FSR 3.1 drawing at half size and showing 1920x1080 (2560x1440 on a monitor that big, from the RX 7600's profile up, since 0.12.0), frame generation off, a limit of 30
   frames a second, no mods, the game's world detail at 0.35 and held there, and the patch's switches, each line with
   its reason. The
   four that the menu in the game (F10) changes too are kept in larp's `settings.ini`, the others are environment
   variables. On an RX 7600 it adds `--stream-budget 2500`, 2,500 MB for streamed textures and geometry, which is
   larp's own advice for 8 GB cards. Since 0.13.1 the engine holds it to a third of the card's budget from Windows on
   cards under 10 GB: 2,455 MB on this PC's Windows 10, 2,152 MB on a player's Windows 11 that gave the card 6,456 MB
   and went over it at 2,500 (issue #4).
3. The first start is slow: larp makes the card's pipelines at the game's menu and keeps them in its cache. There is no
   shader step and no warm-up before it, as there was with ReVIctory.
4. larp keeps its caches, saves and settings in `%LOCALAPPDATA%\larp`. On the first play the launcher copies
   ReVIctory's saves there. Nothing of ReVIctory's is moved or deleted.
5. The shader cache, about 2.5 GB after the first start, can live in another folder. The launcher's "Shader cache"
   section, on the First play step and on Updates, moves it there, or starts it empty there, or points to a cache that
   another install already made, which then saves the long first start. Only larp's own cache folders move, and a
   cache in a folder you chose is copied, not moved, as another install may use it. We hand the folder to larp as
   `LARP_CACHE_DIR`. AMD's own `%LOCALAPPDATA%\AMD\DxcCache` stays where it is.

On this PC, with larp:

| | |
|---|---|
| First start, to the game's menu with the pipelines made | About 23 minutes in release 0.4.0, measured in two parts (15 minutes as released, then the last 17,470 pipelines in 7.6 minutes with 8 driver compiles at once instead of 4); 11 minutes when AMD's driver cache already holds the card's code. 34 to 35 minutes up to 0.3.3 |
| Later starts, to the game's menu | 34 to 46 seconds; the pipelines themselves load in 10 to 16 seconds |
| The city standing still (the spot of every City1 run) | 25.5 frames a second rendered (39.2 ms in the middle) in release 0.5.0's engine over 3 minutes, 1 frame over 100 ms. 25.5 (39.2 ms) in release 0.4.0, 1 frame over 100 ms in 15 minutes. 25.1 (39.9 ms) in release 0.3.3, 1 frame over 100 ms in 3 minutes. 25.3 (39.5 ms) in release 0.3.2, 1 frame over 100 ms in 15 minutes. 23.9 (41.9 ms) in release 0.3.1, 21.1 (47.3 ms) in release 0.3.0 with the device-removed data on |
| The same, plain larp with FSR on Quality | 18.5 frames a second |
| The same, before the ported CPU cuts, the upload dedup and the held world detail | 19.5 frames a second (51.3 ms), 54 frames over 100 ms |
| A house's interior, lit right | 26.0 to 26.7 frames a second (37.4 to 38.5 ms in the middle) in release 0.5.0, which entered it in 8 boots of 8. Up to release 0.3.2 the device was lost on entering it in 3 boots of 3; 0.3.3 entered it in 6 of 6 and 0.4.0 in 1 of 1, but tried again on 2026-12-07 and 08, 0.3.3 lost it in 1 boot of 3 and 0.4.0's own engine in 1 of 1. 22.3 frames a second (44.9 ms) on 0.3.x with device-removed data on |
| First playable room | not measured on larp yet |

## Status

Grand Theft Auto VI's Xbox Series build (`game_scarlett_master.exe`, 1.0.2.1) on the PC below, release 0.6.2 on
larp, as of 2026-12-08. Rows not measured on larp yet give release 0.2.0's engine (ReVIctory 0.5.0) and say so:

| Part | Status | How far |
|---|---|---|
| Menus, with the keyboard | Works | Every run below starts through them |
| The open world, standing still | Works | 25.5 frames a second rendered (39.2 ms in the middle) in releases 0.4.0 and 0.5.0, 1 frame over 100 ms in 15 minutes on 0.4.0 |
| Entering the world on AMD cards | Fixed in 0.5.0 | A save inside a house passed 8 boots of 8 with the first traced frames held back. Up to 0.3.2 the device was lost (0x887A0006) in about 3 boots of 4; 0.3.3 to 0.4.1 still lost it now and then. From 0.6.1, if a card is lost there anyway, the launcher holds tracing back longer at the next start, then turns it off |
| Indirect light | Works | larp traces real rays: interiors lit right. A house's interior about 26 frames a second |
| FSR frame generation | Works, paced (0.10.0) | About double shown, the HUD kept out of the made frames. F11 turns it on and off in the game (0.6.0). From 0.10.0 every made picture reaches the screen at its step: 58 to 61 shown a second, against 22 to 43 of 54 before. From 0.12.1 FSR makes its pictures on a compute queue of their own, beside the game's next frame: at 2560x1440 inside a house 0.8 ms less a frame and 58.7 shown a second for 57.2; in the prologue's cell 29.3 frames a second for 28.8 with the cap at 30 |
| The picture at 2560x1440 | Works (0.12.0) | On Series S the launcher shows 2560x1440 by itself on a monitor that big, from the RX 7600's profile up; the Video page's Picture size row chooses 1920x1080 or 2560x1440. In the city on the RX 7600's profile: 36.2 frames a second against 37.6 at 1920x1080 (1280x720 drawn against 960x544). With frame generation and the cap at 30: 30 held and 60 shown over ten minutes in the city; a house and the prologue's cell fall 1 to 2 frames short. From 0.12.2 the television's movie inside a house goes up on the card's copy queue instead of its main queue: there at 2560x1440 with frame generation 29.1 frames a second on average for 28.0, the card's main queue 1.4 ms less a frame |
| Ray tracing off | Wrong light | larp's own off frees about 450 MB of the card, but rooms come out blown out and pink and the city's sky dark purple. Every profile keeps it on; the launcher turns it off only for an AMD card lost twice as the world shows |
| Profiles from Potato to Ultra | Measured here (0.7.0 to 0.8.5) | In the city on this PC: Potato 29.9 frames a second, Minimum 27.0, the RX 7600's 26.4 (28.9 in 0.8.0, 29.8 in 0.8.1, 29.9 in 0.8.2 and 0.8.3, 30.0 in 0.8.4 and 0.8.5 at the old cap of 30, 30.8 in 0.9.0 at the cap of 60), Ultra 19.7. Nobody has run Minimum and Low on a 4 or 6 GB card yet |
| Importing settings | Works (0.7.0) | The Video page takes another larp settings.ini, or one dropped on the launcher; Undo puts the old ones back |
| Fewer people and cars | Not possible yet | The game has no setting for it, and the function that sets it every frame is not found |
| Pipelines | Works | All made at the game's menu: the first start takes about 23 minutes in 0.4.0, and 0.4.x's cache serves 0.5.0 too (34 to 35 up to 0.3.3), later ones 34 to 46 seconds, none made while playing. 0.11.0's shaders are new to the card's driver, so its first start takes about 25 minutes once. The cache's folder can be chosen in the launcher. Since 0.11.1 the launcher deletes what the engine never reads again before a start: the translations of an earlier translator (about 1 to 2.5 GB each such release left behind) and the pipelines of an earlier driver. Getting the ready-made engine asks for 3 GB free, not 10 |
| Launcher, English and Portuguese | [Version 0.12.2](https://github.com/luannzin/port-gellhorn/releases/latest), on larp | Its own 54 tests pass. Measured on this PC only; its NVIDIA shader-heap row not yet on an NVIDIA card |
| 60 frames a second on High | The aim (40 reachable first) | 0.9.0 lifts the cap to 60; 0.11.0 runs 36.0 to 37.5 frames a second in the city on the RX 7600's profile (32.1 in 0.10.3, 32.3 in 0.10.2), with the console's 16-bit float math run as real 16-bit math on the card: up to three quarters of the heaviest shaders was the rounding of 32-bit results by hand. Before: Measured 2026-12-08 at the game's own world detail: 51 ms a frame, of which the card's own work is 17.6 ms. The frame is the recording of the command lists on the game's twelve render threads: larp's translation of each draw, its graphics heap feed and the game's own code. The feed's one lock made those threads take turns; with a queue per thread (0.8.0) the same scene runs at 42.1 ms against 49.7 in one boot, and 41.4 ms (24.2 frames a second) over 5 minutes untraced. 0.8.1 sends the heap to the card in blocks (133 copies a frame, not 5,570) and looks up each heap view once a list: 40.9 ms at the game's own detail, 33.6 ms (29.8 frames a second) on the RX 7600's profile. 0.8.2 finds a table entry no shader of the draw reads only when one first reads it: 40.1 ms (24.9 frames a second) at the game's own detail, 33.4 ms on the profile. 0.8.3 keeps the heap views passes current on a thread of its own, so a render thread finds them done: 39.8 ms (25.1 frames a second) at the game's own detail. 0.8.4 sends a buffer object's changed pages, not the whole object, at each close of a write lock on it (23 MB a frame on the copy queue down to 0.6): the RX 7600's profile holds its cap of 30 through the heavier scene a minute into the city (36.7 ms before, measured the same evening), and the game's own detail runs 40.3 ms against 42.6. 0.8.5 has the game's recording threads take the two heaviest render phases of a frame first (lighting began 16.6 ms into the frame, last of the heavy ones, and its thread ran 9.5 ms past the others): 36.3 ms (27.5 frames a second) at the game's own detail. Next: the sending thread's reads of the fed heap (about 4 ms a frame, now at the frame's end), then the rest of larp's binding of each draw's descriptor tables, still the largest part of the processor's path ([RESEARCH.md](RESEARCH.md), section 14) |
| The prologue's cutscene | Works, slow | 8 to 16 frames a second, the cast and the sound right (0.2.0's engine) |
| The first playable room | Works | About 27 frames a second rendered (0.2.0's engine); not measured on larp yet |
| Sound | Works | 97 to 100 % of real time in the cutscene (0.2.0's engine) |
| Achievements | Kept on the PC (0.13.0), not yet seen in a game run | No Xbox service takes them offline, but before each update the game hands the engine the achievement's number and its percent. The engine keeps the highest of each in `achievements.txt` beside `settings.ini`, and a toast at the top says "Achievement unlocked: no. 12" the first time one reaches 100 %. Numbers only: no names or icons, and nothing leaves the PC |
| Saves | Works | The game's own; larp keeps them in `%LOCALAPPDATA%\larp`, and the launcher copies ReVIctory's there. From 0.9.0 the Saves page finds other ports' saves on this PC and brings them in with one button, after a backup |
| The card's memory on an 8 GB card | 290 to 580 MB back in 0.10.3 | An AMD driver gives every buffer at least 256 KiB, so the game's small copies took four times their size; 0.10.3 packs them four to a heap (larp's own fix), and keeps the game's render targets resident first. At the game's own detail in the city, 6,383 MB in use against 6,785, and 18 frames over 50 ms in five minutes against 168; the prologue's cell 37.3 frames a second against 35.1 |
| Memory | 832 MB back in 0.9.0 | larp holds 15.3 GB of private memory at the city's load and 17.0 GB at most, no leak. Of it, the translated shaders' code was 0.84 GB, needed only to make pipelines: 0.9.0 reads it back from the shader cache on disk instead (process heap 2,488 MB against 3,320). The AMD driver's own pipelines hold 0.95 GB more |
| Port Gellhorn's own look in the game | Works (0.10.1) | The settings (F10), the performance panel (F9) and a toast while shaders load, in the launcher's look and language, checked on the screen in the game; the window has Port Gellhorn's icon. In 0.10.0, F10 still opened larp's panel. From 0.10.2, R restarts and applies a change that waits for the next start, and F10 suggests settings from what the game measured (not yet seen on the screen in the game). A change of the upscaler in F10 takes effect at the next start: changed while playing, the game kept the old picture's card memory and ran at 9 frames a second |
| Random crashes on a laptop RX 7600S | Answered by the launcher (0.10.0) | [Sherlock](https://discord.com/users/605865353494659108) found the settings that held it together; after a crash while playing the launcher turns them on by itself, and laptop cards no longer get the desktop RX 7600's own settings. The cause is not found yet |
| "Gone Fishing", the crash of [issue #3](https://github.com/luannzin/port-gellhorn/issues/3) | Passes | I played it to the end on the 0.5.0 engine, the island included; not yet on larp |
| Drawn at 1440p, shown in 4K (Series X) | Works, slow | [10 to 11 frames a second](#drawn-at-1440p-shown-in-4k) in the first room (0.2.0's engine) |

Each change to the layer's code comes with unit tests: 700 in the graphics part, 320 in the shader
translator, 44 in the texture formats and 257 in the system part passed on the engine of release 0.2.0
(`cargo test`). Those that draw run on the RX 7600 itself.

**Release 0.3.0: the engine is [larp](https://github.com/gamingwithhomie/larp)'s AMD channel** (decided
2026-12-06). larp has the three things my patch on ReVIctory lacks, each weeks of work here: the game's graphics
memory fed to the card without page guards or comparing copies, real ray tracing (so interiors are lit right),
and every pipeline made at the menu (so no pipeline hitches while playing). On top of it go this PC's settings, the
launcher, my own fixes (the range allocator, the hitch counts, save profiles, three for this Xeon) and changes of
other larp forks: larp pull request #424's CPU cuts by kirksw, the title's world detail held at half, and the game's
memory sent to the card by the 4 KiB pages that changed.

Where it stands on this PC (2026-12-06, the same city spot, standing): 21.1 to 22.9 frames a second (47.3 and 43.7 ms), against
19.5 before those last changes, 18.5 for plain larp, and 24 to 28 for release 0.2.0's engine. So standing in the
city it is still a little slower than 0.2.0, with interiors lit right, and 10 frames over 100 ms in 3 minutes
against 54 before those changes. What holds
the frame is the game's own main thread on this slow-core Xeon (74 to 92 % of a core); the card does about 20 ms of
work a frame and waits for it. A save inside a house lost the device on entering the world in 3 boots of 3, the
kind of AMD device removal in larp's issue #430. With D3D12's device-removed data forced on it passed 2 boots of 2,
so 0.3.0's preset turned that on (`LARP_D3D12_DRED=1`), at about 3.6 ms a frame. Then my own save lost the device
with it on, so it is no cure.

**Release 0.3.1** leaves the device-removed data off again and adds one fix of mine for this Xeon:
`LARP_CLZERO_PATCH`. The game zeroes memory with AMD's `clzero` instruction, which Intel processors lack, so each
of those loops was done by larp's exception handler, about 30,000 times a second in the city. Now each loop is
patched once into plain x86-64 and never traps again. Standing in the city: 23.9 frames a second (41.9 ms), against
22.9 the same evening without it. Saves that lost the device when the world showed (the game closed with
0x887A0006) were fixed in part in release 0.3.3 and for good in 0.5.0, below.

**Release 0.3.2** adds a second fix of mine for Intel processors, `LARP_MWAITX_PATCH`: the game's spin waits use
AMD's `monitorx` and `mwaitx`, about 24,000 traps a second in the city, now patched once in place. It also has
the world detail at 0.35 with a coarser small-object cull, and larp pull request #1629's wait polling (50 µs, by
vanya890), which about halves the frames over 50 ms. Standing in the city: 25.3 frames a second (39.5 ms) over 15 minutes, against
23.9 in 0.3.1. The game's window is named Port Gellhorn. The 15 boots behind it ([RESEARCH.md](RESEARCH.md), section
13) also say what is left: no thread of the game runs at 100 %, the card has finished each frame 0.3 ms after it is
shown, and neither a third of the pixels, nor RAM, nor large pages, nor longer wait polling moves the 40 ms. The
game's own job graph sets it, at this Xeon's speed per core. larp 1.2.0 has no change there.

**Release 0.3.3** fixes the lost device on entering the world (the game closed with 0x887A0006,
`DXGI_ERROR_DEVICE_HUNG`), seen on AMD cards under Windows 10 from 0.3.0 on, most often with a save inside a house.
larp keeps some of its buffers in reserved memory, mapped to the card piece by piece. Made whole one kind at a time,
with that save: with the memory of the ray tracing structures whole it passed 6 boots of 6, against about one in
four before; whole positions or geometry did not help, and no piece had been unmapped before the hang.
So on AMD cards larp now keeps that memory whole (`LARP_WHOLE`, mine), at no cost in the city: 40.1 ms against 39.9,
and 6.9 GB on the card against 7.0. Device-removed data stays off. The release also brings five changes of other larp
forks for a PC like this one: DirectStorage's workers capped by RAM (4 on 16 GB, not 28) at a lower priority (larp
pull request #1549, Zeref), a pipeline variant that never holds the game's frame while it is made (#1277 and #1640,
Bud-Open and hederbrian), and three cuts in larp's own threads (#1576 and part of #1587 by eyyun, #1447 by
ExzoTikStyle). Standing in the city: 25.1 frames a second (39.9 ms) with all of it, 1 frame over 100 ms in 3 minutes.

**Release 0.4.0** moves the engine to larp's AMD release 1.2.3-amd.2 (`dfb8574`), with the patch rebased on it, and
cuts the first start from 34 to 35 minutes to about 23. larp's shader translator speed-up (pull request #2233) is in,
and while the game is held at its menu the pipelines are made on 12 threads on 16 GB (16 up to 64 GB, 24 above)
instead of 4, while only as many as before reach AMD's driver at once, so the memory peak stays under 10 GB.
In the launcher, the shader cache can live in a folder you choose: move it to another disk, or point to a cache
another install already made. The new engine's shaders differ from 0.3.x's, so the first start comes once more.
Standing in the city: 25.5 frames a second (39.2 ms), 1 frame over 100 ms in 15 minutes
([RESEARCH.md](RESEARCH.md), section 13).

**Release 0.5.0** fixes the lost device on entering the world on AMD cards for good, as far as 8 boots of 8 inside a
house can tell. It had come back now and then since 0.3.3: tried again, 0.3.3 lost the device in 1 boot of 3 and
0.4.0 in 1 of 1. A run of arms with that save found the cause in time, not in content: whatever the first frames that
trace hold, even an empty scene, the device hangs about two thirds of a second later while the world is still
loading, and with no tracing in those frames it never does. So on AMD cards larp now holds back the first 60 frames
that trace (about two seconds), and again after a stretch of 30 frames without any (`LARP_RT_HOLD_FRAMES`, mine).
For those two seconds the light is wrong, as with ray tracing off; after them the picture is the same. `LARP_RAY_TRACING=off` turns
host ray tracing off altogether, as on a card without it. The release also brings ten changes made for larp by
others: sparse unmaps ordered after the copy queue's writes (#2378), barrier scopes (#2389), readback races
(#1774), a reallocation's bookkeeping (#2537), the title watchdog stopped before unload (#2248), dropped mip reads
reported (#2231), NVIDIA's shader heap in `play.log` (#2988), residency priorities so the card keeps what the frame
needs (#1450), small copies in shared heaps (#1717), and the host RAM floor scaled to the PC's RAM (2 GB on 16 GB; vanya890).
A DirectStorage read whose bytes do not decode, as one player's RX 6600 XT saw, is now read once more, and the log
names the file. None of it touches the shader translator, so **the shader cache of 0.4.x is kept**: no new first
start. Inside the house: 26.0 to 26.7 frames a second (37.4 to 38.5 ms).

**Release 0.6.0** is about settings. In the game, **F11** turns frame generation on and off, with a line at the top of
the picture saying what it did. The launcher's Video page has a **profile** for each kind of PC, picked by the card's
memory and the PC's: Minimum for 4 GB cards or 8 GB of memory, Low for 6 GB cards, the RX 7600 as measured here,
Standard for 8 GB cards and High for 12 GB and more. A profile sets the picture's size and the texture detail, which
F10 changes while playing; the lines of the preset measured on the RX 7600 alone come only with its profile. A **By
hand** box takes larp's own variables, which win over the preset: Windows' own variables never reached the game, as
the launcher hands larp only Windows' basics, so the advice in 0.5.0's notes to set one did nothing. And a **Ray
tracing** switch, which turned out to be no lower setting: larp's own off leaves the light the game traces unwritten,
so rooms come out blown out and pink and the city's sky dark purple, though the card keeps about 450 MB more free; an
empty scene to trace lost the device at world entry, and the game's own ray tracing settings are at their lowest on
Series S already ([RESEARCH.md](RESEARCH.md), section 13). So every profile keeps ray tracing on, and the switch is
there for a card that is lost as the world shows or runs out of memory. Minimum and Low have not been tried on such a
PC. The shader translator is the same, so **the shader cache of 0.4.x and 0.5.0 is kept**.

**Release 0.6.1** leaves the player nothing to type or turn. When an AMD card is lost as the world shows (one of larp's
last two counts of draws before the end is a menu's or a loading screen's), the launcher answers by itself at the next
start: first it holds back the frames that trace for ten seconds there instead of two (`LARP_RT_HOLD_FRAMES=300`), and
if the card is lost there again, it turns ray tracing off. The Play page says what it changed, and the Video page
turns ray tracing back on. A card lost after a while in the world changes nothing, nor does one of another maker's.
Only the launcher changed: the engine is the same, and so is **the shader cache of 0.4.x to 0.6.0**.

**Release 0.6.2** fixes the launcher's Video page. Its six profile choices stood in one line too wide for the window,
which pushed the whole Quality section out to the left and cut its words off. They now stand one under the other where
a line has no room for them, in both languages and in the smallest window. The Controls page names F11 too. Launcher
only again: the same engine, and the same shader cache.

**Release 0.7.0** is a ladder of seven profiles, from **Potato** to **Ultra**, and each one sets the game's whole
settings file, not only the picture's size and textures. It follows the "potato" settings players use for Red Dead
Redemption 2 on weak PCs: the shortest draw distance, no grass, the lowest textures and a tiny picture, below the
menu's lowest values. larp stopped some of those values above where the game goes, so the engine now takes lower ones:
world detail down to 50 m, no grass, coarser mips, smaller water reflections, a picture a quarter of the screen's size
each way, and textures three levels down. The frame on this PC is the processor's, and it follows how much of the
world the game prepares, so the RX 7600's own profile now cuts the world's detail as Minimum does: **26.4 frames a
second** in the city against 23.1 with 0.6.2's, and 12 frames over 50 ms in three minutes against 359. Trees and wires
stay. Potato reaches the game's own limit of 30, and looks it. The Video page also **imports settings**: pick another
larp settings.ini, a friend's or one of yours, or drop it on the window; the size of the picture on the screen and
larp's own folders stay the launcher's, and Undo puts the old ones back. One thing those RDR2 players cut has no
setting here: the number of people and cars. The numbers are in [RESEARCH.md](RESEARCH.md), section 13. The shader
translator is the same, so **the shader cache of 0.4.x to 0.6.2 is kept**; the engine is built again (or downloaded)
once.

## Launcher

One program, `port-gellhorn.exe`, that gets the PC ready, keeps settings and saves, and starts the game.
It is in English and Portuguese, and works with the keyboard alone.

| | |
|---|---|
| ![Page "Your PC": Windows, card, driver, processor, memory, page file and disk, each with a check mark](launcher/pictures/your-pc.png) | ![Page "Play": ready to play, the intro movie shown or skipped, the picture in words and this PC's settings](launcher/pictures/play.png) |
| **The first time**: four steps, from a look at the PC to the first play. Every step that is done stays done, even after a power cut. | **Play**: what is ready, and one button. The window closes while you play, because the game needs the memory. After a run that ended badly it says what happened, and what the launcher changed by itself for the next start. |
| ![Page "Video": seven quality profiles from Potato to Ultra, texture detail, ray tracing and a settings file to import](launcher/pictures/video.png) | ![Page "Controls": keyboard and mouse, and which key is which gamepad button](launcher/pictures/controls.png) |
| **Video**: a profile for your PC from Potato to Ultra, texture detail, ray tracing, another settings file to import, screen, upscaler, frame generation (F11 in the game), frame limit, and, for those who know larp, its own variables by hand. Those with F10 also change in the game's menu. | **Controls**: keyboard and mouse, and what every key does. |
| ![Page "Saves": a list of backups with restore, save as zip and delete](launcher/pictures/saves.png) | **Saves**: a backup before and after each play, named ones, restore with undo, zips in and out, and other ports' saves brought in with one button.<br><br>**Logs**: one button makes a report with names and folders taken out. It goes nowhere unless you send it.<br><br>**Updates**: the launcher's version, the engine's, the way back to the engine before, and where the shader cache lives (another disk, or a cache another install made). |

It never gets game files for you, sends nothing, changes no Windows setting and loads no unsigned DLLs.
What it may download, and how each download is checked, is in [launcher/README.md](launcher/README.md).
The drawings are made by the program itself, nothing in them is Rockstar's.

**Download: [port-gellhorn.exe](https://github.com/luannzin/port-gellhorn/releases/latest/download/port-gellhorn.exe)**, one file, nothing to
install. It fetches the ready-made engine from the engine release of its version and offers newer launchers when there are some, each
checked against my signature. When an update brings a new engine, the launcher asks for it after the restart, "Get the new
engine"; from 0.4.0 on the shader cache is kept, so no long first start comes again. When the game ends badly there is
nothing to set: the Play page says what happened and what the launcher changed by itself. It was made and tried on one PC, the one below. GitHub builds the launcher from this repository
and signs that it did (`gh attestation verify port-gellhorn.exe -R luannzin/port-gellhorn`). The engine is built on my
PC, and all of its source is on that engine release. Windows may warn that it does not know the program, because it has no
paid certificate.

Tried it on another PC? How it went, good or bad, is welcome in
[Discussions](https://github.com/luannzin/port-gellhorn/discussions): card, processor, RAM, Windows, frames a second.

Or from source (Rust and the Visual Studio Build Tools):

```powershell
git clone https://github.com/luannzin/port-gellhorn
cd port-gellhorn\launcher
cargo build --locked --release
.\target\release\port-gellhorn.exe
```

### In the game

From 0.10.1 the engine speaks the launcher's look too (0.10.0 drew it, but F10 still opened larp's panel). **F10** opens the settings: what each one does, and whether it
takes effect at once or at the next start. Where a change waits for the next start, **R** (a pad's right stick pressed
in) restarts the game and applies it (0.10.2). The first time F10 opens after a few seconds in the world, it offers
settings suggested for the PC from what the game measured there: FSR at its sharpest, frame generation 2x, textures a
level down when the card's memory is full, and a frame cap the PC holds; a toast says so once. **F9** goes through the
performance panel's sizes: frames a second, the last frames' times, the 1% and 0.1% lows, the processor, the card, the
PC's memory and the card's by what holds it. While the shaders load or are made, a toast at the top says how far it is.
From 0.13.0 the toast also says when an achievement is unlocked, by its number (the game sends no names).

| | |
|---|---|
| ![The F10 settings menu in Portuguese: "Configurações" in large serif letters, tabs for graphics, HUD and stats, screen, controls and advanced, then the game's own quality, shadows, textures, water and volumetrics; the upscaler AMD FSR and its mode, performance at 960 x 544, each marked for the next start, and frame generation 2x](pictures/f10.png) | ![The F9 panel in the city: 30 frames a second, 33.3 ms, 60 on the screen with FSR frame generation, a graph of the last frames, 1% low 18, processor 36%, card 96%, memory 13.4 of 15.8 GB and the card's 6.6 of 7.0 GB by what holds it](pictures/f9.png) |
| **F10** in the game on this PC (Portuguese, as the PC is; the buttons at its foot are a pad's because the test started the game with one, with the keyboard they are keys). | **F9**, the same run a few seconds later. |

![The toast at the top: the Port Gellhorn sunset, "Carregando shaders salvos" (loading saved shaders), 84200 of 84200 and a full bar](pictures/toast.png)

## Benchmark

| | |
|---|---|
| Graphics card | Radeon RX 7600, 8 GB, driver 32.0.32029.2010, on PCIe 3.0 x8, Resizable BAR on since 2026-12-05 (off before) |
| Processor | Xeon E5-2680 v4, 14 cores and 28 threads, every core alike |
| Memory | 16 GB DDR4-2400 in two of the board's four channels |
| System | Windows 10 22H2 (19045), game on an NVMe drive |
| Settings | Series S profile: 1280x720 rendered, 1920x1080 shown by the game's own upscaler; the measuring (diag) build up to the last row, which is the plain one |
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
| What shaders write to big copies stays on the card (play-20261202-153918) | 18.3 to 18.7 | 52 to 55 ms | 47 to 51 ms | 95 to 100 % |
| Small textures packed, 1 GB of the game's memory on the card, the plain build (play-20261202-202338) | **19.2 to 21.1** | **47 to 52 ms** | 43 to 48 ms | 85 to 95 % |
| The card reads the game's memory where it lies (play-20261202-211121, the measuring build; 18.8 in the same evening's run without it) | 20.0 to 22.3 | 45 to 50 ms | 41 to 45 ms | 94 to 100 % |
| A small copy that made the submit thread wait for the card is done on the card (play-20261202-220154, the measuring build) | 20.4 to 21.9 | 46 to 49 ms | 38 to 43 ms | 93 to 100 % |
| Command lists share their memory, and spare memory is kept (play-20261202-224207, the measuring build) | **21.0 to 22.8** | **44 to 48 ms** | 34 to 38 ms | 93 to 100 % |
| Textures seen through another format are read in place, not copied (play-20261203-022057, the measuring build; 22.1 in the same hour's run without it) | 21.9 to 22.5 | 44 to 46 ms | 36 to 38 ms | 93 to 100 % |
| The list of views fits the part of the card the processor can write (play-20261203-204028 to 211816, the measuring build, no frame generation; 22.8 in the same evening's run without it) | **24.3 to 25.5** | **39.2 to 41.1 ms** | 36 to 37 ms | 98 to 99 % |
| Memory the game leaves alone sleeps (swapped every 8 s inside play-20261203-211816) | 25.1, the card being the limit | 39.8 ms | **34.6 ms**, 36.5 without | 98 to 99 % |
| Release 0.2.0: ReVIctory 0.5.0 with the patch, 2.5 GB of the game's memory on the card, the plain build (play-20261206-044501 and 045108, the window on the second screen and not in front) | **26.6 to 27.2** | **36.7 to 37.6 ms** | 33 to 34 ms | 88 to 91 % |

Two of the middle rows (152458 and 153918) are from a PC that was in other use for part of the day.
The step "stays on the card" was also swapped on and off every 10 seconds in one run
(play-20261202-161206): 52 to 58 ms a frame with it and 57 to 65 without, faster in all ten pairs.

The texture pool is at 3,072 MB because at 2,048 MB the cutscene's cast freezes (see
[Known problems](#known-problems)).

The room's view changes what a frame costs: the same spot gave 2,300 to 6,300 draws a frame
between runs. Read a difference under about a tenth as nothing. That is why the row with the data
shaders is slower than the one above it: the card got lighter, and the scene got heavier.

### Drawn at 1440p, shown in 4K

The Lab of [PortWatch](https://portwatch-vi.xyz/) tests every port the same way: 2560x1440 drawn, 3840x2160 shown, FSR
on Quality, no frame generation. Here that is the Series X profile. The first room, the measuring build, 2026-12-03:

| Run | Card's memory in use | Frames a second |
|---|---|---|
| With the script's 1 GB of the game's memory on the card (play-20261203-104137) | 8,285 of 7,151 MB | 1.1 |
| Without it, the texture pool at 2,048 MB (play-20261203-105251) | 6,628 of 7,259 MB | 10.4 to 10.8 |
| Without it, the pool at 3,072 MB as always (play-20261203-110053) | 7,009 of 7,259 MB | **10.2 to 11.1** |

With more on the card than fits, each frame waits for memory to be moved. The larger picture needs 1.8 GB more than
the Series S one, so the script and the launcher now leave that 1 GB off the card with Series X. The card is 99 %
busy. Four times the pixels of 1280x720 cost about twice the time.

```powershell
.\scripts\play-rx7600.ps1 -Console series-x -Fsr4K quality -More @{ VICTORY_FSR_FRAMEGEN = '0' } -Exe 'D:\...\game_scarlett_master.exe' -Log
```

In the launcher it is the page Video: Series X, FSR on Quality, frame generation off, from version 0.1.1 on. Version
0.1.0 shows the first row on an RX 7600. Other cards never had that 1 GB on them.

### Other projects

For scale, what other projects report for themselves. The Series X profile is heavier than mine, and
every one of these processors is much faster:

| Project | PC | Profile | Frames a second |
|---|---|---|---|
| ReVIctory | RX 9070 XT 16 GB, Ryzen 9 9950X3D, 64 GB | Series X | 25 to 30 while driving |
| [WelcomeToVice](https://github.com/oliedevofc/WelcomeToVice) | RTX 5070 12 GB, Ryzen 7 7800X3D, 16 GB | Series S, DLSS | About 31 standing, no ray tracing, no made frames; 29 with ray tracing |
| [Leonida Continued](https://github.com/ProjectLeonida/mandy) | RTX 4060 Ti 16 GB, Ryzen 5 7600X, 32 GB | Series X | 16 to 18 standing |
| Leonida Continued | RX 6800, 6 cores, 32 GB | Series X | 14 to 16 walking downtown |
| [LucVIa](https://github.com/Lkxex/LucVIa) | RX 6600 8 GB, Ryzen 5 5600, 16 GB | Series S | 10 to 15 in parts of the prologue, 25 to 30 shown |
| [KaynVI](https://github.com/Caionickpi/KaynVI-Fork-GTA6) | RX 7600 8 GB, Ryzen 5 5600, 24 GB | 1664x936 | 13.6 to 13.8 over half an hour of city |
| [victory-low-end](https://github.com/caiocpl/victory-low-end) | RX 7600 8 GB, i7-4790, 32 GB | 1280x720 | About 9, 12.2 in its newest run, in the open world |
| [vi-small-vram](https://github.com/dodo4154/vi-small-vram) | RX 7600 8 GB, Ryzen 7 5700X, 24 GB | Series S | 4.3 to 4.6 (2026-11-27, a much older port) |

WelcomeToVice is now a reference here: it comes from the same family of forks and has the same
profile and the same amount of RAM. Which of its tricks are here, and which gave nothing, is in
[RESEARCH.md](RESEARCH.md), section 9d.

A frame here still takes 3.3 ms more than 30 frames a second allow (36.6 for 33.3). The card is the
limit: it is busy 99 % of the frame. Its time has no single pass to cut: the costliest pass of a recorded
frame takes 1.7 ms of about 36. At 960x540 instead of
1280x720 (44 % fewer pixels) the card's 51 ms of then came down to 46 only, so most of it does not
follow the picture's size. In the prologue's cutscene the card waits for the processor instead, 20
to 60 ms a frame.

ReVIctory 0.3.0 came out on 2026-12-03. With my changes merged into it, the first room ran 36.0 to
36.3 ms a frame the same night, against 37.5 for this patch's engine in the run before. ReVIctory
0.5.0 came out the next morning. With my changes it runs the first room the same as 0.3.0 (37.15
against 36.9 ms in four runs by turns), and it brings sound on threads of its own and the Series S
through the PC's FSR. Since release 0.2.0 the patch and the launcher's engine are on 0.5.0, after the checks
listed in [RESEARCH.md](RESEARCH.md), section 11. On it, with
1.5 GB of the game's memory on the card instead of 1 GB, the first room takes 35.6 to 36.7 ms a frame
(about 28 frames a second) in every run of the day since, and 36.2 over 15 minutes. With 2 GB it took 35.4
and 35.5 ms in two runs by turns against 36.8 and 36.1. Textures placed with the card's tight
alignment instead of 64 KiB pieces leave about 100 MB more of it for the game's memory: 35.2 and 35.5
ms against 35.7 and 36.0. The game's memory on the card then had its room taken by textures as the game
played, so now the textures keep room for it, with 2.5 GB at most: 34.8, 32.4, 35.3 and 32.8 ms against
36.2 and 36.1. Seven runs of it so far: 32.4, 32.8, 34.8, 35.0, 35.3, 35.4 and 35.8 ms. Two are over 30
frames a second (30.9 and 30.5); the middle one is 35.0 ms, 28.6 frames a second. ReVIctory also replaces
some of the game's own functions with native ones; the half that handles the game's memory, constants and
locks takes the game's preparing time from 19 to 12 ms and gave 31.6, 34.5 and 34.4 ms against 31.9, 35.1
and 36.1 by turns, pictures right, so it is on now (the other half once drew a shirt wrong). Eight runs with
it: 31.6, 31.6, 33.5, 34.3, 34.3, 34.4, 34.5 and 35.0 ms, the middle 34.3 (29.2 frames a second). A run is fast or slow
from the load to its end. The CPU does the same work in both kinds; in the slow ones the card takes about
3 ms more a frame from the first frames in the room. Not the cause, each tried: the number of my
translating threads, where they run, keeping spare buffers, and upstream's split of big lists over
threads (0.4 ms slower here), which parts of the game's memory got room on the card, going over the card's
budget at the load, and the ray-tracing programs. Windows' own counters see the same work and the same
memory in both kinds of run; the card just takes longer over it in the slow ones. On 2026-12-05 I turned on
Resizable BAR in the BIOS. The processor still reached only 256 MB of the card until a newer driver went in
(32.0.32029.2010 for 32.0.31041.1004); now it reaches all 7.98 GB. Three runs with both: 35.9, 33.9 and 35.2 ms,
pictures right, so they changed nothing in the frame. The layer asks Direct3D 12 for heaps in the card's memory that
the processor writes, and on this Windows 10 the answer is that they aren't supported, so its two ways to use
Resizable BAR stay closed here. They would not help much anyway: what keeps the last 460 to 880 MB of the game's
memory off the card is room on the card, and those heaps take the same room. The bigger list of views that
Resizable BAR now allows, dropping the top level of big textures, a smaller room kept for render targets and a
frameless full-screen window each gave nothing, measured with their own counters. From upstream's 0.6.0 I took two
picture fixes (a sky that went black for single frames, and a shader value cache); pictures right with them.

Of 41 runs from 2026-12-04 evening to 2026-12-05, 5 were fast (31.6 to 32.6 ms) and 32 slow (34.3 to 36.2), so
the slow state is the normal one, and the logs show no line that splits the two. A probe that times fixed copies
on the card in every stats line is written and waits for its runs. How I test, what I learned, the one ranked list
of what is still untried (53 ideas, crossed with PortWatch's two leaders) and the title's own settings for a profile made for this card are in
[playbook/](playbook/README.md).

## What the runs found

Found from 2026-12-01 to 2026-12-04, each from the log or the pictures of a run. The details are in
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
| Small textures each take 64 KiB of the card's memory | 6,606 MB of the card in use in the cell, 92 % of its budget | 5,370 MB, 72 %, packed (`VICTORY_POOL_SMALL=1`, now the default) |
| How fast the PC and the card exchange data | Unknown | 6.9 GB a second, all that PCIe 3.0 x8 gives. Inside the card 89 to 129 |
| The card reads 3 GB of the game's memory out of the PC's RAM | 51 ms of the card a frame in the cell | 45 ms with 1 GB of it on the card (`VICTORY_CARD_WINDOWS_MB=1024`, now the default) |
| The measuring build was the one being played | 19.2 frames a second in the cell | 20.2 in the plain build, in two runs |
| The card can read the game's memory without a copy of it | 18.8 frames a second in the cell, submit thread 48 to 52 ms | 21.4, submit thread 41 to 45 ms (`VICTORY_INPLACE=2`, now the default) |
| Most BC7 textures were decoded wrong, one pixel off | 2,101,646 of the game's 2,866,176 blocks, by the count of the projects that found it | Right: skin and jewellery show more detail |
| Uploads overwrote make-up and skin the card had drawn | Coloured dots on faces | Left out of the upload, three times a run in the prologue |
| Upload memory for textures came in blocks of 64 MB | 576 MB for 40 MB of data | Blocks of 16 MB. All of the PC's memory the card uses: 4,965 MB, 5,640 in the run before |
| Each of 1,370 command lists kept 1 MB or more of RAM for itself | 2.2 GB of the PC's memory with no name in the log | 1.05 GB: 172 blocks for all lists |
| Spare memory was thrown away every second and made again | 13,000 waits in a run, 26 s | 4,000 waits, 12 s |
| Textures the game sees through two formats were copied from one to the other | 76 copies a frame, 671 barriers, 72 MB of the card | None, 565 to 581 barriers; every command timed, the card's frame went from 55.1 to 52.6 ms |
| Straight bright and dark lines on the cell's window | In every picture | Gone, most likely with the BC7 fix |
| Without Resizable BAR the list of views lies in the PC's memory, and the card reads every view over the bus: 1,000 ns for one view behind another, 170 ns on the card | 43.8 ms a frame | 39.2 to 41.1 ms with a list of 64 MB that fits (`VICTORY_VIEW_HEAP=small`) |
| Windows is asked 110 times a frame which memory was written, over 840 MB, and most of it never changes | Submit thread 36.5 ms | 34.6 ms, when quiet memory sleeps (`VICTORY_ASK_SLEEP=1`) |
| The shader compiler does not know which jumps a whole group of threads takes together, so it keeps every thread's path apart. Read from the card's own code | One pass 140,925 instructions and 1.5 ms | 67,851 instructions and 0.8 ms, the same picture (`VICTORY_UNIFORM_BRANCH=1`) |
| A single write of the game into guarded memory opens the whole block | 40.0 ms a frame | 39.5 ms, when such a write goes through a second view (`VICTORY_STORE_BESIDE=1`) |
| The quality levels I had set "one step lower" were one step higher than the console's | 39.4 ms a frame | 39.2 ms with the console's own levels, so the line is gone |
| The game's constants are read through a view the card's compiler treats as per-thread data: 4 registers and a memory load in every thread, where the console reads them once for the whole group. Read from the card's own code | 38.8 ms a frame | 36.6 ms, read as raw bytes and where the game keeps them (`VICTORY_PORT_CBV=1`, ReVIctory's renderer port 5) |

Packing and the game's memory on the card go together: one makes the room, the other fills it. With
the game's memory read in place the card is the limit in the cell: 93 to 100 % busy, while the submit
thread works 34 to 38 ms of a 46 ms frame.

## Install

With a window: the [launcher](#launcher). By hand: the steps below, which do the same.

It needs git, [rustup](https://rustup.rs) and the Visual Studio Build Tools with *Desktop
development with C++* and its Windows SDK.

```powershell
git clone https://github.com/luannzin/port-gellhorn
cd port-gellhorn
.\setup.ps1
```

`setup.ps1` clones larp at commit `dfb8574` (its release 1.2.3-amd.2 for AMD cards) into `larp\`, applies
`patches\larp-rx7600.patch` when it holds anything, and builds. It fetches Microsoft's D3D12 Agility SDK 1.621.0 from
nuget.org and AMD's FSR 2.4.0 files from ReVIctory's repository at a fixed commit, and puts each in place only with its
SHA-256 and its maker's signature. The first build takes [to measure].

ReVIctory's engine of release 0.2.0 is still `patches\rx7600.patch` on its commit `44406e7`, with the settings of
`presets\rx7600.txt`; `setup.ps1` of release 0.2.0 builds it.

## Use

With the game closed, from a console in `larp\target\release`:

```powershell
$env:LARP_SKIP_INTRO = '1'
.\larp.exe run 'D:\...\game_scarlett_master.exe' --execute --console series-s --stream-budget 2500
```

The other values of `presets\larp-rx7600.txt` go the same way, each as an environment variable. Each one has its
reason in a comment in the file. The launcher sets them all, and what larp prints goes into a log in
`%LOCALAPPDATA%\revictory\logs`.

### Keyboard and mouse

The game shows Xbox buttons on screen, because it is the Xbox build. A controller works as it is, and comes first
while you use it; the keys come back 300 ms after the controller goes idle. With `LARP_CONTROLS=mnk`, which the
launcher's "Keyboard and mouse" sets, the keys always work. A left click in the game captures the mouse, and `F10` or
`Alt+Tab` frees it. The keys, from larp's own list:

| On screen | Keyboard and mouse | What it does |
|---|---|---|
| Left stick | `W` `A` `S` `D` | Walk, steer |
| Right stick | Mouse, `I` `J` `K` `L` | Camera |
| RT | Left mouse button, `X` | Shoot, gas |
| LT | Right mouse button, `Z` | Aim, brake, reverse |
| A | `Shift`, `Enter` | Sprint, confirm |
| X | `Space` | Jump, handbrake |
| B | `R`, `Backspace` | Reload, back |
| Y | `F` | Enter or leave a vehicle |
| D-pad right | `E` | Interact, talk |
| LB | `Tab`, mouse button 4 | Weapon wheel |
| RB | `Q`, mouse button 5 | Cover |
| D-pad left and right | Mouse wheel | Change weapon |
| Left stick pressed | `Ctrl` | Crouch |
| Right stick pressed | `C`, middle mouse button | Look behind |
| D-pad | `1` to `4`, arrows | Phone |
| View | `V` | Camera view |
| Menu | `Esc`, `P`, `M` | Pause, map |

The launcher's "Keyboard and mouse" also sets `LARP_KEYBOARD_DRIVING=1`: in the driver's seat `W` and `S` are gas and
brake, `Shift` and `Ctrl` lean, and the right and left mouse buttons are LB and RB. What each button does in the game is
larp's description, not checked here one by one. `F10` opens Port Gellhorn's settings in the game (upscaler, frame
generation, the frame limit and more), and `F9` the performance panel.

### Memory

Close the browser and anything else that holds memory first. With 12.5 GB free the game fits, and
with less Windows starts paging. The page file here is fixed at 32 GB since 2026-12-02; no run has
measured what that changes.

## How it works

None of this part is mine. ReVIctory loads the Xbox Series build's own x86-64 code into its
process and answers what the game asks of the console. It implements the console-only system
DLLs, `xgameruntime.dll`, `xmem.dll` and `d3d12_xs.dll` among them, with DirectStorage and audio.
The console's Direct3D 12 command lists, which arrive through `d3d12_xs`, are translated to PC
Direct3D 12, and the game's RDNA 2 shaders are recompiled to DXIL ahead of time. Console and PC
differ most in memory: the console's processor and graphics chip share one, a PC's don't.
ReVIctory lets the card read much of the game's memory over the PCIe bus where it lies in the PC's
RAM, and keeps copies of the rest current. On this PC those reads over the bus are the largest
cost I can name, about a quarter to a third of the card's time. The rest is the translated work
itself, its waits and its shaders. The card waits more than it works: about 100 W of its 165.

The patch here doesn't change how any of it works. It makes it start on Windows 10 and removes
costs that only show on a PC like this one.

## What the patch changes

Eighty-four files of ReVIctory 0.5.0 changed or added, 11,302 lines added and 526 taken out. In the order they
mattered:

- **The Agility SDK from the executable.** `victory.exe` exports `D3D12SDKVersion` and
  `D3D12SDKPath`, and `build.rs` copies `D3D12Core.dll` beside it. Windows 10's own runtime stops
  at shader model 6.5 and refuses the heap flags every host pipeline uses.
- **Guards against crashes**, each on, for issue #3's mission and for lost devices on AMD cards. The game's job
  that finishes a view's list turns for ever when an object is missing from its map, right after the binoculars in
  "Gone Fishing", and the game's watchdog then ends it. Such objects are now left out of that call (`view_finish.rs`,
  after larp PR #103; `VICTORY_VIEW_FINISH_GUARD=0` turns it off). The game's range allocator checks a slot without
  its lock, and two workers can make its lists a cycle, the same hang. The lock is now held across the check
  (`range_allocator.rs`, after VIctory-xmem PR #466 and ReVIctory PR #153; `VICTORY_RANGE_ALLOCATOR_FIX=0`). Four of
  upstream's fixes for lost devices come with them: a list sent again before its last run was done and barriers of a
  kind the device does not take (ReVIctory PR #175), a compare list sent in the same call as the lists that change
  its buffer (PR #52), and windows the card wrote dropped while the game still maps them (627da77). 0.5.0 itself
  brings c8e29fa, upstream's fix for two crashes on AMD cards, which 0.1.1's engine lacked. I played "Gone Fishing"
  to the end on the 0.5.0 engine before the guards went in; not yet again with them.
- **Room on the card for the game's memory** (`VICTORY_CARD_WINDOWS_MB=2560`, `VICTORY_CARD_ROOM_FOR_WINDOWS=1` in
  the script, `VICTORY_POOL_TIGHT` on). 2.5 GB of it on the card instead of 1 GB, with room kept while the world
  loads so that textures do not fill the card first: 34.8, 32.4, 35.3 and 32.8 ms a frame against 36.2 and 36.1, by
  turns. Textures placed with the card's tight alignment instead of 64 KiB pieces leave about 100 MB more for it.
- **Write-watched memory for big allocations** (`VICTORY_ALLOC_WATCHED_KB`, `xmem.rs`). The
  game's default allocator took its blocks from the host heap, which isn't write-watched. One
  buffer of 21 MB there was compared whole 2.1 times a frame, 11.7 ms, to find the 0.15 MB that
  had changed. Blocks of 1 MiB and more now come from write-watched memory. The submit thread went
  from 66 to 71 ms down to 56 to 59.
- **Priorities on a processor whose cores are all alike** (`cores.rs`, in ReVIctory itself since my pull request 9).
  ReVIctory sorts its
  threads onto the fast cores and gives them their priority there. On this Xeon no core is faster,
  so no thread was ever registered, and the submit thread ran under the game's own job workers.
  Swapped every 12 seconds in one run: 66.6 ms a frame with it, 72.1 without.
- **What shaders write to big copies stays on the card** (`VICTORY_CARD_KEEP_MB`, `host.rs`; 4 in
  the script). 17 to 22 MB a frame came back from the card into write-combined memory, which the
  processor reads slowly and the game rarely reads, and two buffers were 78 % of it. It is 4 to 6 ms
  a frame in the first room. It takes for granted that the game never reads those bytes; the
  prologue's cutscene and the room are right with it, and no other place has been tried.
- **The game's memory read in place, made safe to leave on** (`VICTORY_INPLACE=2`, ReVIctory's own
  switch, off there). The card reads 372 MB of it where it lies, so nothing of that is copied or
  looked through. When the game frees such memory the card is done with it first: every buffer
  there is let go, and a free that Windows still refuses is tried again for half a second
  (`watch.rs`, `shadow.rs`, `inplace.rs`, `xmem.rs`). The game did not free any in these runs. It
  gave 13 % in the first room, and the pictures of the cutscene and the room are right with it. One
  copy of 2 KB a frame out of such memory was refused on the card, and the submit thread waited 5.4
  ms a frame for earlier work instead. It is done on the card now (`host/card_steps.rs`), and the
  waits are down to about 1 ms. The frame is no shorter for it in that room, where the card is full.
- **Not carried onto 0.5.0: work moved off the submit thread.** On 925ac0a the small lists of texture states
  (`VICTORY_PRELUDE_ASIDE`) and the list of copies inside the card's memory (`VICTORY_SYNC_ASIDE`) were recorded on
  the thread that sends, after [WelcomeToVice](https://github.com/oliedevofc/WelcomeToVice). The first made ten of
  eleven pairs in the cell 0.2 to 1.5 ms shorter there. Upstream rewrote that code, and neither is ported yet.
- **Cheaper planning of the steps done on the card** (`host/card_steps.rs`, `host/place.rs`; that it
  can be cheaper was shown by [MiniVI](https://github.com/Androtim/MiniVI) pull request 365). Of some
  60,000 steps a frame most are refreshes, and those are now looked at only where a copy is taken.
  Not swapped on its own: the frame's split shows 2.3 ms of planning where it had 4.7, in runs that
  also differ in the line above.
- **Frame generation's threads wait for the card instead of spinning** (`VICTORY_FG_FENCE_WAIT`,
  `framegen.rs`, after [VIctory-AMD-UM](https://github.com/MTrv0/VIctory-AMD-UM), GPL-3.0). On; its
  gain is not measured yet.
- **Pixels that the game kills before their last colour are killed** (`victory-shader`'s
  `emit/lower.rs` and `structure.rs`). It is a new set of translations: all 25,985 shaders
  translate, in 373 seconds. The specks in the dark corner of the cell stay, so they are something
  else.
- **A texture is never shown before its first read** (`texture.rs`, after ReVIctory pull request
  15). The upload buffer comes from a pool, and what it holds before that is another texture's.
- **A page fault takes the write watch's lock alone only where a page is protected** (`watch.rs`, after
  [VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra/pull/25), GPL-3.0).
- **The frame recorder with the new runtime** (`replay/hook.rs`, `replay/record.rs`). With the
  Agility SDK 1.621 a command list changes its method table when it closes. The recorder put its
  copy back only after a reset, and crashed at the first close.
- **Command lists share their memory** (`VICTORY_LISTS_PER_ALLOCATOR`, 16; `host/rec.rs`, `list.rs`,
  after [butucas-build](https://github.com/lennix1337/butucas-build), GPL-3.0). The driver gives each
  command allocator at least 1 MB of the PC's memory and keeps it, and each of 1,370 lists had one.
  Now a list has a place in one only from its first command until the card is done with it: 172 of
  them for all lists, 1.16 GB of RAM less. With the next change the submit thread also works 3 to 5
  ms less a frame.
- **Spare memory kept instead of thrown away** (`host.rs`, after
  [LucVIa](https://github.com/Lkxex/LucVIa) 4701cf3a, GPL-3.0). With less than 3 GB of RAM free the
  memory for uploads was let go every second and made again, each time with a wait. It is now let go
  only when Windows is about to run out, and up to 256 MB of it is kept.
- **BC7 textures decoded as the console does** (`bcpack.rs`; ReVIctory 0.5.0 has the same fix, so the patch no longer
  carries it). The dictionary of the game's packed
  textures was read with one word skipped, so every index came one pixel early. Found by
  trustno1-coder's VIctory-NVIDIA (f9de61c5) and ubiquitarianism's leonida (b589e0fe), here by way
  of [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem) b73c5c5e. A test covers the dictionary.
- **What the card has drawn into a texture stays there** (ReVIctory 0.5.0 does it itself; on 925ac0a it was
  `VICTORY_KEEP_GPU_WRITTEN`,
  `texture.rs`, after Unverifiedd's change in VIctory-xmem dbd059f8). The game draws make-up and skin
  into some levels of a texture with the card, and a later upload from the game's memory put other
  bytes over them: the coloured dots on faces. Uploads now leave those levels out.
- **Textures read in place through another format** (`VICTORY_ALIAS_CAST`, on in the script;
  `texture.rs`). The game writes a texture in one format and reads it in another of the same size, for
  example a packed colour as plain numbers. Here each of those was a texture of its own, and 76 copies
  a frame kept them equal. A texture is now made so that both formats can look at it, and the copies
  are left out where Direct3D allows the pair.
- **The tests that draw run on Windows 10** (`victory-shader/src/agility_test.rs`). Windows' own
  Direct3D is too old for them, so they passed without testing anything. They load the Agility SDK now,
  as `victory.exe` does.
- **Staging memory in blocks of 16 MB** (`pool.rs`), not 64, so an empty kept block costs a quarter.
- **The memory log names our own blocks from 1 MB on** (`copystat.rs`). Before, only those of 32 MB
  and more, which left 555 MB without a name.
- **The sound decoder's thread goes ahead of the game's workers** (`audio.rs`, after
  [MiniVI](https://github.com/Androtim/MiniVI/pull/370), GPL-3.0). Not measured on its own.
- **SSE4a instructions replaced at their first fault** (`console_insn.rs`). `extrq` and `insertq`
  were emulated in an exception handler on every pass; now 0 faults a second.
- **The sound's pace in the log, and Opus off the mixer's thread** (`VICTORY_APU_ASYNC`, ReVIctory's own since 0.4.0,
  which also convolves on a thread of its own). See [Known problems](#known-problems).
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
  by ramc1312; ReVIctory 0.5.0 has it too). Not run yet. Both are another set of translations and need `-Shaders` and
  `-WarmAll` with the same `-More`.
- **The game's detail distances held** (`VICTORY_LOD_SCALE`, `VICTORY_SMALL_CULL`,
  `VICTORY_VEHICLE_LOD_BIAS`, `VICTORY_WORLD_DIST_SCALE`, `detail.rs`, off, in ReVIctory itself now; the places in the game
  were found by ToLIManl's VIctory-Hydra ecbd78be7, and that they must be held by itsachudknocklife's
  VIctory-xmem df5e808). No gain in the first room, which has little to cut. Not tried on a street.
- **A list of views that fits** (`VICTORY_VIEW_HEAP=small`, on in the script, `descriptor/host.rs`). The processor writes
  the list of views, so the driver wants it in the part of the card's memory the processor can write,
  256 MB without Resizable BAR. A list of 128 MB did not fit there with the rest and lay in the PC's
  memory. Half as large it fits, and the frame is 3 to 4 ms shorter. It is another set of translations
  (`-Shaders`, then `-WarmAll`). The log says where each list lies.
- **Memory that sleeps** (`VICTORY_ASK_SLEEP=1`, on in the script, `watch/quiet.rs`). Memory the game has not written for
  2 seconds is made read-only and Windows is not asked about it until a write wakes it. Two tests write
  from four threads while it sleeps and wakes, and no write is lost.
- **Branches the whole group takes** (`VICTORY_UNIFORM_BRANCH=1`, on in the script, `emit/lower.rs`). The Xbox's
  compute shaders have jumps that 32 or 64 threads take as one. The translation now says so, with
  `WaveActiveAnyTrue`. AMD's compiler then needs half the instructions for the worst program. It is another set
  of translations (`-Shaders`, then `-WarmAll`).
- **Writes beside the guards** (`VICTORY_STORE_BESIDE=1`, on in the script, `titlewrite.rs`, ReVIctory's own in 0.5.0). A single write of the
  game that faults is done through a second view of the page, and the guard stays.
- **Steps sorted as they come** (`VICTORY_STEP_KINDS`, on, `host.rs`). A command list's few special steps are noted
  as they are added, and nobody searches 10,000 plain ones for them: 1.45 ms of the submit thread. ReVIctory 0.3.0
  has the same idea, found on its own.
- **A lab for one frame** (`lab.rs`, `replay/`). ReVIctory's own replay of a recorded frame was repaired
  for an 8 GB card, and small test programs measure what one kind of work costs.
- **The clean-up of idle textures has a thread of its own** (`host.rs`). It held up the thread that gives
  back places in the list of views, and 51 to 295 tables a frame found none.
- **More in the log**: how much of the submit thread's time is presenting, and profiles of the
  processor's threads with function names.
- **Hitches on the frame-rate line** (`host/present.rs`). The line of every 5 seconds gave the mean frame of one
  second, which hid the drops that feel like stutter. It now ends with the longest gap between two presents since the
  line before and how many were over 50 and over 100 ms (`| worst=212.3ms, over50=4, over100=1`), overlay shown or
  not. The new fields come last, so what read the old ones reads them as before.
- **Keyboard and mouse closer to GTA V on PC**, off by default, each switch only with ReVIctory's GTA set
  (`VICTORY_KBM_GTA=1`). `VICTORY_KBM_MOUSE=1`: a left click captures the mouse, the camera reads its raw counts, and
  the wheel steps through menus. `VICTORY_KBM_DRIVE=1`: in the driver's seat `W` and `S` are gas and brake
  (`title_seat.rs`, after larp and Darner, GPL-3.0). `VICTORY_PROMPTS=keyboard`: the button hints show key caps
  (`prompts.rs`, after SovietBearz0r's in ReVIctory, GPL-3.0). The last two hold for one build of the game only;
  another gets a warning. The launcher sets none of the three yet, and I have not played with them.
- **An early start for the copies the card will read** (`VICTORY_SUBMIT_PREP=pre`, `host/prep.rs`,
  off). ReVIctory's own modes put the early work in place of the later one, and next to all of it
  was thrown away here. This one only adds to it. It gives nothing in the first room, where few
  copies are left to start early.
- **Small things**: the window is called Port Gellhorn and shows the frame rate. Scripted menu keys
  (`VICTORY_KEYS`) work in the plain build too when it is built with `--features keys`, for tests.
  ReVIctory's own start page has its name in plain text, in place of a logo and a picture in Rockstar's style.

## What didn't work

Each of these got a run of its own. The numbers are in [RESEARCH.md](RESEARCH.md), sections 9a and
9c.

| Tried | Result |
|---|---|
| `lodScale` 0.5, `grassLod` 0.4, motion blur off in `settings.xml` | No change: the console build doesn't take them |
| `VICTORY_OUTPUT=1280x720` | The game divides by zero when the world loads: its upscaler has tables for 1080p only |
| Windows of title memory on a 1 MiB grid | 4,370 MB of copies over 2,402 MB of memory, and the device was lost at the limit on shared memory |
| Other quality levels | In the first room 39.2 ms a frame with the console's own, 39.2 one step lower, 39.4 one step higher. Global light above 2, or ambient lighting above 3, and the game stops at start |
| Windows of title memory in the card's memory, without packed textures | 101 to 104 % of the card's budget and 3 to 4 frames a second. With packed textures it works and is the default |
| Copies of the game's memory cut to the length the game gives | 1.2 GB less and a card that idles more, but 4,700 copies instead of 803: 17.3 frames a second for 19.2 |
| Texture pool at 1,536 MB | The story's loading screen holds 2.1 to 2.7 GB of textures. At 1,536 MB the game loads and drops the same ones without end (2,350 batches a second), which I first took for a stuck menu |
| Texture pool at 3,072 MB while loading, 1,536 MB in play | Loads in ten seconds, then 17 to 20 frames a second in the cutscene. But the diner scene is never shown: its voices play over the prison cell. In the cell itself 48.5 to 51 ms a frame against 52 to 54 in seven of seven pairs, with about 5 % fewer draws and no sunlight on Lucia |
| A sixteenth of the texture changes the game makes a frame | 14 to 19 frames a second in the cutscene, with the wrong clothes on Lucia and walls missing in the cell. A sixteenth of the bytes alone: 6 to 18, as without |
| Frame generation on a compute queue | The card's driver closes the game when the world starts, both times |
| 960x540 rendered | 19.0 to 19.9 frames a second for 18.1 to 18.5, and a coarser picture |
| Four light passes in every second frame | 1.3 to 3.1 ms a frame, not kept: lights drawn half as often can flicker |
| The ray-tracing preparation left out, no waits between the card's jobs, larger groups of work, the card's memory line at 62 % | Nothing, or mostly under 1 ms |
| Meltdown and Spectre mitigations off in the kernel | The submit thread 54 to 59 ms against 56 to 59: nothing, so they belong back on |
| `VICTORY_ASK_SPREAD`, `VICTORY_SUBMIT_PREP`, `VICTORY_JOIN_BARRIERS_MORE`, `VICTORY_LIST_PRIORITY`, `VICTORY_TITLE_FREE`, `VICTORY_ASK_NORESET`, `VICTORY_JOIN_BORROW`, `VICTORY_LANE_CORE`, `VICTORY_LAND_HELPER`, `VICTORY_ASK_NEAR`, `VICTORY_LANE_PRIORITY`, `VICTORY_UNDER_WIDE`, `VICTORY_BATCH_PFP`, `VICTORY_ASK_EARLY` | Nothing, or a few ms worse, in the room. Most tried again with room on the card: the same |
| Only windows of the game's memory in place (`VICTORY_INPLACE=1`) | Nothing; with the game's buffers too (`2`) it is 13 % |
| Constants copied as a whole instead of read in place | 15.7 frames a second in the cell for 18.8 |
| 256 spare snapshot buffers instead of 64 | 18.4 for 18.8: nothing |
| The card kept awake between jobs | 19.0 for 19.1: nothing |
| A build from a recorded run (profile-guided) | 21.1 to 22.1 for 21.1 to 21.9: nothing |
| `VICTORY_KILL_CONTINUE` (killed pixels run on as helpers, after kyle41313's change in VIctory-xmem) | No difference to see in the bar, the cell or its window. Off |
| `victory replay` for the card's time, as it came | It needed 8.6 to 9.5 GB of card memory for one frame, over an 8 GB card's budget. With one list of views (`VICTORY_REPLAY_ONE_HEAP=1`) it fits, and it is the lab of [RESEARCH.md](RESEARCH.md) section 11 |
| The game's memory on the card instead of read where it lies (`VICTORY_INPLACE=0`, or only its windows: `VICTORY_INPLACE_WINDOWS=0`) | In the lab the card's work falls from 33.7 to 30.9 ms. In the game the submit thread then needs 27 to 30 ms a frame for 19 to keep the copies current, and the frame stays the same or gets 0.9 ms worse |

## Frame generation

From release 0.6.0, **F11** in the game turns larp's frame generation on and off: on at the setting it had last (2x
the first time), off again, saved as F10 saves it, with a line at the top of the picture for two seconds. It needs an
upscaler, as larp's frame generation does; with the upscaler off, F11 says so and changes nothing, and so it does
when the variable `LARP_FRAME_GENERATION` fixes it (the launcher never sets it). F10's Picture page still has every
frame generation setting, and the launcher's Video page sets it for the next start. In the city F11 took FSR frame
generation to 48.5 to 49.0 pictures a second shown, from about 25.

Release 0.10.0 paces those pictures itself. Up to 0.9.0 every picture went on the graphics queue behind all the game
had sent, so the game's own picture often reached the screen a refresh before the made one, which then took its
place: of about 54 pictures presented a second only 22 to 43 showed, 71 ms apart at the 90th percentile. Now the
pictures are shown from a high-priority queue of Port Gellhorn's own, each at its step: 58 to 61 shown a second, none
lost, 19.3 ms apart in the middle and 26.0 at the 99th percentile (FSR 2x in the city, 155 Hz window, RX 7600). No
NVIDIA, Intel or AMD driver files are added: it is the same FSR, shown at the right time. Not tried yet: NVIDIA and
Intel cards, DLSS frame generation, 3x and up, exclusive fullscreen.

What follows is from the ReVIctory engine, up to release 0.2.0.

ReVIctory's own FSR frame generation now runs with the Series S profile too (ReVIctory does it itself since 0.4.0;
before that its PR #11 was applied here), with the HUD kept out of the made frames: `-Fsr4K quality -FrameGen`. In run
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

On release 0.6.2 (larp):

- **About 25 frames a second rendered** standing in the city, not 30; about double shown with frame generation. On
  this PC the game's own job threads hold the frame, not the card (RESEARCH.md, section 13).
- **The first start takes about 23 minutes** at the game's menu while larp makes every pipeline. It came again on
  0.4.0 even with 0.3.x's cache, as the new engine's shaders were new to it and to AMD's driver; 0.5.0 to 0.6.2 keep
  0.4.x's cache. Later starts take well under a minute. A cache made by another install can be chosen in the launcher.
- **About two seconds of wrong light** as the world first shows on AMD cards, and again after a stretch with no ray
  tracing: the dispatches that trace are held back then, as with ray tracing off, and that keeps the device. If the
  card is still lost as the world shows, there is nothing to do but play again: the launcher holds them back for ten
  seconds at the next start, and turns ray tracing off after a second time. Tell me in an issue if it gets that far.
- **Ray tracing off lights the game wrong**: rooms blown out and pink, the city's sky dark purple. It frees about
  450 MB of the card and no frame on this PC. The launcher turns it off only for a card lost twice as the world shows;
  the Video page turns it on again.
- **The Minimum and Low profiles are untried on small cards.** They lower texture detail for 4 and 6 GB cards and
  8 GB of memory, and were measured on this 8 GB card only. With 8 GB of memory the page file must hold 32 GB or more.
- **Potato is ugly on purpose**: no trees past 50 m, wires in blocks, flat textures up close. It is for PCs that run
  nothing else.
- **16 GB of RAM is tight.** The game commits about 16 GB here, more while pipelines are made. Players with 16 GB
  have seen Windows' "committed" count reach 24 GB: most of that is reserved for buffers shared with the card and never
  sits in RAM, and the log of a 32 GB PC holds steady at 9 to 10 GB in use, so it is no leak. It needs room in the
  page file: leave its size to Windows, or give it 32 GB. Close the browser and anything else that holds memory.
- **Lost devices.** The one seen here at world entry on AMD cards (0x887A0006) came back now and then after 0.3.3's
  fix; 0.5.0's hold kept it away in 8 boots of 8. On NVIDIA cards
  the driver keeps the game's compiled shaders in a heap of 512 MiB, which they outgrow after some minutes of play
  (0x887A0005). From 0.4.1 the launcher's Play page shows that heap on NVIDIA cards, and **Set it to … MiB** has
  larp write 2048 MiB (1024 on cards with 10 GB or less) into a driver profile for `larp.exe` only, after Windows
  asks you; **Back to the driver's own** deletes that profile. It is larp's own `larp.exe nv-profile`. If the game
  still closes with a lost device, the launcher's **Report a problem** makes a zip for an issue, with the last three
  logs; look into it before you send it.
- **Measured on this PC only.** Players run it on other PCs; their numbers and faults are welcome as issues.

On release 0.2.0's engine (ReVIctory 0.5.0), kept for the record:

- **About 27 frames a second rendered** in the first room, 24 to 28 in the city standing still and 8 to 16 in the
  prologue's cutscene, not 30; about double shown only with frame generation.
- **Drops and hitches in the city** make it feel like stutter even where the middle frame holds. I am counting them
  now.
- **The game can still close.** In about 100 minutes of the city on the 0.5.0 engine, before the crash guards went
  in, it ended three times: one hang ended by the game's own watchdog, the kind the guards are for, and two lost
  devices (0x887A0007), not explained yet. With the guards, one 15-minute run standing in the city ended without
  an error; that is not a long play yet.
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
  In the city's interiors it is wrong: too bright or black, because every ray misses there and the stand-in adds
  no light. I am tuning it there.
- **Dark speckles** show in places, and the owner still sees them. The pictures of the cutscene and
  the first room have none at half size, so nothing here can tell yet whether `VICTORY_BVH_MISS=1`
  removes them. With the ray-tracing preparation left out, the room's walls fill with such specks.
- About 280 draws a frame are left out in the test room. They are the ray-tracing structure
  builder's stages, which is off, so nothing is missing from the picture for it.
- **A place seen for the first time stutters** until a warm has made its pipelines, and entering
  a new room drops the frame rate for some seconds before it settles.
- Everything [ReVIctory lists](https://github.com/ReTerryDavis/ReVIctory#status) for itself.

## Credits

From release 0.3.0 all of the engine is [larp](https://github.com/gamingwithhomie/larp)'s, by the people its README
names, with AMD's FSR. Up to release 0.2.0 all of the layer was
[ReVIctory](https://github.com/ReTerryDavis/ReVIctory)'s, which is a fork of
[VIctory](https://github.com/Marvisak/VIctory) by Marvisak and builds on the people its README
names. [VIctory-xmem](https://github.com/lobomfz/VIctory-xmem),
[WelcomeToVice](https://github.com/oliedevofc/WelcomeToVice) and
[MiniVI](https://github.com/Androtim/MiniVI), [LucVIa](https://github.com/Lkxex/LucVIa),
[Darner](https://codefloe.com/TrustNo1/Darner),
[VIctory-AMD-UM](https://github.com/MTrv0/VIctory-AMD-UM) and
[victory-low-end](https://github.com/caiocpl/victory-low-end) were read as references, and the list
[awesome-gta6-reverse-engineering](https://github.com/Ahmet-Dedeler/awesome-gta6-reverse-engineering)
led to some of them. [Sherlock](https://discord.com/users/605865353494659108) reported the random crashes on an
RX 7600S laptop and found the settings that held the game together there; from release 0.10.0 the launcher turns them
on by itself after a crash, and laptop cards no longer get the desktop RX 7600's own settings. Parts after other forks name theirs in
[What the patch changes](#what-the-patch-changes), all GPL-3.0. The patch
and the measurements here were made with [Claude Code](https://claude.com/claude-code).

## License

GPL-3.0-or-later, as larp and ReVIctory. See [LICENSE](LICENSE).
