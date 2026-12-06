# Packs an engine that is already built, for a release of this launcher. It builds nothing, signs nothing and uploads
# nothing.
#   .\launcher\package.ps1 -Release C:\...\larp\target\release [-Out C:\some\empty\folder]
# It makes:
#   port-gellhorn-engine-<version>-win64.zip   the engine, what it needs beside it, and the licenses
#   engine-manifest.txt                        version, size and SHA-256 of that zip and of every file in it, to be signed
#   port-gellhorn-source-<version>.zip         the source it was built from: this repository, larp, the Rust libraries
#   SHA256SUMS-engine.txt                      the SHA-256 of both zips
# README.md, "Make a release", says what to do with them.
#
# It stops when the engine is not what it would say it is: another commit, other changes than the patch, a program older
# than its source, AMD's files other than the pinned ones or without AMD's signature, a file of NVIDIA's, or the name of a
# Windows account inside.
param(
    [Parameter(Mandatory = $true)][string]$Release,
    [string]$Out
)
$ErrorActionPreference = 'Stop'
# (Not above: Windows PowerShell does not know $PSScriptRoot there.)
if (-not $Out) { $Out = Join-Path $PSScriptRoot 'target\package' }

function Invoke-Git {
    $said = & git @args
    if ($LASTEXITCODE) { throw "git $args ended with $LASTEXITCODE." }
    $said
}

# What src\engine.rs has written down is what the launcher asks for.
$engineRs = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'src\engine.rs'))
function Get-Constant([string]$name) {
    $found = [regex]::Match($engineRs, "const $name`: &str =\s*r?`"([^`"]+)`"")
    if (-not $found.Success) { throw "No $name in src\engine.rs." }
    $found.Groups[1].Value
}

function Get-Sha256([string]$path) { (Get-FileHash $path -Algorithm SHA256).Hash.ToLower() }

# Line ends of Unix: what is signed is what is read.
function Set-Text([string]$path, [string[]]$lines) { [IO.File]::WriteAllText($path, ($lines -join "`n") + "`n") }

$repository = Split-Path $PSScriptRoot
$Release = (Resolve-Path $Release).ProviderPath
$larp = Split-Path (Split-Path $Release)
$version = [regex]::Match([IO.File]::ReadAllText((Join-Path $PSScriptRoot 'Cargo.toml')), '(?m)^version = "([0-9.]+)"').Groups[1].Value
$commit = Get-Constant 'COMMIT'
$agility = Get-Constant 'AGILITY'
$fsr = Get-Constant 'FSR'
# The FSR files and their SHA-256, as src\engine.rs pins them.
$fsrFiles = @{}
foreach ($pair in [regex]::Matches($engineRs, '\("([\w.]+)", "([0-9a-f]{64})"\)')) {
    if ($pair.Groups[1].Value -notmatch '^d3d12') { $fsrFiles[$pair.Groups[1].Value] = $pair.Groups[2].Value }
}
if ($fsrFiles.Count -ne 4) { throw "src\engine.rs does not pin the four FSR files with their SHA-256." }

New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).ProviderPath
if (Get-ChildItem $Out) { throw "$Out is not empty. Delete it, or give another folder with -Out." }
$work = Join-Path $Out 'work'
$stage = Join-Path $work 'engine'
New-Item -ItemType Directory $stage | Out-Null

# --- Is it what it says? ----------------------------------------------------------------------------------------------

if (Invoke-Git -C $repository status --porcelain --untracked-files=no) { throw "$repository has changes that are not committed." }
$own = Invoke-Git -C $repository rev-parse HEAD
$head = Invoke-Git -C $larp rev-parse HEAD
if ($head -ne $commit) { throw "$larp is at $head and not at $commit." }

# The commit with the patch on it, and what is really there, each as git would store it. (What the build makes, and
# Microsoft's and AMD's files, are in target\, which git leaves out.)
$patch = Join-Path $work 'larp-rx7600.patch'
[IO.File]::WriteAllText($patch, [IO.File]::ReadAllText((Join-Path $repository 'patches\larp-rx7600.patch')).Replace("`r`n", "`n"))
function Get-Tree([scriptblock]$change) {
    $env:GIT_INDEX_FILE = Join-Path $work 'index'
    try {
        Invoke-Git -C $larp read-tree $commit
        & $change
        Invoke-Git -C $larp write-tree
    } finally {
        Remove-Item Env:GIT_INDEX_FILE
    }
}
# An empty patch changes nothing, and git takes no empty one.
$tree = Get-Tree { if ((Get-Item $patch).Length) { Invoke-Git -C $larp apply --cached --whitespace=nowarn $patch } }
$there = Get-Tree { Invoke-Git -C $larp -c core.safecrlf=false add --all -- . }
if ($tree -ne $there) {
    $files = Invoke-Git -C $larp diff --name-only $tree $there
    throw "$larp is not the commit with patches\larp-rx7600.patch on it. These files differ: $($files -join ', ')"
}

$exe = Get-Item (Join-Path $Release 'larp.exe')
# Cargo writes the files that went into the program beside it.
$parts = [IO.File]::ReadAllText((Join-Path $Release 'larp.d')).Trim() -replace '^.*?\.exe: ', ''
$newer = $parts -split '(?<!\\) ' | ForEach-Object { Get-Item ($_ -replace '\\ ', ' ') } | Where-Object LastWriteTime -gt $exe.LastWriteTime
if ($newer) { throw "larp.exe is older than $($newer[0].FullName). Build it again." }

$name = Split-Path $env:USERPROFILE -Leaf
$text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($exe.FullName)).Replace("`0", '')
if ($text -match "[\\/]Users[\\/]$([regex]::Escape($name))[\\/]") {
    throw "larp.exe has the name of your Windows account in it, in paths of the build. Build it as `"Make a release`" in README.md says."
}
$text = $null

# --- What goes into the package ---------------------------------------------------------------------------------------

function Add-File([string]$from, [string]$to) {
    $target = Join-Path $stage $to
    New-Item -ItemType Directory -Force (Split-Path $target) | Out-Null
    Copy-Item $from $target
}
Add-File $exe.FullName 'larp.exe'
# (Not Microsoft's D3D12\: the launcher gets it from Microsoft.)
foreach ($file in $fsrFiles.Keys) {
    $from = Join-Path $Release "fsr\$file"
    if ((Get-Sha256 $from) -ne $fsrFiles[$file]) { throw "fsr\$file is not the one src\engine.rs pins." }
    Add-File $from "fsr\$file"
}
# What larp's build compiled beside its source, which larp.exe looks for beside itself.
$shaders = Join-Path $larp 'target\shader-replace'
foreach ($file in Get-ChildItem $shaders -Recurse -File) { Add-File $file.FullName "shader-replace\$($file.FullName.Substring($shaders.Length + 1))" }
Add-File (Join-Path $repository 'presets\larp-rx7600.txt') 'presets\larp-rx7600.txt'
Add-File (Join-Path $larp 'LICENSE') 'LICENSE.txt'

# Never one of NVIDIA's (the launcher refuses a package with one too), and every DLL is AMD's.
$nvidia = Get-ChildItem $stage -Recurse | Where-Object Name -match '^(nvngx|nvapi|dlss|streamline|sl\.)'
if ($nvidia) { throw "$($nvidia[0].Name) is NVIDIA's and never goes into the package." }
$dlls = Get-ChildItem $stage -Recurse -Filter *.dll
if (-not $dlls) { throw "No DLLs in $Release\fsr." }
foreach ($dll in $dlls) {
    $signature = Get-AuthenticodeSignature $dll.FullName
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'O="?Advanced Micro Devices') {
        throw "$($dll.Name) is not signed by AMD ($($signature.Status))."
    }
}

# The Rust libraries in the program, their licenses, and their source as crates.io has it.
Push-Location $larp
try {
    $lines = cargo tree --locked --offline -p larp -e normal --target x86_64-pc-windows-msvc --prefix none --format '{p}|{l}|{r}'
    if ($LASTEXITCODE) { throw "cargo tree ended with $LASTEXITCODE." }
    $rust = rustc --print sysroot
} finally {
    Pop-Location
}
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$crates = Join-Path $work 'source\crates'
New-Item -ItemType Directory $crates | Out-Null
$texts = [ordered]@{}
function Add-License([string]$who, $files) {
    foreach ($file in $files) {
        $text = [IO.File]::ReadAllText($file.FullName).Replace("`r`n", "`n").Trim()
        $texts[$text] = @($texts[$text]) + $who | Where-Object { $_ }
    }
}
$silent = @()
# (larp's own parts have a folder behind their version and are left out here.)
$libraries = $lines | ForEach-Object { if ($_ -match '^(\S+) v(\S+?)(?: \(proc-macro\))?\|([^|]*)\|(\S*)') { , @($Matches[1..4]) } }
foreach ($library in $libraries | Sort-Object { "$($_[0])-$($_[1])" } -Unique) {
    $who = "$($library[0])-$($library[1])"
    Copy-Item (Join-Path $cargo "registry\cache\*\$who.crate") $crates
    if (-not (Test-Path (Join-Path $crates "$who.crate"))) { throw "No $who.crate on this PC." }
    $files = Get-ChildItem (Get-Item (Join-Path $cargo "registry\src\*\$who")).FullName -Recurse -File |
        Where-Object { $_.Name -match '^(LICEN[CS]E|COPYING|COPYRIGHT|NOTICE|UNLICENSE)' -and $_.Extension -in '', '.txt', '.md' -or $_.Name -match '^LICEN[CS]E-' -or $_.FullName -match '\\fonts\\[^\\]+\.txt$' }
    if ($files) { Add-License $who $files } else { $silent += "$who`: $($library[2]), $($library[3])" }
}
Add-File (Join-Path $rust 'share\doc\rust\COPYRIGHT-library.html') 'RUST-LIBRARY-NOTICES.html'
$notices = @(
    'What is in this package besides larp (LICENSE.txt) and under which licenses.', '',
    'fsr\        AMD FidelityFX SDK: fsr\LICENSE.txt',
    'larp.exe    Rust''s standard library: RUST-LIBRARY-NOTICES.html', '',
    'The rest is other Rust libraries inside larp.exe.'
)
if ($silent) { $notices += '', 'Without a license text of their own in their package:', '' + $silent }
foreach ($text in $texts.Keys) { $notices += '', ('-' * 100), ($texts[$text] -join ', '), ('-' * 100), '', $text }
Set-Text (Join-Path $stage 'THIRD-PARTY-NOTICES.txt') $notices

$engineZip = "port-gellhorn-engine-$version-win64.zip"
$sourceZip = "port-gellhorn-source-$version.zip"
Set-Text (Join-Path $stage 'SOURCE.txt') @(
    "The source of this engine, all of it, is $sourceZip, on the same release page as this package:",
    "https://github.com/luannzin/port-gellhorn/releases/tag/v$version", '',
    "Port Gellhorn   https://github.com/luannzin/port-gellhorn   commit $own",
    "larp            https://github.com/gamingwithhomie/larp     commit $commit", '',
    'Port Gellhorn''s patches\larp-rx7600.patch is on it (it may be empty). The Rust libraries are those of Cargo.lock.',
    'Port Gellhorn''s setup.ps1 builds the engine from them.'
)
Set-Text (Join-Path $stage 'README.txt') @(
    "The engine of Port Gellhorn $version, larp. An unofficial project by fans. Rockstar Games and Take-Two have nothing to",
    'do with it. There are no game files in here: you need your own copy of the game, version 1.0.2.1.', '',
    "The Port Gellhorn launcher gets this package by itself, and Microsoft's D3D12 Agility SDK $agility from nuget.org. Without",
    "the launcher: put that SDK's two DLLs (build\native\bin\x64) into a folder D3D12 here, open PowerShell in this folder and,",
    'with the path of your copy:', '',
    '  $env:LARP_SKIP_INTRO = ''1''',
    '  .\larp.exe run ''D:\the\folder\of\your\copy\game_scarlett_master.exe'' --execute --console series-s', '',
    'The first start prepares, at the game''s menu, what the card needs and takes a while. presets\larp-rx7600.txt has the',
    'settings of one small PC (an RX 7600 with 8 GB, 16 GB of memory) and says what each one is for. Saves, settings and',
    'caches are in %LOCALAPPDATA%\larp.'
)

# --- The four files ---------------------------------------------------------------------------------------------------

Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$zip = [IO.Compression.ZipFile]::Open((Join-Path $Out $engineZip), 'Create')
$list = @()
try {
    foreach ($file in Get-ChildItem $stage -Recurse -File) {
        $path = $file.FullName.Substring($stage.Length + 1).Replace('\', '/')
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $file.FullName, $path, 'Optimal')
        $list += "file $(Get-Sha256 $file.FullName) $($file.Length) $path"
    }
} finally {
    $zip.Dispose()
}
$size = (Get-Item (Join-Path $Out $engineZip)).Length
Set-Text (Join-Path $Out 'engine-manifest.txt') (@(
        "version=$version", "commit=$commit", "patch=$(Get-Sha256 $patch)", "agility=$agility", "fsr=$fsr",
        "size=$size", "sha256=$(Get-Sha256 (Join-Path $Out $engineZip))"
    ) + $list)

# Windows' own tar, which also writes zips.
$tar = Join-Path $env:SystemRoot 'System32\tar.exe'
$source = Join-Path $work 'source'
foreach ($part in @(@($repository, $own, 'port-gellhorn'), @($larp, $tree, 'larp'))) {
    $archive = Join-Path $work "$($part[2]).tar"
    Invoke-Git -C $part[0] -c core.autocrlf=false archive --format=tar "--prefix=$($part[2])/" -o $archive $part[1]
    & $tar -xf $archive -C $source
    if ($LASTEXITCODE) { throw "tar ended with $LASTEXITCODE." }
}
& $tar -a -cf (Join-Path $Out $sourceZip) -C $source port-gellhorn larp crates
if ($LASTEXITCODE) { throw "tar ended with $LASTEXITCODE." }

Set-Text (Join-Path $Out 'SHA256SUMS-engine.txt') @(
    $engineZip, $sourceZip | ForEach-Object { "$(Get-Sha256 (Join-Path $Out $_))  $_" }
)
Remove-Item -Recurse -Force $work
Get-ChildItem $Out | Select-Object Name, Length
"Sign engine-manifest.txt next (README.md, Make a release)."
