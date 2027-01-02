#!/usr/bin/env pwsh
#Requires -Version 5.1

<#
.SYNOPSIS
    Install a Verkstead preview build: the Windows desktop app, and the Annex
    binary of the same run.

.DESCRIPTION
    One argument -- the workflow run number a preview build was made from, the
    number the preview build hands you and `gh run list` shows -- and then:

    1.  The run's `desktop-windows` and `verkstead-linux-x64` artifacts are
        downloaded with `gh run download`, into -Destination (each in a
        subdirectory of its own, named for the artifact; a re-run replaces
        what the last one put there).
    2.  The desktop app is installed silently over whatever is there, into
        the profile -- no administrator asked for -- and started again.
    3.  VERKSTEAD_ANNEX_BINARY is pointed at the run's Linux binary, for this
        user, so the Keeper copies it into the WSL Annex in place of the
        release's (docs/development.md, "An Annex from a development build").
        The variable is read at the server's start, so the app this script
        starts already has it.

    The run must have ended in success -- a failed run's artifacts are not a
    build -- and the directory the script runs from must be the verkstead
    repository, which is where `gh` reads the repository from.

.PARAMETER RunId
    The workflow run's number, as `gh run download` takes it.

.PARAMETER Destination
    Where the artifacts are downloaded. The Annex binary lives here until the
    next run replaces it, so leave it where it is.
    Default: %LOCALAPPDATA%\verkstead-preview

.PARAMETER Force
    Stop a running Verkstead without asking.

.EXAMPLE
    ./preview-install.ps1 53259029416
#>

param(
    [Parameter(Mandatory = $true, Position = 0)]
    [string]$RunId,

    [string]$Destination = (Join-Path $env:LOCALAPPDATA 'verkstead-preview'),

    [switch]$Force
)

$ErrorActionPreference = 'Stop'

# --- The pieces this needs, and the repository it runs against. ------------

$gh = Get-Command gh -ErrorAction SilentlyContinue
if (-not $gh) {
    throw "gh is not on PATH -- install the GitHub CLI (winget install GitHub.cli), sign in (gh auth login), and run this again."
}

$repoJson = gh repo view --json nameWithOwner
if ($LASTEXITCODE -ne 0) {
    throw "gh cannot read the repository from $(Get-Location) -- run this from inside the verkstead repository."
}
if (($repoJson | ConvertFrom-Json).nameWithOwner -ne 'tobico/verkstead') {
    throw "This is not the verkstead repository -- cd into it and run this again."
}

# --- The run must be one that finished building. ----------------------------

$runJson = gh run view $RunId --json status,conclusion,displayTitle,headBranch
if ($LASTEXITCODE -ne 0) {
    throw "gh run view $RunId failed -- is the number right, and are you signed in (gh auth status)?"
}
$run = $runJson | ConvertFrom-Json

if ($run.status -ne 'completed') {
    throw "Run $RunId is $($run.status), not finished building -- wait for it and run this again."
}
if ($run.conclusion -ne 'success') {
    throw "Run $RunId ended '$($run.conclusion)'. Its artifacts are not a build; only a successful run's are."
}

Write-Host "Run $RunId -- $($run.displayTitle), from $($run.headBranch)."

# --- Download the two artifacts this installs from. -------------------------

New-Item -ItemType Directory -Force -Path $Destination | Out-Null

# A re-run replaces the last preview's files rather than mixing the two.
foreach ($artifact in @('desktop-windows', 'verkstead-linux-x64')) {
    $old = Join-Path $Destination $artifact
    if (Test-Path -LiteralPath $old) {
        Remove-Item -LiteralPath $old -Recurse -Force
    }
}

gh run download $RunId -n desktop-windows -n verkstead-linux-x64 -D $Destination
if ($LASTEXITCODE -ne 0) {
    throw "gh run download $RunId failed."
}

$installer = Join-Path (Join-Path $Destination 'desktop-windows') 'Verkstead-x86_64.exe'
$annexBinary = Join-Path (Join-Path $Destination 'verkstead-linux-x64') 'verkstead-linux-x64'

foreach ($file in @($installer, $annexBinary)) {
    if (-not (Test-Path -LiteralPath $file)) {
        throw "The download did not bring $file -- the run's artifacts are not what they were."
    }
}

# The app is unsigned and Windows stops unsigned exes behind SmartScreen;
# unblocking it is the README's own answer.
Unblock-File -LiteralPath $installer

# --- Stop the running app, so the installer can replace the install. --------

$running = @(Get-Process -Name verkstead -ErrorAction SilentlyContinue)
if ($running.Count -gt 0) {
    if (-not $Force) {
        $answer = Read-Host "Verkstead is running ($($running.Count) process(es)). Stop it and install over it? [Y/n]"
        if ($answer -match '^[Nn]') {
            throw "Verkstead is still running -- quit it and run this again."
        }
    }
    $running | Stop-Process -Force
    Wait-Process -Id $running.Id -Timeout 10 -ErrorAction SilentlyContinue
}

# --- Install, silently, into the profile. ------------------------------------

Write-Host "Installing the desktop app (no administrator asked for)..."
$installerProcess = Start-Process -FilePath $installer -ArgumentList '/S' -PassThru -Wait
if ($installerProcess.ExitCode -ne 0) {
    throw "The installer exited with $($installerProcess.ExitCode)."
}

# Where the installer put it: the profile's Programs directory, unless an
# earlier install was moved with /D= and the installer kept it there
# (build/installer.nsh's preInit) -- the registry says which.
$exe = Join-Path $env:LOCALAPPDATA 'Programs\Verkstead\Verkstead.exe'
if (-not (Test-Path -LiteralPath $exe)) {
    $row = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
        Where-Object { $_.DisplayName -eq 'Verkstead' } |
        Select-Object -First 1
    if ($row -and $row.InstallLocation) {
        $exe = Join-Path $row.InstallLocation 'Verkstead.exe'
    }
}
if (-not (Test-Path -LiteralPath $exe)) {
    throw "Verkstead.exe is not where the installer puts it -- %LOCALAPPDATA%\Programs\Verkstead."
}

# The sidecar CLI in the install says what version went in.
$cli = Join-Path (Split-Path -Parent $exe) 'resources\cli\verkstead.exe'
if (Test-Path -LiteralPath $cli) {
    Write-Host ("Installed " + (& $cli --version | Out-String).Trim() + ".")
}

# --- Point the Annex at the run's Linux binary. ------------------------------

# The Keeper reads this at its start and copies the binary it names into the
# box in place of the release's (docs/development.md, "An Annex from a
# development build"). Set for this user, so every later launch finds it --
# and set here too, because a process started from this shell inherits this
# shell's variables, not the ones just written.
[Environment]::SetEnvironmentVariable('VERKSTEAD_ANNEX_BINARY', $annexBinary, 'User')
$env:VERKSTEAD_ANNEX_BINARY = $annexBinary
Write-Host "VERKSTEAD_ANNEX_BINARY = $annexBinary"

# --- Start it again. ----------------------------------------------------------

# A silent install does not start the app -- the installer's run-after-finish
# is for the wizard, not for /S -- so start it here.
Start-Process -FilePath $exe

Write-Host ""
Write-Host "Done. At its start the Keeper re-pins the Annex to the copied binary"
Write-Host "and rebuilds before booting the box -- the Components row reads"
Write-Host "updating until it is back. Terminals opened after this have"
Write-Host "verkstead on their PATH."