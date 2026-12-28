# Render every character from the front, side and back and compare with the character sheet using OpenCV (when ..\.venv is available).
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

Push-Location $PSScriptRoot
try {
    New-Item -ItemType Directory -Force -Path '.build\sheet' | Out-Null

    Invoke-Native -FilePath 'cargo' -Arguments @('build', '--release')

    $exe = Join-Path (Get-Location).Path 'target\release\openwaifu.exe'
    $sheetDir = Join-Path (Get-Location).Path '.build\sheet'
    Invoke-Native -FilePath $exe -Arguments @('--sheet', '.build\sheet')

    $repoRoot = Split-Path (Get-Location).Path -Parent
    $venvPy = Join-Path $repoRoot '.venv\Scripts\python.exe'
    $hasCv2 = $false
    if (Test-Path $venvPy) {
        $prevEap = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        try {
            & $venvPy -c 'import cv2' 2>$null
            $hasCv2 = ($LASTEXITCODE -eq 0)
        }
        finally {
            $ErrorActionPreference = $prevEap
        }
    }

    if ($hasCv2) {
        $agentsDir = Join-Path $repoRoot '.agents'
        New-Item -ItemType Directory -Force -Path $agentsDir | Out-Null
        Invoke-Native -FilePath $venvPy -Arguments @(
            '..\tools\compare_sheet.py',
            '..\art\character-sheet.webp',
            '.build\sheet',
            '..\.agents'
        )
    }
    else {
        Write-Host 'Note: OpenCV .venv (..\.venv) is optional and not installed, skipping sheet diff.'
        Write-Host 'To enable OpenCV comparison, run: python -m venv ..\.venv; ..\.venv\Scripts\pip install opencv-python-headless'
        Write-Host "Rendered sheet PNGs saved to: $sheetDir\"
    }
}
finally {
    Pop-Location
}
