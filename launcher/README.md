# Port Gellhorn launcher

One program, `port-gellhorn.exe`, that gets a Windows PC ready to run your own copy of the game, keeps its settings
and saves, and starts it. In English and Portuguese.

![The page "Play" of the launcher](pictures/play.png)

Official download: https://github.com/luannzin/port-gellhorn/releases. Port Gellhorn never gives you the game. Any
site, video or chat that offers "GTA VI for PC" with this name is fake.

## The first time

Four steps, one page each. Every step that is done stays done: you can close the window, or lose power, and it goes on
from there.

| Step | What happens | How long |
|---|---|---|
| Your PC | Shows what the game needs and what your PC has. Changes nothing | A moment |
| Game | You show where your copy is (`game_scarlett_master.exe`, version 1.0.2.1). It is only read | A moment |
| Engine | Downloads the ready-made engine, larp (`larp.exe`), and checks it. Or builds it on your PC from its source code, if you prefer that | Minutes. Building: not timed yet for larp, longer when tools are missing |
| First play | Slow, and that is normal: at the game's menu larp prepares everything the card needs to draw, and keeps it | Not timed yet |

The test PC has an RX 7600, a processor with 28 threads and 16 GB of memory. A smaller PC needs longer. A PC that
played with ReVIctory, the engine before larp, gets only the Engine step again, and its saves come along as copies on
the first play (see "Where things are").

## The pages

- **Play.** What is ready, how much memory is free, and the button. The window closes while you play, because the game
  needs the memory. A small process without a window stays, backs up your saves before and after, and opens the
  launcher again when the game ends.
- **Video.** Screen, the console the game sees, upscaler, FSR version, frame generation, frame limit. Those with F10
  beside them can also be changed in the game, in larp's menu that F10 opens; both write larp's `settings.ini`.
- **Controls.** Keyboard and mouse, or the gamepad first, and which key does what.
- **Saves.** Backups before and after each play, backups with a name, restore, undo, zips in and out, and other
  ports' saves found on this PC and brought in with one button (or from any folder picked). No save
  states: Windows cannot store and rebuild a running program.
- **Logs.** The last 10 logs, and one button that makes a report. The report is a zip on your disk with names and
  folders taken out. It goes nowhere unless you send it. Look into it first.
- **Updates.** The launcher's version, the engine's, the way back to the engine before, and the shader cache.

The shader cache is what the long first play makes: about 2.5 GB in 125,000 files, in larp's folders `shaders`,
`pipelines`, `images` and `dstorage`. Its section, on the First play step and on Updates, shows the folder, its size
and the free space of its disk. "Change folder…" opens Windows' folder picker. A folder that holds a cache already, from
another install for example, is used as it is, and nothing is copied. An empty one takes your cache, or a new empty
one. Only larp's four folders go along, never other files. From larp's own place a move on the same disk renames
them; onto another disk it copies every file and only then deletes the old ones. From a folder you chose, a move copies
and the old folder stays as it is, as another install may use it. A move that fails, that you stop, or that finds the
game started leaves the old cache in use. The launcher refuses a folder in the game's folder, in larp's saves
(`%LOCALAPPDATA%\larp\data`) or in its own folder, a whole disk, a network folder, one it cannot write, one inside the
cache, one with other files in it, and a cache with other files beside it. It warns when the disk has under 5 GB free.
AMD's driver keeps a cache of its own, `%LOCALAPPDATA%\AMD\DxcCache`; the launcher never touches it.

Everything works with the keyboard alone: Tab and Shift+Tab move, Space or Enter presses, Page Up and Page Down scroll.
Nothing moves when Windows' animations are off.

## What it may download

| What | From | How it is checked |
|---|---|---|
| The ready-made engine | This repository's release of the same version | The owner's Ed25519 signature on a list with the version, and the size and SHA-256 of the zip and of every file in it |
| D3D12 Agility SDK 1.621.0, which the engine needs | Microsoft, nuget.org | Fixed SHA-256 of the two DLLs |
| A newer launcher | This repository's releases | The owner's Ed25519 signature, size, SHA-256, newer versions only |

Only when the engine is built on your PC:

| What | From | How it is checked |
|---|---|---|
| larp's source code | `github.com/gamingwithhomie/larp`, one fixed commit of its channel for AMD cards | The commit's id is a fingerprint of all that is in it |
| AMD's FSR 2.4.0 files (upscaler, frame generation, loader, license) | ReVIctory's repository at one fixed commit, `raw.githubusercontent.com` | Fixed SHA-256 of each file, and AMD's signature on each DLL |
| Rust libraries for the build | crates.io, fetched by cargo | `Cargo.lock` has the SHA-256 of each (`--locked`) |
| The Rust version the source names, only when missing | rust-lang.org, fetched by rustup | rustup's own SHA-256 list |
| Git, Rust, Visual Studio Build Tools, only when missing | Microsoft's winget, in its own window, when you press Install | winget's own checks; it asks you first |

Either way, Microsoft's and AMD's DLLs must carry their signatures, the new engine must answer before it is used, and
the one before is kept: Updates has a button that goes back to it when it is of this launcher's version. The game
starts only with the engine of this launcher's version, because its settings are for that engine: when an update of the
launcher brings a new engine, the Engine step comes back first. The button for AMD's drivers opens AMD's page in your browser.

A launcher built without the owner's key (see "Make a release") cannot check a signature. It looks for no updates and
no ready-made engine, and builds the engine on your PC.

No file of NVIDIA's is ever fetched or packed: larp's source at that commit has none, the build takes only its own
files and the two lists above, `package.ps1` stops at one, and the launcher refuses a package that lists one.

It never searches for, links to or downloads game files. It does not run as administrator, changes no Windows setting,
loads no other people's DLLs and sends nothing. The game gets a short list of environment variables and not all of
your PC's, and larp loads no mods (`LARP_NO_MODS=1`).

## Where things are

| Folder or file | What |
|---|---|
| `%LOCALAPPDATA%\larp` | What the engine keeps: saves and settings (`data\7952987A`), and its shader cache (`cache`) unless you chose another folder for it |
| The shader cache | `%LOCALAPPDATA%\larp\cache`, or the folder `cache_dir` in `gellhorn.txt` names. The launcher gives it to larp as `LARP_CACHE_DIR` |
| `%LOCALAPPDATA%\larp\data\7952987A\settings.ini` | Settings shared with larp's menu in the game (F10) |
| `%LOCALAPPDATA%\revictory\gellhorn.txt` | The launcher's own settings |
| `%LOCALAPPDATA%\revictory\logs` | The game's logs: what larp printed |
| `%LOCALAPPDATA%\revictory\data` | ReVIctory's saves, left as they were |
| `%LOCALAPPDATA%\port-gellhorn` | The source, the engine, backups, reports, downloads |

On the first play with larp, ReVIctory's `saves` and `storage` are copied into larp's folder, only when larp has none
yet. Nothing of ReVIctory's is moved or deleted, and its `settings.ini` and `temp` stay out, as they mean other things
to larp. It happens once (`carried-from-revictory.txt` beside them says so), so saves you clear in larp do not come
back.

To remove it all, delete `port-gellhorn.exe` and these three folders, and the shader cache if you put it elsewhere.
**Your saves are in them.** Nothing is in the registry.

## Check a download

```powershell
Get-FileHash .\port-gellhorn.exe            # compare with the SHA-256 on the release page
gh attestation verify .\port-gellhorn.exe -R luannzin/port-gellhorn
.\port-gellhorn.exe --version               # the version and the file's own SHA-256
```

Windows may say that it does not know the program. It says that of every program without a paid certificate, and this
one has none.

## Build it

Rust (the version is in `rust-toolchain.toml`) and Visual Studio Build Tools with C++. In this folder:

```powershell
cargo test --locked
cargo build --locked --release              # target\release\port-gellhorn.exe
```

The tests use folders of their own and a fake engine (`examples\fake_larp.rs`). They never start the game or touch
real saves. One test looks up every name in `..\presets\larp-rx7600.txt` in larp's source at `COMMIT`, in a checkout
named by `PORT_GELLHORN_LARP` or the `larp\` that `..\setup.ps1` makes, and is skipped without one.

Three tests are left out unless you ask for them. Two check a release ("Make a release"). One builds the engine for real,
as on a player's PC, in an empty folder with a short path, and leaves it there:

```powershell
$env:REAL = 'C:\some\empty\folder'
cargo test --locked a_real_build -- --ignored --nocapture
```

When the engine moves to another larp commit, these change together, and a test fails when one is forgotten:
`COMMIT`, `AGILITY`, `FSR` and their files' SHA-256 in `src\engine.rs`, the same in `..\setup.ps1`,
`..\patches\larp-rx7600.patch` and `..\presets\larp-rx7600.txt`.

To look at the pages without touching anything of yours, give it another folder in the place of `%LOCALAPPDATA%`:

```powershell
port-gellhorn.exe --home C:\some\empty\folder
```

A debug build also has `--shots FOLDER`: it saves a picture of each page in both languages and closes. `--narrow` takes
them in the smallest window. How the pages should look is in `DESIGN.md`.

## Make a release

For the owner, in Windows PowerShell. Every line is one command, and the steps 3 to 7 stay in one window. Where the
version is `0.1.0`, put yours. Only the steps 1 and 5 need the private key, `gellhorn-key.pem`. It is in your user folder
here; put its path if it is elsewhere.

1. Once, and done for this repository: make the key pair. Keep `gellhorn-key.pem` safe, with a copy, and never upload it.
   Without it, no launcher that is out there accepts an update any more. The first line does not replace a key that is
   there:

   ```powershell
   if (Test-Path "$HOME\gellhorn-key.pem") { 'There is a key already.' } else { & "C:\Program Files\Git\usr\bin\openssl.exe" genpkey -algorithm ed25519 -out "$HOME\gellhorn-key.pem" }
   & "C:\Program Files\Git\usr\bin\openssl.exe" pkey -in "$HOME\gellhorn-key.pem" -pubout -outform DER -out "$HOME\gellhorn-public.der"
   ([IO.File]::ReadAllBytes("$HOME\gellhorn-public.der")[-32..-1] | % { '0x{0:x2}' -f $_ }) -join ', '
   ```

   The last line prints 32 numbers. They must be those of `KEY` in `src\update.rs`.
2. Set the version in `Cargo.toml`, run `cargo check` here so that `Cargo.lock` has it too, commit, and push a tag with
   the same version. GitHub builds the launcher (about 15 minutes) and makes a **draft** release, which only you see. It
   refuses a tag while `KEY` is missing: that launcher could never update itself.

   ```powershell
   git tag v0.1.0
   git push origin v0.1.0
   ```

3. Build the engine from that tag in a new folder, and pack it (about 15 minutes). The folder is not inside your Windows
   profile, because the engine keeps the path of its source and would give away your account's name:

   ```powershell
   git clone --branch v0.1.0 https://github.com/luannzin/port-gellhorn C:\pg-release
   cd C:\pg-release
   $env:RUSTFLAGS = "--remap-path-prefix=$HOME=."
   powershell -NoProfile -ExecutionPolicy Bypass -File setup.ps1
   Remove-Item Env:RUSTFLAGS
   powershell -NoProfile -ExecutionPolicy Bypass -File launcher\package.ps1 -Release larp\target\release
   cd launcher\target\package
   ```

   `package.ps1` stops when `larp\` is not the pinned commit with exactly this repository's patch on it, when the
   program is older than its source or has your account's name in it, when AMD's files are not the pinned ones or a DLL
   lacks AMD's signature, or at any file of NVIDIA's. Microsoft's DLLs are not packed: the launcher gets them from
   Microsoft.
4. Get the draft's files beside them, check that GitHub made the launcher from this repository, and write what is new into
   the line `notes=` of `update.txt`, in one line. Save and close:

   ```powershell
   gh release download v0.1.0 -R luannzin/port-gellhorn
   gh attestation verify port-gellhorn.exe -R luannzin/port-gellhorn
   notepad update.txt
   ```

5. Sign both lists:

   ```powershell
   & "C:\Program Files\Git\usr\bin\openssl.exe" pkeyutl -sign -rawin -inkey "$HOME\gellhorn-key.pem" -in update.txt -out update.sig
   & "C:\Program Files\Git\usr\bin\openssl.exe" pkeyutl -sign -rawin -inkey "$HOME\gellhorn-key.pem" -in engine-manifest.txt -out engine-manifest.sig
   ```

6. Let the launcher's own code check it all, as on a player's PC. It must say `2 passed`. If not, publish nothing:

   ```powershell
   $env:PACKAGE = "$PWD"
   cd C:\pg-release\launcher
   cargo test --locked -- --ignored what_
   ```

7. Put the engine on a release of its own, `engine-v0.1.0`, then the signed update list into the draft, and publish it.
   The launcher looks for the engine only on the engine release of its own version, so that must be there before the
   last line. The version's release, the one players see, keeps only the launcher and its update list. Write what is
   new into `notes.md` first; every release ends with the guide to download and install, in English and Portuguese
   (`.github\release-install.md`):

   ```powershell
   gh release create engine-v0.1.0 (Get-Item target\package\* -Exclude port-gellhorn.exe, update.txt, update.sig).FullName --prerelease --target (git rev-parse 'v0.1.0^{commit}') --title "Engine of 0.1.0 (the launcher downloads it)" --notes "Nothing to download here: the launcher gets these files by itself. Players: https://github.com/luannzin/port-gellhorn/releases/latest/download/port-gellhorn.exe" -R luannzin/port-gellhorn
   gh release upload v0.1.0 target\package\update.txt target\package\update.sig --clobber -R luannzin/port-gellhorn
   [IO.File]::WriteAllLines("$PWD\notes-all.md", (Get-Content notes.md, ..\.github\release-install.md -Encoding utf8))
   gh release edit v0.1.0 --draft=false --notes-file notes-all.md -R luannzin/port-gellhorn
   ```

## License and thanks

GPL-3.0-or-later, as the engine. The updater and the release workflow follow
[Deskline](https://github.com/luannzin/deskline), the look follows [echo](https://useecho.dev), both by the same owner.
Every picture is drawn by the program; nothing of Rockstar's or of the game is in it. The engine is
[larp](https://github.com/gamingwithhomie/larp) by its authors, with AMD's FSR; before it, it was
[ReVIctory](https://github.com/ReTerryDavis/ReVIctory). Typefaces: Instrument Serif, Inter and Geist Mono, under the
SIL Open Font License (`assets\fonts`).
