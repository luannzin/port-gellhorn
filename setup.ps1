# Makes larp\ from larp's channel for AMD cards at the commit the launcher pins, applies patches\larp-rx7600.patch when
# it holds anything, fetches Microsoft's D3D12 Agility SDK from nuget.org and AMD's FSR files from ReVIctory's
# repository, and builds the release profile. The launcher's Build does the same steps.
#   .\setup.ps1
# Needs git, rustup and the Visual Studio Build Tools ("Desktop development with C++" with its Windows SDK: larp's build
# compiles its replacement shaders with the SDK's dxc).
# Safe to run again: each step is skipped when it is already done.
# Every download that is not source code must have the SHA-256 below and its maker's signature, or nothing is put in
# place. No file of NVIDIA's is fetched: larp's source at this commit has none, and nothing here asks for one.
$root = $PSScriptRoot
$larp = Join-Path $root 'larp'
$commit = 'dfb857461bb539e645abc4ef4e2f17bf2c0bb257'
$patch = Join-Path $root 'patches\larp-rx7600.patch'
$agility = '1.621.0'
$fsr = '2.4.0'
$fsrFrom = 'https://raw.githubusercontent.com/ReTerryDavis/ReVIctory/44406e7aafc7b2185bd691c17f81d053223223b9/bin/fidelityfx-2.4.0'
# The same as in launcher\src\engine.rs; a test there holds the two equal.
$hashes = @{
    'D3D12Core.dll' = '156098a8827828f378fc62d1a148b44cd062429e7dec14f109540f7b5b2048df'
    'd3d12SDKLayers.dll' = 'c88965578df1e99c12beb178c77aee0c0359c85f0f50e506cb08afe12ec10cdd'
    'LICENSE.txt' = '30ff9c2bbc8c30557785e9c4858eb445374ced643eaa6f7c9f49ef64a90ae689'
    'amd_fidelityfx_framegeneration_dx12.dll' = 'e6843252f58b0341a0d80f6a20bc0d840643ee95bc48c22cac08745344577bb6'
    'amd_fidelityfx_loader_dx12.dll' = 'e2191d3c0828be45eb8affd4e3ec0378f2293adc345b772a7170edcf3b021ecb'
    'amd_fidelityfx_upscaler_dx12.dll' = 'aad4fccccb29084a655f9a4f9f613bd22c8c03fb4a0f8840148cc6543b4ccace'
}

# True when each file has its hash and, if it is a DLL, the signature of $maker. Says what is wrong otherwise.
function Test-Files($files, $maker) {
    foreach ($file in $files) {
        $name = Split-Path $file -Leaf
        if ((Get-FileHash $file -Algorithm SHA256).Hash.ToLower() -ne $hashes[$name]) {
            Write-Host "$name is not the file it should be; nothing was installed."
            return $false
        }
        $signature = Get-AuthenticodeSignature $file
        if ($name -like '*.dll' -and ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch "O=$maker")) {
            Write-Host "$name is not signed by $maker; nothing was installed."
            return $false
        }
    }
    return $true
}

if (-not (Test-Path (Join-Path $larp '.git'))) {
    git clone -c core.longpaths=true https://github.com/gamingwithhomie/larp $larp
    if ($LASTEXITCODE -ne 0) { Write-Host 'The clone failed. If the repository is gone, any copy of that commit works.'; exit 1 }
    git -C $larp checkout --quiet $commit
    if ($LASTEXITCODE -ne 0) { Write-Host "Commit $commit is not in the clone."; exit 1 }
}

# Empty while this repository changes nothing in larp. Applied already when it comes off cleanly in reverse.
if ((Get-Item $patch).Length -gt 0) {
    git -C $larp apply --reverse --check $patch 2>$null
    if ($LASTEXITCODE -ne 0) {
        git -C $larp apply $patch
        if ($LASTEXITCODE -ne 0) { Write-Host 'The patch does not apply: larp\ is not at the commit it was made on, or has other changes.'; exit 1 }
        Write-Host 'Patch applied.'
    }
}

Push-Location $larp
cargo build --locked --release -p larp
$built = $LASTEXITCODE
Pop-Location
if ($built -ne 0) { exit $built }
$release = Join-Path $larp 'target\release'

# Windows 10's own Direct3D 12 stops at shader model 6.5. larp.exe loads the one in D3D12\ beside it instead.
$dlls = Join-Path $release 'D3D12'
if (-not (Test-Path (Join-Path $dlls 'D3D12Core.dll'))) {
    $tmp = Join-Path $env:TEMP "d3d12-agility-$agility"
    New-Item -ItemType Directory -Force $tmp | Out-Null
    $zip = Join-Path $tmp 'package.zip'
    Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/$agility/microsoft.direct3d.d3d12.$agility.nupkg" -OutFile $zip -UseBasicParsing
    Expand-Archive $zip -DestinationPath (Join-Path $tmp 'x') -Force
    $files = 'D3D12Core.dll', 'd3d12SDKLayers.dll' | ForEach-Object { Join-Path $tmp "x\build\native\bin\x64\$_" }
    if (-not (Test-Files $files 'Microsoft Corporation')) { exit 1 }
    New-Item -ItemType Directory -Force $dlls | Out-Null
    Copy-Item $files $dlls
    Write-Host "Agility SDK $agility is in $dlls."
}

# larp.exe finds AMD's upscaler and frame generation in fsr\ beside it.
$fsrDir = Join-Path $release 'fsr'
if (-not (Test-Path (Join-Path $fsrDir 'amd_fidelityfx_loader_dx12.dll'))) {
    $tmp = Join-Path $env:TEMP "fidelityfx-$fsr"
    New-Item -ItemType Directory -Force $tmp | Out-Null
    $names = 'LICENSE.txt', 'amd_fidelityfx_framegeneration_dx12.dll', 'amd_fidelityfx_loader_dx12.dll', 'amd_fidelityfx_upscaler_dx12.dll'
    $files = foreach ($name in $names) {
        $file = Join-Path $tmp $name
        Invoke-WebRequest "$fsrFrom/$name" -OutFile $file -UseBasicParsing
        $file
    }
    if (-not (Test-Files $files 'Advanced Micro Devices')) { exit 1 }
    New-Item -ItemType Directory -Force $fsrDir | Out-Null
    Copy-Item $files $fsrDir
    Write-Host "FSR $fsr is in $fsrDir."
}

# The build compiles the replacement shaders into target\shader-replace; larp.exe in target\release looks beside itself.
Copy-Item -Recurse -Force (Join-Path $larp 'target\shader-replace') $release

Write-Host ''
Write-Host 'Built. Play with the launcher, or by hand from a console, with the game closed:'
Write-Host "  `$env:LARP_SKIP_INTRO = '1'; & '$release\larp.exe' run <game_scarlett_master.exe> --execute --console series-s"
Write-Host '  The other values of presets\larp-rx7600.txt go the same way.'
