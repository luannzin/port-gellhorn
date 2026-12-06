# Makes base\ from ReVIctory at the commit the patch was made on, applies patches\rx7600.patch,
# fetches Microsoft's D3D12 Agility SDK from nuget.org and builds the release profile.
#   .\setup.ps1 -Game 'D:\path\to\the\folder\with\game_scarlett_master.exe'
# Needs git, rustup and the Visual Studio Build Tools ("Desktop development with C++").
# Safe to run again: each step is skipped when it is already done.
param(
    [string]$Game
)
$root = $PSScriptRoot
$base = Join-Path $root 'base'
$commit = '44406e7aafc7b2185bd691c17f81d053223223b9'
$patch = Join-Path $root 'patches\rx7600.patch'
$agility = '1.621.0'

if (-not (Test-Path (Join-Path $base '.git'))) {
    git clone -c core.longpaths=true https://github.com/ReTerryDavis/ReVIctory $base
    if ($LASTEXITCODE -ne 0) { Write-Host 'The clone failed. If the repository is gone, the patch still applies to any copy of that commit.'; exit 1 }
    git -C $base checkout --quiet $commit
    if ($LASTEXITCODE -ne 0) { Write-Host "Commit $commit is not in the clone."; exit 1 }
}

# NVIDIA's Streamline files of that commit stay out of this build; the patch leaves their deletion to here.
Remove-Item -Recurse -Force (Join-Path $base 'bin\streamline') -ErrorAction SilentlyContinue

# Applied already when it comes off cleanly in reverse.
git -C $base apply --reverse --check $patch 2>$null
if ($LASTEXITCODE -ne 0) {
    git -C $base apply $patch
    if ($LASTEXITCODE -ne 0) { Write-Host 'The patch does not apply: base\ is not at the commit it was made on, or has other changes.'; exit 1 }
    Write-Host 'Patch applied.'
}

# Windows 10's own Direct3D 12 stops at shader model 6.5. victory.exe loads this one instead.
$dlls = Join-Path $base "bin\agility-$agility"
if (-not (Test-Path (Join-Path $dlls 'D3D12Core.dll'))) {
    $tmp = Join-Path $env:TEMP "d3d12-agility-$agility"
    New-Item -ItemType Directory -Force $tmp | Out-Null
    $zip = Join-Path $tmp 'package.zip'
    Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/$agility/microsoft.direct3d.d3d12.$agility.nupkg" -OutFile $zip -UseBasicParsing
    Expand-Archive $zip -DestinationPath (Join-Path $tmp 'x') -Force
    $files = 'D3D12Core.dll', 'd3d12SDKLayers.dll' | ForEach-Object { Join-Path $tmp "x\build\native\bin\x64\$_" }
    foreach ($signature in Get-AuthenticodeSignature $files) {
        if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation') {
            Write-Host "$($signature.Path) is not signed by Microsoft; nothing was installed."
            exit 1
        }
    }
    New-Item -ItemType Directory -Force $dlls | Out-Null
    Copy-Item $files $dlls
    Write-Host "Agility SDK $agility is in $dlls."
}

$config = Join-Path $base 'victory.toml'
if ($Game -and -not (Test-Path $config)) {
    Set-Content -Path $config -Encoding utf8 -Value "[paths]`ngame_dir = '$Game'`n`ntest_titles = []"
}

Push-Location $base
cargo build --locked --release -p victory
$built = $LASTEXITCODE
Pop-Location
if ($built -ne 0) { exit $built }

Write-Host ''
Write-Host 'Built. From base\, in this order (the game closed for the first two):'
Write-Host '  .\scripts\play-rx7600.ps1 -Shaders      translate the shaders, about 6 minutes'
Write-Host '  .\scripts\play-rx7600.ps1 -WarmAll      make the pipelines earlier runs recorded'
Write-Host '  .\scripts\play-rx7600.ps1 -Exe <game_scarlett_master.exe> -Log -SkipIntro'
