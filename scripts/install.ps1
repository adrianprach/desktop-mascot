# Install openwaifu on Windows: gets the latest release, checks it, installs it for you and opens it.
#   irm https://raw.githubusercontent.com/adrianprach/openwaifu/main/scripts/install.ps1 | iex
# update.ps1 does the work, and also installs when there is no copy yet. PowerShell 5.1 compatible.
$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$updater = Invoke-RestMethod -Uri 'https://raw.githubusercontent.com/adrianprach/openwaifu/main/scripts/update.ps1' -UseBasicParsing
& ([scriptblock]::Create($updater)) @args
