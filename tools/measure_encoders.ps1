<#
.SYNOPSIS
  Measures what a second and a third video encoder cost (task 0-2 of
  docs/CREATOR_PLAN.md).

.DESCRIPTION
  Runs the release program recording, three times: alone, with a second
  encoder loaded beside it (1920x1080@50, 12 Mbps, the camera) and with a
  third (1920x1080@60, 6 Mbps, a stream). The extra encoders are fed synthetic
  pictures by the load_encoders example. Only the seconds in which the extra
  encoders are running are summarised, the same ones in the three runs: at the
  end the program may hide in the tray before it is stopped.

  It OPENS THE PROGRAM WITH THE CAPTURE CARD and runs for several minutes: do
  not run it while playing on that PC. Close the program first and turn the
  console on. It leaves three recordings in the clips folder (takes, since
  --record opens on the Creator), which you can delete.

  Needs Python and two release builds:
    cargo build --release -p luminifex
    cargo build --release -p luminifex-platform --example load_encoders
  With nvidia-smi on the PATH, the GPU's use is saved for each run.

.PARAMETER Minutes
  How long each of the three runs lasts (default 2).

.PARAMETER Video
  Part of the capture card's name (default UGREEN).

.PARAMETER Only
  Runs only one of the three: uno (the program alone), dos or tres. Without it,
  all three.

.EXAMPLE
  .\tools\measure_encoders.ps1 -Minutes 2

.EXAMPLE
  .\tools\measure_encoders.ps1 -Only uno
#>
param(
    [double]$Minutes = 2,
    [string]$Video = "UGREEN",
    [ValidateSet("uno", "dos", "tres")]
    [string]$Only,
    [string]$Out = (Join-Path $PSScriptRoot "..\measurements\encoders_$(Get-Date -Format 'yyyy-MM-dd_HHmm')")
)

$ErrorActionPreference = "Stop"
$exe = Join-Path $PSScriptRoot "..\target\release\luminifex.exe"
if (-not (Test-Path $exe)) { throw "Build it first: cargo build --release -p luminifex" }
$probe = Join-Path $PSScriptRoot "..\target\release\examples\load_encoders.exe"
if (-not (Test-Path $probe)) {
    throw "Build it first: cargo build --release -p luminifex-platform --example load_encoders"
}
# The probe starts this long after the program and ends this long before it.
$margin = 10
$long = $Minutes * 60
if ($long -le 3 * $margin) { throw "Each run needs more than $(3 * $margin) seconds" }
$summary = Join-Path $PSScriptRoot "stats_summary.py"
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$nvidia = Get-Command nvidia-smi -ErrorAction SilentlyContinue
if (-not $nvidia) { Write-Host "nvidia-smi is not on the PATH: the GPU's use is not saved" }

function Invoke-Run([string]$Name, [string[]]$Encoders, [double]$Seconds) {
    Write-Host "== $Name ($Seconds s)" -ForegroundColor Cyan
    $csv = Join-Path $Out "$Name.csv"
    $arguments = @("--video", $Video, "--record", "--log-stats", $csv)
    $gpu = $null
    if ($nvidia) {
        $gpu = Start-Process -FilePath $nvidia.Source -ArgumentList @("dmon", "-s", "u") `
            -NoNewWindow -PassThru -RedirectStandardOutput (Join-Path $Out "$Name.gpu.txt")
    }
    $p = Start-Process -FilePath $exe -ArgumentList $arguments -PassThru
    try {
        Start-Sleep -Seconds $margin
        if ($Encoders) {
            $probeOut = Join-Path $Out "$Name.probe.txt"
            $load = Start-Process -FilePath $probe -NoNewWindow -PassThru `
                -ArgumentList (@([string][int]($Seconds - 2 * $margin)) + $Encoders) `
                -RedirectStandardOutput $probeOut
            # Without this the exit code is lost.
            $null = $load.Handle
            $load.WaitForExit()
            Get-Content $probeOut
            if ($load.ExitCode -ne 0) { Write-Warning "$Name : an encoder of the probe failed" }
            Start-Sleep -Seconds $margin
        }
        else {
            Start-Sleep -Seconds ($Seconds - $margin)
        }
    }
    finally {
        if (-not $p.HasExited) {
            [void]$p.CloseMainWindow()
            if (-not $p.WaitForExit(15000)) { $p.Kill() }
        }
        if ($gpu -and -not $gpu.HasExited) { $gpu.Kill() }
    }
    $from = $margin + 5
    $to = $Seconds - $margin - 5
    python $summary $csv $from $to | Tee-Object -FilePath (Join-Path $Out "$Name.txt")
}

$camera = "1920x1080@50:12"
$stream = "1920x1080@60:6"
$runs = [ordered]@{ uno = @(); dos = @($camera); tres = @($camera, $stream) }
foreach ($name in $runs.Keys) {
    if (-not $Only -or $Only -eq $name) { Invoke-Run $name $runs[$name] $long }
}

Write-Host "`nSaved in $Out" -ForegroundColor Green
