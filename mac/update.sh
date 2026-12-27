#!/bin/bash
# Get the latest openwaifu, rebuild the app and open it again. Saved looks and settings are kept.
set -euo pipefail

# In a function, so bash has read all of it before the pull can change this file.
main() {
    cd "$(dirname "$0")"
    if ! git rev-parse --git-dir > /dev/null 2>&1; then
        echo "This copy was not downloaded with git, so it cannot update itself. Clone it again with the command in the README."; exit 1
    fi
    if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
        echo "You have changed some files, so nothing was updated. Commit or stash these first:"; git status --short --untracked-files=no; exit 1
    fi
    echo "Looking for a newer version..."
    if ! git pull --quiet --ff-only; then
        echo "Could not get the latest version. Check your connection, and that this branch has no commits of its own. Your app is unchanged."; exit 1
    fi

    # The version built last time, so an update that failed halfway is picked up again.
    local now; now=$(git rev-parse HEAD)
    if [ -d openwaifu.app ] && [ "$(cat .build/updated 2> /dev/null || true)" = "$now" ]; then
        echo "Already up to date."; exit 0
    fi

    echo "Building the new version. This takes a minute or so."
    if ! ./build.sh --no-checks; then echo "The build failed. Your app is unchanged."; exit 1; fi
    echo "$now" > .build/updated

    # Close only the copies that live in this folder, including one from before the new name.
    local pid path
    while read -r pid path; do
        case "$path" in "$PWD/openwaifu.app/"*|"$PWD/Desktop Mascot.app/"*) kill "$pid" 2> /dev/null || true ;; esac
    done < <(ps -axo pid=,comm=)
    sleep 1
    open "$PWD/openwaifu.app"
    echo "Updated to $(git log -1 --format='%h, %cd' --date=short)."
    if [ -d "Desktop Mascot.app" ]; then echo "The old \"Desktop Mascot.app\" is no longer needed. You can move it to the Trash."; fi
}
main "$@"; exit
