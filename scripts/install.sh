#!/bin/bash
# Install openwaifu on a Mac: gets the latest release, checks it, puts it in Applications and opens it.
#   curl -fsSL https://raw.githubusercontent.com/adrianprach/openwaifu/main/scripts/install.sh | bash
# Takes the same options as update.sh, which does the work, such as --version X.Y.Z or --no-launch.
set -euo pipefail

main() {
    if [ "$(uname -s)" != "Darwin" ]; then
        echo "This installs the Mac version. On Windows, use scripts/install.ps1." >&2
        return 1
    fi
    local system here updater temp
    system="$(sw_vers -productVersion)"
    if [ "${system%%.*}" -lt 14 ]; then
        echo "openwaifu needs macOS 14 or later. This Mac has $system." >&2
        return 1
    fi

    here="${BASH_SOURCE[0]:-}"
    updater="$(dirname "${here:-.}")/update.sh"
    if [ -z "$here" ] || [ ! -f "$updater" ]; then
        temp="$(mktemp -d)"
        trap "rm -rf '$temp'" EXIT
        updater="$temp/update.sh"
        curl -fsSL -o "$updater" https://raw.githubusercontent.com/adrianprach/openwaifu/main/scripts/update.sh
    fi
    bash "$updater" "$@"
}

main "$@"
