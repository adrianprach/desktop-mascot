# Update an installed openwaifu copy (from GitHub Releases, a local build, or an MSI file).
# Saved looks and settings in %APPDATA%\openwaifu are kept.
# PowerShell 5.1 compatible. Works both as a file and via:
#   irm https://raw.githubusercontent.com/adrianprach/openwaifu/main/scripts/update.ps1 | iex
[CmdletBinding()]
param(
    [string]$Version = '',
    [switch]$Check,
    [switch]$Force,
    [switch]$Quiet,
    [switch]$NoLaunch,
    [switch]$Local,
    [string]$MsiPath = '',
    [string]$Repo = 'adrianprach/openwaifu'
)

$ErrorActionPreference = 'Stop'

# Wrapped in a function so PowerShell parses the full script into memory before
# msiexec replaces %LOCALAPPDATA%\Programs\openwaifu\update.ps1.
function Invoke-ReleaseUpdate {
    param(
        [string]$Version,
        [switch]$Check,
        [switch]$Force,
        [switch]$Quiet,
        [switch]$NoLaunch,
        [switch]$Local,
        [string]$MsiPath,
        [string]$Repo
    )

    function Get-InstalledVersion {
        param([string]$ExePath)
        if (-not (Test-Path $ExePath)) {
            return $null
        }
        try {
            $vi = (Get-Item -Path $ExePath).VersionInfo.ProductVersion
            if ($vi) {
                $clean = $vi.Trim().TrimStart('v')
                if ($clean -match '^\d+\.\d+\.\d+') {
                    return $Matches[0]
                }
            }
        }
        catch {
            # Fall back to --version below.
        }
        try {
            $out = & $ExePath --version | Out-String
            if ($out -match 'openwaifu\s+v?(\d+\.\d+\.\d+)') {
                return $Matches[1]
            }
        }
        catch {
            return $null
        }
        return $null
    }

    function Compare-SemVer {
        param([string]$A, [string]$B)
        if ($A -notmatch '^\d+\.\d+\.\d+$' -or $B -notmatch '^\d+\.\d+\.\d+$') {
            return [string]::Compare($A, $B, [System.StringComparison]::OrdinalIgnoreCase)
        }
        return ([version]$A).CompareTo([version]$B)
    }

    function Stop-InstalledApp {
        param([string]$InstallDir)
        $prefix = $InstallDir.TrimEnd('\') + '\'
        $procs = Get-CimInstance -ClassName Win32_Process -Filter "Name = 'openwaifu.exe'" -ErrorAction SilentlyContinue
        $stopped = $false
        foreach ($p in $procs) {
            if ($p.ExecutablePath -and $p.ExecutablePath.StartsWith($prefix, [System.StringComparison]::OrdinalIgnoreCase)) {
                Stop-Process -Id $p.ProcessId -Force -ErrorAction SilentlyContinue
                $stopped = $true
            }
        }
        if ($stopped) {
            Start-Sleep -Milliseconds 500
        }
    }

    function Get-RepoRoot {
        $candidates = @()
        if ($PSScriptRoot) {
            $parent = Split-Path -Path $PSScriptRoot -Parent
            if ($parent) {
                $candidates += $parent
            }
            $candidates += $PSScriptRoot
        }
        $candidates += (Get-Location).Path
        foreach ($dir in $candidates) {
            $pkg = Join-Path $dir 'win\package.ps1'
            if (Test-Path $pkg) {
                return (Resolve-Path $dir).Path
            }
        }
        return $null
    }

    $installDir = Join-Path $env:LOCALAPPDATA 'Programs\openwaifu'
    $installedExe = Join-Path $installDir 'openwaifu.exe'
    $installedVer = Get-InstalledVersion -ExePath $installedExe

    $tempDir = $null
    try {
        $msiToInstall = $null

        if ($MsiPath) {
            if (-not (Test-Path $MsiPath)) {
                Write-Host "MSI file not found: $MsiPath"
                return 1
            }
            $msiToInstall = (Resolve-Path $MsiPath).Path
            Write-Host ("Installed: {0}" -f $(if ($installedVer) { "v$installedVer" } else { 'not installed' }))
            Write-Host "Using MSI: $msiToInstall"
        }
        elseif ($Local) {
            $repoRoot = Get-RepoRoot
            if (-not $repoRoot) {
                Write-Host 'Could not locate the openwaifu checkout (win\package.ps1 not found). Run -Local from the repo or pass -MsiPath.'
                return 1
            }
            $pkgScript = Join-Path $repoRoot 'win\package.ps1'
            Write-Host ("Installed: {0}" -f $(if ($installedVer) { "v$installedVer" } else { 'not installed' }))
            Write-Host "Building local MSI via $pkgScript -NoChecks ..."
            & $pkgScript -NoChecks
            $distDir = Join-Path $repoRoot 'dist'
            $latestMsi = Get-ChildItem -Path $distDir -Filter 'openwaifu-*-windows-x64.msi' -File -ErrorAction SilentlyContinue |
                Sort-Object -Property LastWriteTimeUtc -Descending |
                Select-Object -First 1
            if (-not $latestMsi) {
                Write-Host "No MSI found in $distDir after building."
                return 1
            }
            $msiToInstall = $latestMsi.FullName
            Write-Host "Built local MSI: $msiToInstall"
        }
        else {
            [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
            $headers = @{
                'User-Agent' = 'openwaifu-updater'
                'Accept'     = 'application/vnd.github+json'
            }

            if ($Version) {
                $cleanReq = $Version.Trim().TrimStart('v')
                $apiUrl = "https://api.github.com/repos/$Repo/releases/tags/v$cleanReq"
            }
            else {
                $apiUrl = "https://api.github.com/repos/$Repo/releases/latest"
            }

            $release = $null
            try {
                $release = Invoke-RestMethod -Uri $apiUrl -Headers $headers -UseBasicParsing
            }
            catch {
                $statusCode = $null
                if ($_.Exception.Response -and $_.Exception.Response.StatusCode) {
                    $statusCode = [int]$_.Exception.Response.StatusCode
                }
                if ($statusCode -eq 404) {
                    Write-Host ("Installed: {0}" -f $(if ($installedVer) { "v$installedVer" } else { 'not installed' }))
                    if ($Version) {
                        Write-Host "Release v$($Version.Trim().TrimStart('v')) was not found for $Repo."
                    }
                    else {
                        Write-Host "No published GitHub release found for $Repo yet."
                    }
                    if ($Check) {
                        return 0
                    }
                    return 1
                }
                throw
            }

            $tagName = [string]$release.tag_name
            $targetVer = $tagName.Trim().TrimStart('v')
            $msiAsset = $release.assets | Where-Object { $_.name -like 'openwaifu-*-windows-x64.msi' } | Select-Object -First 1
            if (-not $msiAsset) {
                Write-Host "Release $tagName does not contain a Windows MSI asset (openwaifu-*-windows-x64.msi)."
                return 1
            }
            $sumsAsset = $release.assets | Where-Object { $_.name -eq 'SHA256SUMS.txt' } | Select-Object -First 1

            Write-Host ("Installed: {0}" -f $(if ($installedVer) { "v$installedVer" } else { 'not installed' }))
            Write-Host ("Latest:    v{0}" -f $targetVer)

            $isUpToDate = $installedVer -and ((Compare-SemVer -A $installedVer -B $targetVer) -ge 0)
            if ($Check) {
                if ($isUpToDate) {
                    Write-Host "Already up to date (v$installedVer)."
                }
                elseif ($installedVer) {
                    Write-Host "Update available: v$installedVer -> v$targetVer"
                }
                else {
                    Write-Host "openwaifu is not installed yet. Run without -Check to install v$targetVer."
                }
                return 0
            }

            if ($isUpToDate -and -not $Force) {
                Write-Host "Already up to date (v$installedVer)."
                return 0
            }

            $tempDir = Join-Path ([IO.Path]::GetTempPath()) ("openwaifu-update-" + [Guid]::NewGuid().ToString('N'))
            New-Item -ItemType Directory -Force -Path $tempDir | Out-Null

            $downloadedMsi = Join-Path $tempDir $msiAsset.name
            Write-Host "Downloading $($msiAsset.name) ..."
            Invoke-WebRequest -Uri $msiAsset.browser_download_url -OutFile $downloadedMsi -Headers $headers -UseBasicParsing

            if ($sumsAsset) {
                $sumsPath = Join-Path $tempDir 'SHA256SUMS.txt'
                Invoke-WebRequest -Uri $sumsAsset.browser_download_url -OutFile $sumsPath -Headers $headers -UseBasicParsing
                $expectedHash = $null
                foreach ($line in (Get-Content -Path $sumsPath)) {
                    if ($line -match '^([0-9a-fA-F]{64})\s+\*?(.+)$') {
                        $hashVal = $Matches[1].ToLowerInvariant()
                        $fileName = $Matches[2].Trim()
                        if ($fileName -eq $msiAsset.name) {
                            $expectedHash = $hashVal
                            break
                        }
                    }
                }
                if (-not $expectedHash) {
                    throw "SHA256SUMS.txt did not contain an entry for $($msiAsset.name)."
                }
                $actualHash = (Get-FileHash -Path $downloadedMsi -Algorithm SHA256).Hash.ToLowerInvariant()
                if ($actualHash -ne $expectedHash) {
                    throw "SHA-256 mismatch for $($msiAsset.name): expected $expectedHash, got $actualHash."
                }
                Write-Host "Verified SHA-256 checksum."
            }

            $msiToInstall = $downloadedMsi
        }

        if ($Check) {
            return 0
        }

        Stop-InstalledApp -InstallDir $installDir

        $uiFlag = if ($Quiet) { '/qn' } else { '/passive' }
        Write-Host "Installing $([IO.Path]::GetFileName($msiToInstall)) ..."
        $proc = Start-Process -FilePath 'msiexec.exe' `
            -ArgumentList @('/i', "`"$msiToInstall`"", $uiFlag, '/norestart') `
            -Wait -PassThru
        if ($proc.ExitCode -ne 0 -and $proc.ExitCode -ne 3010) {
            throw "msiexec failed with exit code $($proc.ExitCode)."
        }

        $newVer = Get-InstalledVersion -ExePath $installedExe
        $verLabel = if ($newVer) { "v$newVer" } else { 'latest version' }
        Write-Host "Updated openwaifu to $verLabel (saved looks and settings in %APPDATA%\openwaifu are kept)."

        if (-not $NoLaunch -and (Test-Path $installedExe)) {
            Start-Process -FilePath $installedExe -WorkingDirectory $installDir
        }
        return 0
    }
    finally {
        if ($tempDir -and (Test-Path $tempDir)) {
            Remove-Item -Recurse -Force $tempDir -ErrorAction SilentlyContinue
        }
    }
}

$exitCode = Invoke-ReleaseUpdate `
    -Version $Version `
    -Check:$Check `
    -Force:$Force `
    -Quiet:$Quiet `
    -NoLaunch:$NoLaunch `
    -Local:$Local `
    -MsiPath $MsiPath `
    -Repo $Repo

if ($PSCommandPath) {
    exit $exitCode
}
