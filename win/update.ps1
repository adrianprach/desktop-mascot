# Get the latest openwaifu, rebuild the app and open it again. Saved looks and settings are kept.
$ErrorActionPreference = 'Stop'

$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
$env:PATH = "$cargoBin;$env:PATH"

function Invoke-GitCapture {
    param(
        [string[]]$Arguments = @()
    )
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $output = & git @Arguments 2>&1
        $code = $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $prevEap
    }
    return [PSCustomObject]@{
        ExitCode = $code
        Output   = $output
    }
}

function Invoke-Update {
    Push-Location $PSScriptRoot
    try {
        $gitCheck = Invoke-GitCapture -Arguments @('rev-parse', '--git-dir')
        if ($gitCheck.ExitCode -ne 0) {
            Write-Host 'This copy was not downloaded with git, so it cannot update itself. Clone it again with the command in the README.'
            exit 1
        }

        $dirty = Invoke-GitCapture -Arguments @('status', '--porcelain', '--untracked-files=no')
        if ($dirty.ExitCode -ne 0) {
            Write-Host 'Could not check git status.'
            exit 1
        }
        $dirtyText = ($dirty.Output | Out-String).Trim()
        if ($dirtyText.Length -gt 0) {
            Write-Host 'You have changed some files, so nothing was updated. Commit or stash these first:'
            $shortStatus = Invoke-GitCapture -Arguments @('status', '--short', '--untracked-files=no')
            foreach ($line in $shortStatus.Output) {
                Write-Host $line
            }
            exit 1
        }

        Write-Host 'Looking for a newer version...'
        $pull = Invoke-GitCapture -Arguments @('pull', '--quiet', '--ff-only')
        if ($pull.ExitCode -ne 0) {
            Write-Host 'Could not get the latest version. Check your connection, and that this branch has no commits of its own. Your app is unchanged.'
            exit 1
        }

        $headRes = Invoke-GitCapture -Arguments @('rev-parse', 'HEAD')
        if ($headRes.ExitCode -ne 0) {
            Write-Host 'Could not read current git commit.'
            exit 1
        }
        $now = ($headRes.Output | Out-String).Trim()

        $exePath = Join-Path (Get-Location).Path 'openwaifu\openwaifu.exe'
        $updatedFile = '.build\updated'
        $lastUpdated = ''
        if (Test-Path $updatedFile) {
            $lastUpdated = (Get-Content -Path $updatedFile -Raw -ErrorAction SilentlyContinue)
            if ($null -eq $lastUpdated) {
                $lastUpdated = ''
            }
            $lastUpdated = $lastUpdated.Trim()
        }

        if ((Test-Path $exePath) -and ($lastUpdated -eq $now)) {
            Write-Host 'Already up to date.'
            exit 0
        }

        Write-Host 'Building the new version. This takes a minute or so.'
        $buildOk = $true
        try {
            & '.\build.ps1' -NoChecks
            if ($LASTEXITCODE -and $LASTEXITCODE -ne 0) {
                $buildOk = $false
            }
        }
        catch {
            Write-Host $_
            $buildOk = $false
        }

        if (-not $buildOk) {
            Write-Host 'The build failed. Your app is unchanged.'
            exit 1
        }

        New-Item -ItemType Directory -Force -Path '.build' | Out-Null
        Set-Content -Path $updatedFile -Value $now -NoNewline -Encoding Ascii

        # Stop only processes whose executable path starts with $PWD\openwaifu\openwaifu.exe.
        $procs = Get-CimInstance -ClassName Win32_Process -Filter "Name = 'openwaifu.exe'" -ErrorAction SilentlyContinue
        $stopped = $false
        foreach ($p in $procs) {
            if ($p.ExecutablePath -and $p.ExecutablePath.StartsWith($exePath, [System.StringComparison]::OrdinalIgnoreCase)) {
                Stop-Process -Id $p.ProcessId -Force -ErrorAction SilentlyContinue
                $stopped = $true
            }
        }
        if ($stopped) {
            Start-Sleep -Seconds 1
        }

        Start-Process -FilePath $exePath -WorkingDirectory (Split-Path $exePath -Parent)

        $commitInfo = Invoke-GitCapture -Arguments @('log', '-1', '--format=%h, %cd', '--date=short')
        $stamp = ($commitInfo.Output | Out-String).Trim()
        Write-Host "Updated to $stamp."
    }
    finally {
        Pop-Location
    }
}

Invoke-Update
