# Moka: build and package moka-v<version>-win64.zip.
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Engine and launcher are built from this repo. The third-party runtime DLLs (D3D12 Agility SDK,
# DLSS, Streamline, FSR, SDL3, VC++ runtime) are not in the repo; they are taken from the official
# LMB package named by -LmbPackage, each one checked against that package's SHA256SUMS.txt.
# nvngx_latewarp.dll (Reflex 2 frame warp) is taken from -LatewarpDll and must match its hash.
[CmdletBinding()]
param(
    [string]$LmbPackage = 'C:\Games\LMB-0.6.3\larp-more-better-v0.6.3-universal',
    [string]$LatewarpDll = 'C:\Games\Vodka\vodka-win64\dlss\nvngx_latewarp.dll',
    [string]$LatewarpSha256 = '4CD075C1602458F731480DB39C8C84965FB15C36E77C5ECC3304A6C199A893D2',
    [string]$OutDir = '',
    [switch]$SkipBuild
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
if (-not $OutDir) { $OutDir = Join-Path $repo 'target\moka-package' }
$launcherDir = Join-Path $repo 'moka-launcher'
$version = (Get-Content (Join-Path $launcherDir 'package.json') -Raw | ConvertFrom-Json).version
$name = "moka-v$version-win64"
$triple = 'x86_64-pc-windows-msvc'

function Invoke-Checked([string]$What, [scriptblock]$Run) {
    Write-Host "== $What"
    # Windows PowerShell turns a native tool's stderr (cargo's progress) into errors under Stop.
    $ErrorActionPreference = 'Continue'
    & $Run
    if ($LASTEXITCODE -ne 0) { throw "$What failed (exit $LASTEXITCODE)" }
}

# Third-party files taken from the official LMB package: path in the package -> path in Moka.
$thirdParty = @(
    'bin/D3D12/D3D12Core.dll', 'bin/D3D12/d3d12SDKLayers.dll',
    'bin/dlss/nvngx_dlss.dll', 'bin/dlss/nvngx_dlssd.dll', 'bin/dlss/nvngx_dlssg.dll',
    'bin/fsr/amd_fidelityfx_framegeneration_dx12.dll', 'bin/fsr/amd_fidelityfx_loader_dx12.dll',
    'bin/fsr/amd_fidelityfx_upscaler_dx12.dll',
    'bin/streamline/license.txt', 'bin/streamline/nis.license.txt', 'bin/streamline/nvngx_dlss.dll',
    'bin/streamline/nvngx_dlss.license.txt', 'bin/streamline/nvngx_dlssg.dll', 'bin/streamline/reflex.license.txt',
    'bin/streamline/sl.common.dll', 'bin/streamline/sl.dlss.dll', 'bin/streamline/sl.dlss_g.dll',
    'bin/streamline/sl.interposer.dll', 'bin/streamline/sl.pcl.dll', 'bin/streamline/sl.reflex.dll',
    'bin/SDL3.dll', 'bin/msvcp140.dll', 'bin/vcruntime140.dll', 'bin/vcruntime140_1.dll',
    'bin/shader_tune_table.json', 'THIRD-PARTY.txt', 'THIRD-PARTY.md'
)

# 0. Check the inputs before building anything.
$sums = @{}
foreach ($line in Get-Content (Join-Path $LmbPackage 'SHA256SUMS.txt')) {
    if ($line -match '^([0-9a-fA-F]{64})\s+\*?(.+)$') { $sums[$Matches[2].Trim()] = $Matches[1].ToUpperInvariant() }
}
foreach ($file in $thirdParty) {
    if (-not $sums.ContainsKey($file)) { throw "$file is not in the LMB package's SHA256SUMS.txt" }
    $hash = (Get-FileHash (Join-Path $LmbPackage $file) -Algorithm SHA256).Hash
    if ($hash -ne $sums[$file]) { throw "$file does not match the LMB package's SHA256SUMS.txt" }
}
if ((Get-FileHash $LatewarpDll -Algorithm SHA256).Hash -ne $LatewarpSha256) { throw "$LatewarpDll has an unexpected SHA-256" }

# 1. Engine: larp.exe (x86-64-v3, dist) and larp-znver5.exe (Zen 5, release-znver5).
Push-Location $repo
try {
    if (-not $SkipBuild) {
        $saved = $env:RUSTFLAGS
        try {
            $env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
            Invoke-Checked 'engine x86-64-v3' { cargo build --profile dist --locked --target $triple -p larp }
            # Profile-guided when pgo\znver5.profdata exists (scripts\pgo-moka.ps1 makes it): LMB's own
            # Zen 5 build is, and ours measured about 1.5 fps behind it without one.
            $profdata = Join-Path $repo 'pgo\znver5.profdata'
            $env:RUSTFLAGS = '-C target-cpu=znver5'
            if (Test-Path $profdata) { $env:RUSTFLAGS += " -C profile-use=$profdata -C llvm-args=-pgo-warn-missing-function" }
            Invoke-Checked 'engine znver5' { cargo build --profile release-znver5 --locked --target $triple -p larp }
        } finally { $env:RUSTFLAGS = $saved }
    }
    $engineCommit = (git rev-parse HEAD).Trim()
    $dirty = [bool](git status --porcelain --untracked-files=no)
} finally { Pop-Location }

# 2. Launcher.
Push-Location $launcherDir
try {
    if (-not $SkipBuild) {
        Invoke-Checked 'launcher' { pnpm tauri build --no-bundle }
    }
} finally { Pop-Location }

# 3. Lay out the package.
$stage = Join-Path $OutDir $name
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force $stage | Out-Null
$bin = Join-Path $stage 'bin'
New-Item -ItemType Directory -Force $bin | Out-Null

function Copy-Into([string]$From, [string]$To) {
    New-Item -ItemType Directory -Force (Split-Path -Parent $To) | Out-Null
    Copy-Item -LiteralPath $From -Destination $To -Force
}

$frontier = Join-Path $repo 'packaging\frontier-launcher'
Get-ChildItem (Join-Path $frontier 'bin') -Recurse -File |
    Where-Object { $_.Name -ne 'launcher.ps1' } |
    ForEach-Object { Copy-Into $_.FullName (Join-Path $bin $_.FullName.Substring((Join-Path $frontier 'bin').Length + 1)) }
Copy-Into (Join-Path $frontier 'bindings.ini') (Join-Path $stage 'bindings.ini')
Copy-Into (Join-Path $repo "target\$triple\dist\larp.exe") (Join-Path $bin 'larp.exe')
Copy-Into (Join-Path $repo "target\$triple\release-znver5\larp.exe") (Join-Path $bin 'larp-znver5.exe')
Copy-Into (Join-Path $launcherDir 'src-tauri\target\release\moka-launcher.exe') (Join-Path $stage 'moka-launcher.exe')
foreach ($file in $thirdParty) { Copy-Into (Join-Path $LmbPackage $file) (Join-Path $stage $file) }
Copy-Into $LatewarpDll (Join-Path $bin 'reflex2\nvngx_latewarp.dll')
# nvngx_latewarp.dll is part of NVIDIA Streamline / Reflex: keep their licences beside it.
Copy-Into (Join-Path $LmbPackage 'bin/streamline/license.txt') (Join-Path $bin 'reflex2\license.txt')
Copy-Into (Join-Path $LmbPackage 'bin/streamline/reflex.license.txt') (Join-Path $bin 'reflex2\reflex.license.txt')
Get-ChildItem (Join-Path $repo 'packaging\moka') -File | ForEach-Object { Copy-Into $_.FullName (Join-Path $stage $_.Name) }
Copy-Into (Join-Path $repo 'LICENSE') (Join-Path $stage 'LICENSE')
Copy-Into (Join-Path $repo 'CREDITS-MOKA.md') (Join-Path $stage 'CREDITS-MOKA.md')

# 4. BUILD.txt and SHA256SUMS.txt.
$hash = { param($p) (Get-FileHash $p -Algorithm SHA256).Hash.ToLowerInvariant() }
@(
    "Moka v$version for Windows x64"
    "version=v$version"
    "source_commit=$engineCommit$(if ($dirty) { '-dirty' })"
    'engine_base=larp-more-better v0.6.3 (engine commit e605cbdbc8c0eeaef2b1f1047eb7ba71c81792c5)'
    'cache_dir=cache-v06'
    'cpu_variants=x86-64-v3,znver5'
    'defaults=reflex2 ngx, mfg_unlocker off, overlay_style quick'
    "bin/larp.exe.sha256=$(& $hash (Join-Path $bin 'larp.exe'))"
    "bin/larp-znver5.exe.sha256=$(& $hash (Join-Path $bin 'larp-znver5.exe'))"
    "moka-launcher.exe.sha256=$(& $hash (Join-Path $stage 'moka-launcher.exe'))"
) | Set-Content (Join-Path $stage 'BUILD.txt') -Encoding utf8
$lines = Get-ChildItem $stage -Recurse -File | Sort-Object FullName | ForEach-Object {
    $rel = $_.FullName.Substring($stage.Length + 1).Replace('\', '/')
    "$(& $hash $_.FullName)  $rel"
}
$lines | Set-Content (Join-Path $stage 'SHA256SUMS.txt') -Encoding utf8

# 5. Zip.
$zip = Join-Path $OutDir "$name.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip
Write-Host "== $zip"
Write-Host "   $((Get-Item $zip).Length / 1MB -as [int]) MB, $($lines.Count) files"
