# Build and package Windows release artifacts:
#   <OutDir>\openwaifu-<Version>-windows-x64.msi
#   <OutDir>\openwaifu-<Version>-windows-x64.zip
# PowerShell 5.1 compatible.
[CmdletBinding()]
param(
    [string]$Version = '',
    [string]$OutDir = '',
    [switch]$SkipBuild,
    [switch]$NoChecks,
    [switch]$SkipMoveTests,
    [string]$WixExe = ''
)

$ErrorActionPreference = 'Stop'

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

function Resolve-Version {
    param([string]$Requested, [string]$CargoTomlPath)
    $raw = $Requested
    if (-not $raw -and $env:OPENWAIFU_VERSION) {
        $raw = $env:OPENWAIFU_VERSION
    }
    if (-not $raw) {
        $content = Get-Content -Path $CargoTomlPath -Raw
        if ($content -match '(?m)^version\s*=\s*"([^"]+)"') {
            $raw = $Matches[1]
        }
    }
    if (-not $raw) {
        throw 'Could not determine version from -Version, OPENWAIFU_VERSION, or Cargo.toml.'
    }
    $clean = $raw.Trim().TrimStart('v')
    if ($clean -notmatch '^\d+\.\d+\.\d+$') {
        throw "Version '$clean' must match X.Y.Z for MSI packaging."
    }
    return $clean
}

function Find-WixExtension {
    param(
        [Parameter(Mandatory = $true)][string]$WixDir,
        [Parameter(Mandatory = $true)][string]$ExtName,
        [Parameter(Mandatory = $true)][string]$WixBinary
    )
    $dllName = "$ExtName.dll"
    $searchRoots = @($WixDir)
    $parent = Split-Path -Path $WixDir -Parent
    if ($parent -and (Test-Path $parent)) {
        $searchRoots += $parent
    }
    foreach ($root in $searchRoots) {
        $found = Get-ChildItem -Path $root -Recurse -Filter $dllName -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($found) {
            return $found.FullName
        }
    }

    $extSpec = "$ExtName/5.0.2"
    Write-Host "Installing WiX extension $extSpec ..."
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        & $WixBinary extension add $extSpec
        $code = $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $prevEap
    }
    if ($code -ne 0) {
        return $extSpec
    }
    return $extSpec
}

function Resolve-Wix {
    param([string]$Explicit, [string]$BuildDir)

    if ($Explicit) {
        if (-not (Test-Path $Explicit)) {
            throw "Specified -WixExe not found: $Explicit"
        }
        return (Resolve-Path $Explicit).Path
    }

    foreach ($envName in @('WIX5', 'WIX6', 'WIX7')) {
        $base = [Environment]::GetEnvironmentVariable($envName)
        if ($base) {
            foreach ($rel in @('wix.exe', 'bin\wix.exe')) {
                $candidate = Join-Path $base $rel
                if (Test-Path $candidate) {
                    return (Resolve-Path $candidate).Path
                }
            }
        }
    }

    $cmd = Get-Command wix.exe -ErrorAction SilentlyContinue
    if ($cmd) {
        return $cmd.Source
    }

    $extractDir = Join-Path $BuildDir 'wix-extract'
    if (Test-Path $extractDir) {
        $cached = Get-ChildItem -Path $extractDir -Recurse -Filter 'wix.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($cached) {
            return $cached.FullName
        }
    }

    $wixMsiUrl = 'https://github.com/wixtoolset/wix/releases/download/v5.0.2/wix-cli-x64.msi'
    $wixMsi = Join-Path $BuildDir 'wix-cli-x64.msi'
    Write-Host "Downloading WiX CLI v5.0.2 from $wixMsiUrl ..."
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $wixMsiUrl -OutFile $wixMsi -UseBasicParsing

    if (Test-Path $extractDir) {
        Remove-Item -Recurse -Force $extractDir
    }
    New-Item -ItemType Directory -Force -Path $extractDir | Out-Null

    Write-Host "Extracting WiX CLI v5.0.2 to $extractDir ..."
    $proc = Start-Process -FilePath 'msiexec.exe' `
        -ArgumentList @('/a', "`"$wixMsi`"", '/qn', "TARGETDIR=`"$extractDir`"") `
        -Wait -PassThru
    if ($proc.ExitCode -ne 0) {
        throw "msiexec administrative extract failed with exit code $($proc.ExitCode)."
    }

    $extracted = Get-ChildItem -Path $extractDir -Recurse -Filter 'wix.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $extracted) {
        throw "wix.exe not found after extracting $wixMsi into $extractDir."
    }
    return $extracted.FullName
}

Push-Location $PSScriptRoot
try {
    $winDir = (Get-Location).Path
    $buildDir = Join-Path $winDir '.build'
    New-Item -ItemType Directory -Force -Path $buildDir | Out-Null

    $resolvedVersion = Resolve-Version -Requested $Version -CargoTomlPath (Join-Path $winDir 'Cargo.toml')
    Write-Host "Packaging openwaifu $resolvedVersion for Windows x64"

    if (-not $OutDir) {
        $OutDir = Join-Path $winDir '..\dist'
    }
    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
    $OutDir = (Resolve-Path $OutDir).Path

    if (-not $SkipBuild) {
        $buildParams = @{ Version = $resolvedVersion }
        if ($NoChecks) {
            $buildParams.NoChecks = $true
        }
        elseif ($SkipMoveTests) {
            $buildParams.SkipMoveTests = $true
        }
        & (Join-Path $winDir 'build.ps1') @buildParams
    }

    $stageDir = Join-Path $winDir 'openwaifu'
    $stageExe = Join-Path $stageDir 'openwaifu.exe'
    $portraitsDir = Join-Path $stageDir 'portraits'
    $assetsDir = Join-Path $stageDir 'assets'

    if (-not (Test-Path $stageExe)) {
        throw "Staged executable not found at $stageExe. Run without -SkipBuild first."
    }
    $portraitFiles = @(Get-ChildItem -Path $portraitsDir -Filter '*.png' -File -ErrorAction SilentlyContinue)
    if ($portraitFiles.Count -lt 24) {
        throw "Expected at least 24 portraits in $portraitsDir, found $($portraitFiles.Count)."
    }
    $assetFiles = @(Get-ChildItem -Path $assetsDir -File -ErrorAction SilentlyContinue)
    if ($assetFiles.Count -lt 1) {
        throw "Expected tray assets in $assetsDir, found none."
    }

    $wixPath = Resolve-Wix -Explicit $WixExe -BuildDir $buildDir
    $wixDir = Split-Path -Path $wixPath -Parent
    Write-Host "Using WiX: $wixPath"

    $uiExt = Find-WixExtension -WixDir $wixDir -ExtName 'WixToolset.UI.wixext' -WixBinary $wixPath
    $utilExt = Find-WixExtension -WixDir $wixDir -ExtName 'WixToolset.Util.wixext' -WixBinary $wixPath

    $iconPath = Join-Path $winDir 'assets\AppIcon.ico'
    $licenseRtf = Join-Path $winDir 'installer\License.rtf'
    $wxsPath = Join-Path $winDir 'installer\openwaifu.wxs'
    $updateScriptPath = Join-Path $winDir '..\scripts\update.ps1'
    if (-not (Test-Path $updateScriptPath)) {
        throw "Updater script not found at $updateScriptPath."
    }
    $updateScriptPath = (Resolve-Path $updateScriptPath).Path

    $msiName = "openwaifu-$resolvedVersion-windows-x64.msi"
    $zipName = "openwaifu-$resolvedVersion-windows-x64.zip"
    $msiPath = Join-Path $OutDir $msiName
    $zipPath = Join-Path $OutDir $zipName

    if (Test-Path $msiPath) { Remove-Item -Force $msiPath }
    if (Test-Path $zipPath) { Remove-Item -Force $zipPath }

    $wixArgs = @(
        'build',
        '-arch', 'x64',
        '-ext', $uiExt,
        '-ext', $utilExt,
        '-d', "Version=$resolvedVersion",
        '-d', "StageDir=$stageDir",
        '-d', "IconPath=$iconPath",
        '-d', "LicenseRtf=$licenseRtf",
        '-d', "UpdateScript=$updateScriptPath",
        '-o', $msiPath,
        $wxsPath
    )
    Invoke-Native -FilePath $wixPath -Arguments $wixArgs

    Write-Host "Creating portable zip $zipPath ..."
    Compress-Archive -Path (Join-Path $stageDir '*') -DestinationPath $zipPath -Force

    Write-Host ''
    Write-Host 'Artifacts:'
    foreach ($artifact in @($msiPath, $zipPath)) {
        $item = Get-Item -Path $artifact
        $sizeMb = [Math]::Round($item.Length / 1MB, 2)
        $hash = (Get-FileHash -Path $artifact -Algorithm SHA256).Hash.ToLowerInvariant()
        Write-Host ("  {0} ({1} MB) sha256:{2}" -f $item.FullName, $sizeMb, $hash)
    }
}
finally {
    Pop-Location
}
