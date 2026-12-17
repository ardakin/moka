# Moka: profile-guided build of the Zen 5 engine (larp-znver5.exe), in three phases.
# SPDX-License-Identifier: GPL-3.0-or-later
#
#   .\scripts\pgo-moka.ps1 instrument   builds an instrumented larp.exe into target\pgo-gen
#   (play a fixed route with it, then close the game normally: the counters are written on exit)
#   .\scripts\pgo-moka.ps1 merge        merges target\pgo\profraw\*.profraw into pgo\znver5.profdata
#   .\scripts\pgo-moka.ps1 use          builds larp.exe with that profile into target\pgo-use
#
# pgo\znver5.profdata is committed; package-moka.ps1 builds larp-znver5.exe with it when it exists.
# An old profile still works after an engine update: functions that changed simply lose the gain.
# Collect a new one when many of the hot functions changed (use prints how many did not match)
# or the Rust toolchain changes (the profile format follows its LLVM).
[CmdletBinding()]
param([Parameter(Mandatory)][ValidateSet('instrument', 'merge', 'use')][string]$Phase)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$triple = 'x86_64-pc-windows-msvc'
$profraw = Join-Path $repo 'target\pgo\profraw'
$profdata = Join-Path $repo 'pgo\znver5.profdata'

function Invoke-Checked([string]$What, [scriptblock]$Run) {
    Write-Host "== $What"
    $ErrorActionPreference = 'Continue'
    & $Run
    if ($LASTEXITCODE -ne 0) { throw "$What failed (exit $LASTEXITCODE)" }
}

Push-Location $repo
try {
    $savedFlags = $env:RUSTFLAGS; $savedTarget = $env:CARGO_TARGET_DIR
    try {
        switch ($Phase) {
            'instrument' {
                New-Item -ItemType Directory -Force $profraw | Out-Null
                $env:RUSTFLAGS = "-C target-cpu=znver5 -C profile-generate=$profraw"
                $env:CARGO_TARGET_DIR = Join-Path $repo 'target\pgo-gen'
                Invoke-Checked 'engine znver5, instrumented' { cargo build --profile release-znver5 --locked --target $triple -p larp }
                Write-Host "Instrumented: $env:CARGO_TARGET_DIR\$triple\release-znver5\larp.exe"
                Write-Host 'Run it with LARP_PGO_RESET_AFTER_COMPILE=1 so shader compilation is not profiled.'
            }
            'merge' {
                $sysroot = (rustc --print sysroot).Trim()
                $tool = Join-Path $sysroot "lib\rustlib\$triple\bin\llvm-profdata.exe"
                if (-not (Test-Path $tool)) { throw 'llvm-profdata is missing: rustup component add llvm-tools' }
                $files = @(Get-ChildItem $profraw -Filter *.profraw -ErrorAction SilentlyContinue)
                if (-not $files) { throw "no .profraw files in ${profraw}: close the instrumented game normally after playing" }
                New-Item -ItemType Directory -Force (Split-Path $profdata) | Out-Null
                Invoke-Checked "merge $($files.Count) profile(s)" { & $tool merge -o $profdata ($files | ForEach-Object FullName) }
                Write-Host ("{0}: {1:N1} MB" -f $profdata, ((Get-Item $profdata).Length / 1MB))
            }
            'use' {
                if (-not (Test-Path $profdata)) { throw "${profdata} is missing: run the merge phase" }
                $env:RUSTFLAGS = "-C target-cpu=znver5 -C profile-use=$profdata -C llvm-args=-pgo-warn-missing-function"
                $env:CARGO_TARGET_DIR = Join-Path $repo 'target\pgo-use'
                Invoke-Checked 'engine znver5, profile-guided' { cargo build --profile release-znver5 --locked --target $triple -p larp }
                Write-Host "Built: $env:CARGO_TARGET_DIR\$triple\release-znver5\larp.exe"
            }
        }
    } finally { $env:RUSTFLAGS = $savedFlags; $env:CARGO_TARGET_DIR = $savedTarget }
} finally { Pop-Location }
