<#
.SYNOPSIS
  Renders every mode and state of the interface with the test pattern (never
  a capture card), as PNGs.
.DESCRIPTION
  Modes x themes x languages x scales, plus the states of the Arena plan
  (no signal, recording, microphone fault, full screen, move layers, live) and
  the Studio sections. Used to check a change against the design and to see
  that a refactor did not move a pixel: take the shots before and after, then
  compare them with ui_compare.py.
  Names: <mode>[-<state>]-<theme>-<lang>-<scale>.png
.EXAMPLE
  cargo build -p luminifex
  tools\ui_shots.ps1 -Out design\shots\antes
  tools\ui_shots.ps1 -Out design\shots\despues
  python tools\ui_compare.py design\shots\antes design\shots\despues
#>
param(
  [Parameter(Mandatory = $true)][string]$Out,
  [string]$Exe = ""
)
if (-not $Exe) {
  $release = Join-Path $PSScriptRoot "..\target\release\luminifex.exe"
  $debug = Join-Path $PSScriptRoot "..\target\debug\luminifex.exe"
  $Exe = if ((Test-Path $debug) -and (-not (Test-Path $release) -or (Get-Item $debug).LastWriteTime -gt (Get-Item $release).LastWriteTime)) { $debug } else { $release }
}
$env:LUMINIFEX_NO_HARDWARE = "1"
New-Item -ItemType Directory -Force $Out | Out-Null
$themes = @("dark", "light")
$langs = @("es", "en")
$scales = @("1", "1.25", "1.5")
# name, extra arguments, size; only the four modes are taken at every scale
$views = @(
  @{ name = "viewer";               scaled = $true; args = @("--mode", "viewer");                              size = "1440x810" },
  @{ name = "creator";              scaled = $true; args = @("--mode", "creator");                             size = "1440x810" },
  @{ name = "studio";               scaled = $true; args = @("--mode", "studio");                              size = "1440x810" },
  @{ name = "settings";             scaled = $true; args = @("--mode", "settings");                            size = "1440x900" },
  @{ name = "viewer-no-signal";     args = @("--mode", "viewer", "--demo", "no-signal");       size = "1440x810" },
  @{ name = "creator-recording";    args = @("--mode", "creator", "--demo", "recording");      size = "1440x810" },
  @{ name = "creator-fullscreen";   args = @("--mode", "creator", "--demo", "fullscreen");     size = "1440x810" },
  @{ name = "creator-mic-fault";    args = @("--mode", "creator", "--demo", "mic-fault");      size = "1440x810" },
  @{ name = "studio-move-layers";   args = @("--mode", "studio", "--demo", "move-layers");     size = "1440x810" },
  @{ name = "studio-live";          args = @("--mode", "studio", "--demo", "live");            size = "1440x810" },
  @{ name = "studio-scenes";        args = @("--studio-section", "scenes");                    size = "1440x810" },
  @{ name = "studio-audio";         args = @("--studio-section", "audio");                     size = "1440x810" },
  @{ name = "studio-replay";        args = @("--studio-section", "recording");                 size = "1440x810" },
  @{ name = "studio-sources";       args = @("--studio-section", "sources");                   size = "1440x810" },
  @{ name = "studio-stats";         args = @("--stats", "--demo-findings");                    size = "1440x810" }
)
$count = 0
foreach ($theme in $themes) {
  foreach ($lang in $langs) {
    foreach ($scale in $scales) {
      foreach ($view in $views) {
        if (($scale -ne "1") -and (-not $view.scaled)) { continue }
        $file = Join-Path $Out "$($view.name)-$theme-$lang-$scale.png"
        $argv = @("--test-pattern", "--ui-preview", "--theme", $theme, "--lang", $lang, "--scale", $scale, "--window-size", $view.size) + $view.args + @("--screenshot", $file)
        & $Exe @argv 2>&1 | Out-Null
        if (-not (Test-Path $file)) { "MISSING $file" } else { $count++ }
      }
    }
  }
}
"$count screenshots in $Out"
