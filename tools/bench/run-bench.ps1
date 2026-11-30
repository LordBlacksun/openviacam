# run-bench.ps1: make the test videos, run the original tracker, print metrics.
# Copyright (C) 2026 OpenViacam contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Use (after a build with -DOV_BUILD_TOOLS=ON):
#   powershell -File tools\bench\run-bench.ps1
# Options:
#   -BuildDir  folder with ov-synthvideo.exe and ov-replay.exe
#   -OutDir    folder for the videos and the CSV files (not tracked by git)
#
# Exit code 0: all scenarios made, both runs of each scenario are identical.

param(
    [string]$BuildDir = '',
    [string]$OutDir = ''
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
if (-not $BuildDir) { $BuildDir = Join-Path $root 'out\build\windows-x64-release\tools\bench' }
if (-not $OutDir) { $OutDir = Join-Path $root 'out\bench' }
$synth = Join-Path $BuildDir 'ov-synthvideo.exe'
$replay = Join-Path $BuildDir 'ov-replay.exe'
$face = Join-Path $PSScriptRoot 'data\face.jpg'
foreach ($f in @($synth, $replay, $face)) {
    if (-not (Test-Path $f)) { throw "Missing file: $f (build with -DOV_BUILD_TOOLS=ON)" }
}
New-Item -ItemType Directory -Force $OutDir | Out-Null

$scenarios = @('still', 'slow-pan', 'circle', 'tremor', 'jerks', 'pan-tremor')

& $synth --face $face --outdir $OutDir | Out-Null
if ($LASTEXITCODE -ne 0) { throw "ov-synthvideo failed (exit $LASTEXITCODE)" }

$table = @()
$identical = $true
foreach ($s in $scenarios) {
    $avi = Join-Path $OutDir "$s.avi"
    $truth = Join-Path $OutDir "$s.truth.csv"
    $out1 = Join-Path $OutDir "$s.run1.csv"
    $out2 = Join-Path $OutDir "$s.run2.csv"

    $m = & $replay $avi --out $out1 --truth $truth
    if ($LASTEXITCODE -ne 0) { throw "ov-replay failed on $s (exit $LASTEXITCODE)" }
    & $replay $avi --out $out2 | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "ov-replay (second run) failed on $s (exit $LASTEXITCODE)" }

    $same = (Get-FileHash $out1).Hash -eq (Get-FileHash $out2).Hash
    if (-not $same) { $identical = $false }

    $v = @{}
    foreach ($line in $m) {
        if ($line -match '^(\w+)=(.*)$') { $v[$Matches[1]] = $Matches[2] }
    }
    $table += [pscustomobject]@{
        scenario    = $s
        found_pct   = $v['face_found_pct']
        jitter_px   = $v['jitter_still_px']
        residual_px = $v['residual_px']
        drift_px    = $v['drift_px']
        corr        = $v['corr']
        gain        = $v['gain']
        lag_frames  = $v['lag_frames']
        identical   = $same
    }
}

$table | Format-Table -AutoSize
if ($identical) {
    Write-Host 'Determinism: both runs of every scenario are identical.'
    exit 0
}
Write-Host 'Determinism: FAILED. At least one scenario gave different output.'
exit 1
