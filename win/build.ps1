# Build, test and package openwaifu\openwaifu.exe next to this script.
# -NoChecks skips unit tests and per-character checks, which update.ps1 uses.
# -SkipMoveTests runs unit tests and builds/stages, skipping only the 12-character move checks.
# -Version overrides OPENWAIFU_VERSION embedded in the binary (e.g. 1.0.0).
[CmdletBinding()]
param(
    [switch]$NoChecks,
    [switch]$SkipMoveTests,
    [string]$Version = ''
)

$ErrorActionPreference = 'Stop'

$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
$env:PATH = "$cargoBin;$env:PATH"

function Invoke-Native {
    param(
        [Parameter(Mandatory = $true)][string]$FilePath,
        [string[]]$Arguments = @()
    )
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        & $FilePath @Arguments
        $code = $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $prevEap
    }
    if ($code -ne 0) {
        throw "Command failed with exit code ${code}: $FilePath $($Arguments -join ' ')"
    }
}

function Stop-RunningApp {
    param(
        [Parameter(Mandatory = $true)][string]$ExePath
    )
    $procs = Get-CimInstance -ClassName Win32_Process -Filter "Name = 'openwaifu.exe'" -ErrorAction SilentlyContinue
    $stopped = $false
    foreach ($p in $procs) {
        if ($p.ExecutablePath -and $p.ExecutablePath.StartsWith($ExePath, [System.StringComparison]::OrdinalIgnoreCase)) {
            Stop-Process -Id $p.ProcessId -Force -ErrorAction SilentlyContinue
            $stopped = $true
        }
    }
    if ($stopped) {
        Start-Sleep -Milliseconds 500
    }
}

Push-Location $PSScriptRoot
try {
    New-Item -ItemType Directory -Force -Path '.build' | Out-Null

    if ($Version) {
        $env:OPENWAIFU_VERSION = $Version.Trim().TrimStart('v')
    }

    if (-not $NoChecks) {
        Invoke-Native -FilePath 'cargo' -Arguments @('test', '--release')
    }

    Invoke-Native -FilePath 'cargo' -Arguments @('build', '--release')

    $releaseExe = Join-Path (Get-Location).Path 'target\release\openwaifu.exe'
    if (-not (Test-Path $releaseExe)) {
        throw "Expected release binary not found at $releaseExe"
    }

    if (-not $NoChecks -and -not $SkipMoveTests) {
        $characters = @(
            'original', 'blazer', 'buns', 'bob', 'ponytail', 'pip',
            'mira', 'rei', 'sora', 'zephyr', 'kaelen', 'bram'
        )
        $failed = $false
        foreach ($who in $characters) {
            $movesPng = ".build\moves-$who.png"
            $outLog = ".build\test-$who.stdout.log"
            $errLog = ".build\test-$who.stderr.log"
            $log = ".build\test-$who.log"

            if (Test-Path $outLog) { Remove-Item -Force $outLog }
            if (Test-Path $errLog) { Remove-Item -Force $errLog }

            $proc = Start-Process -FilePath $releaseExe `
                -ArgumentList @('--test', $movesPng, $who) `
                -NoNewWindow -PassThru `
                -RedirectStandardOutput $outLog `
                -RedirectStandardError $errLog
            $null = $proc.Handle
            $proc.WaitForExit()
            $exitCode = $proc.ExitCode

            $combined = @()
            if (Test-Path $outLog) {
                $combined += Get-Content -Path $outLog -ErrorAction SilentlyContinue
                Remove-Item -Force $outLog -ErrorAction SilentlyContinue
            }
            if (Test-Path $errLog) {
                $errLines = Get-Content -Path $errLog -ErrorAction SilentlyContinue
                if ($errLines) {
                    $combined += $errLines
                }
                Remove-Item -Force $errLog -ErrorAction SilentlyContinue
            }
            Set-Content -Path $log -Value $combined -Encoding UTF8

            if ($exitCode -eq 0) {
                $okCount = @($combined | Where-Object { $_ -match '^ok' }).Count
                Write-Host "${who}: PASS ($okCount checks passed)"
            }
            else {
                Write-Host "${who}: FAIL (exit $exitCode)"
                $badLines = @($combined | Where-Object { $_ -notmatch '^ok' })
                foreach ($line in $badLines) {
                    Write-Host "  $line"
                }
                $failed = $true
            }
        }

        if ($failed) {
            throw 'One or more character checks failed. Previous app is unchanged.'
        }
    }

    # Stage into .build\openwaifu and swap into openwaifu only after everything succeeds.
    $stage = '.build\openwaifu'
    if (Test-Path $stage) {
        Remove-Item -Recurse -Force $stage
    }
    $stagePortraits = Join-Path $stage 'portraits'
    New-Item -ItemType Directory -Force -Path $stagePortraits | Out-Null

    $stageExe = Join-Path $stage 'openwaifu.exe'
    Copy-Item -Path $releaseExe -Destination $stageExe -Force

    $picOut = '.build\pictures.stdout.log'
    $picErr = '.build\pictures.stderr.log'
    if (Test-Path $picOut) { Remove-Item -Force $picOut }
    if (Test-Path $picErr) { Remove-Item -Force $picErr }
    $picProc = Start-Process -FilePath $stageExe `
        -ArgumentList @('--pictures', $stagePortraits) `
        -NoNewWindow -PassThru `
        -RedirectStandardOutput $picOut `
        -RedirectStandardError $picErr
    $null = $picProc.Handle
    $picProc.WaitForExit()
    if (Test-Path $picOut) {
        Get-Content -Path $picOut -ErrorAction SilentlyContinue | Write-Host
        Remove-Item -Force $picOut -ErrorAction SilentlyContinue
    }
    if (Test-Path $picErr) {
        $picErrLines = Get-Content -Path $picErr -ErrorAction SilentlyContinue
        if ($picErrLines) {
            $picErrLines | Write-Host
        }
        Remove-Item -Force $picErr -ErrorAction SilentlyContinue
    }
    if ($picProc.ExitCode -ne 0) {
        throw "Portrait generation failed with exit code $($picProc.ExitCode)."
    }

    $assetFiles = @()
    foreach ($pattern in @('assets\tray-32.png', 'assets\tray-64.png', 'assets\TrayIcon-*.ico')) {
        $matched = Get-ChildItem -Path $pattern -File -ErrorAction SilentlyContinue
        if ($matched) {
            $assetFiles += $matched
        }
    }
    if ($assetFiles.Count -gt 0) {
        $stageAssets = Join-Path $stage 'assets'
        New-Item -ItemType Directory -Force -Path $stageAssets | Out-Null
        foreach ($file in $assetFiles) {
            Copy-Item -Path $file.FullName -Destination $stageAssets -Force
        }
    }

    $dest = 'openwaifu'
    $backup = '.build\openwaifu.prev'
    $destExe = Join-Path (Get-Location).Path 'openwaifu\openwaifu.exe'

    if (Test-Path $backup) {
        Remove-Item -Recurse -Force $backup
    }

    if (Test-Path $dest) {
        Stop-RunningApp -ExePath $destExe
        Move-Item -Path $dest -Destination $backup
    }

    try {
        Move-Item -Path $stage -Destination $dest
    }
    catch {
        if ((Test-Path $backup) -and (-not (Test-Path $dest))) {
            Move-Item -Path $backup -Destination $dest
        }
        throw
    }

    if (Test-Path $backup) {
        Remove-Item -Recurse -Force $backup -ErrorAction SilentlyContinue
    }

    Write-Host "Built $destExe"
}
finally {
    Pop-Location
}
