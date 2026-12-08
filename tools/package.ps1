<#
.SYNOPSIS
  Packages Luminifex as the Fexarium installer expects it (see fexarium.json).

.DESCRIPTION
  Builds the release program (unless -SkipBuild) and writes:
    dist\luminifex-<version>-windows-x86_64.zip          the program and fexarium.json
    dist\luminifex-<version>-windows-x86_64.zip.sha256   its hash
  Then runs the packaged program's `--version`, as the installer does.

.PARAMETER Version
  The version expected, for a release: it must be the one of the project.

.PARAMETER SkipBuild
  Use the release build that is already in target\release.
#>
param(
    [string]$Version,
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$root = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $root

$project = (Select-String -Path "Cargo.toml" -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
$manifest = Get-Content "fexarium.json" -Raw -Encoding UTF8 | ConvertFrom-Json
if ($manifest.version -ne $project) { throw "fexarium.json says $($manifest.version) and Cargo.toml $project" }
if ($Version -and $Version -ne $project) { throw "asked for $Version and the project is $project" }

if (-not $SkipBuild) {
    cargo build --release -p luminifex
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
}
$exe = Join-Path $root "target\release\luminifex.exe"
if (-not (Test-Path $exe)) { throw "Missing $exe (build it first, or run without -SkipBuild)" }

$dist = Join-Path $root "dist"
$stage = Join-Path $dist "stage"
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item $exe, "fexarium.json", "LICENSE", "THIRD_PARTY.md" $stage

$name = $manifest.targets.'windows-x86_64'.asset.Replace("{version}", $project)
$zip = Join-Path $dist $name
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -Force
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
"$hash  $name" | Set-Content -Encoding ascii "$zip.sha256"

$answer = Join-Path $stage "version.txt"
$run = Start-Process (Join-Path $stage "luminifex.exe") -ArgumentList $manifest.check.args -RedirectStandardOutput $answer -Wait -PassThru
$line = Get-Content $answer -TotalCount 1
$expected = "$($manifest.check.expect_prefix)$project"
if ($run.ExitCode -ne 0 -or $line -ne $expected) { throw "--version answered '$line' (exit $($run.ExitCode)), not '$expected'" }
Remove-Item $stage -Recurse -Force

"$name and its .sha256 are in dist\"
