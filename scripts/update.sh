#!/bin/bash
# Update an installed openwaifu.app from GitHub Releases or from a local build.
# Saved looks and settings are kept. Does not strip Gatekeeper quarantine attributes.
# Usage: ./scripts/update.sh [--version X.Y.Z] [--check] [--force] [--no-launch] [--local] [--app <path>] [--repo <owner/repo>]
set -euo pipefail

main() {
    local version=""
    local check=0
    local force=0
    local no_launch=0
    local local_build=0
    local app_path=""
    local repo="adrianprach/openwaifu"

    while [ $# -gt 0 ]; do
        case "$1" in
            --version)
                version="${2#v}"
                shift 2
                ;;
            --check)
                check=1
                shift
                ;;
            --force)
                force=1
                shift
                ;;
            --no-launch)
                no_launch=1
                shift
                ;;
            --local)
                local_build=1
                shift
                ;;
            --app)
                app_path="$2"
                shift 2
                ;;
            --repo)
                repo="$2"
                shift 2
                ;;
            -h|--help)
                echo "Usage: update.sh [--version X.Y.Z] [--check] [--force] [--no-launch] [--local] [--app <path>] [--repo <owner/repo>]"
                return 0
                ;;
            *)
                echo "Unknown option: $1" >&2
                return 2
                ;;
        esac
    done

    if [ -z "$app_path" ]; then
        if [ -d "/Applications/openwaifu.app" ]; then
            app_path="/Applications/openwaifu.app"
        elif [ -d "$HOME/Applications/openwaifu.app" ]; then
            app_path="$HOME/Applications/openwaifu.app"
        else
            app_path="/Applications/openwaifu.app"
        fi
    fi

    local installed_ver=""
    if [ -f "$app_path/Contents/Info.plist" ] && [ -x /usr/libexec/PlistBuddy ]; then
        installed_ver="$(/usr/libexec/PlistBuddy -c "Print :CFBundleShortVersionString" "$app_path/Contents/Info.plist" 2>/dev/null || true)"
        installed_ver="${installed_ver#v}"
    fi

    local tmp_dir
    tmp_dir="$(mktemp -d)"
    # Filled in now, because tmp_dir is gone by the time the script exits.
    trap "rm -rf '$tmp_dir'" EXIT

    local new_app=""

    if [ "$local_build" -eq 1 ]; then
        local script_dir repo_root=""
        if [ -n "${BASH_SOURCE[0]:-}" ] && [ -f "${BASH_SOURCE[0]}" ]; then
            script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
            if [ -f "$script_dir/../mac/package.sh" ]; then
                repo_root="$(cd "$script_dir/.." && pwd)"
            fi
        fi
        if [ -z "$repo_root" ] && [ -f "$PWD/mac/package.sh" ]; then
            repo_root="$PWD"
        fi
        if [ -z "$repo_root" ]; then
            echo "Could not locate mac/package.sh. Run --local from the openwaifu checkout." >&2
            return 1
        fi

        echo "Installed: ${installed_ver:+v}${installed_ver:-not installed}"
        echo "Building local universal package via $repo_root/mac/package.sh ..."
        bash "$repo_root/mac/package.sh" ${version:+"$version"}

        local zip_file
        zip_file="$(ls -t "$repo_root"/dist/openwaifu-*-macos-universal.zip 2>/dev/null | head -n 1 || true)"
        if [ -n "$zip_file" ]; then
            ditto -x -k "$zip_file" "$tmp_dir/extract"
            new_app="$tmp_dir/extract/openwaifu.app"
        elif [ -d "$repo_root/mac/.build/openwaifu.app" ]; then
            new_app="$repo_root/mac/.build/openwaifu.app"
        else
            echo "Built app bundle not found in dist/ or mac/.build/." >&2
            return 1
        fi
    else
        local api_url
        if [ -n "$version" ]; then
            api_url="https://api.github.com/repos/$repo/releases/tags/v$version"
        else
            api_url="https://api.github.com/repos/$repo/releases/latest"
        fi

        local resp_file="$tmp_dir/release.json"
        local http_code
        http_code="$(curl -sSL -H "Accept: application/vnd.github+json" -H "User-Agent: openwaifu-updater" -w "%{http_code}" -o "$resp_file" "$api_url")"
        if [ "$http_code" = "404" ]; then
            echo "Installed: ${installed_ver:+v}${installed_ver:-not installed}"
            if [ -n "$version" ]; then
                echo "Release v$version was not found for $repo."
            else
                echo "No published GitHub release found for $repo yet."
            fi
            [ "$check" -eq 1 ] && return 0
            return 1
        elif [ "$http_code" -lt 200 ] || [ "$http_code" -ge 300 ]; then
            echo "GitHub API request failed with HTTP $http_code." >&2
            return 1
        fi

        local parsed tag_name target_ver zip_name zip_url sums_url
        parsed="$(python3 - "$resp_file" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], "r", encoding="utf-8"))
tag = data.get("tag_name", "")
zip_name = ""
zip_url = ""
sums_url = ""
for asset in data.get("assets", []):
    name = asset.get("name", "")
    if name.startswith("openwaifu-") and name.endswith("-macos-universal.zip") and not zip_url:
        zip_name = name
        zip_url = asset.get("browser_download_url", "")
    elif name == "SHA256SUMS.txt":
        sums_url = asset.get("browser_download_url", "")
print(tag)
print(zip_name)
print(zip_url)
print(sums_url)
PY
)"
        tag_name="$(echo "$parsed" | sed -n '1p')"
        zip_name="$(echo "$parsed" | sed -n '2p')"
        zip_url="$(echo "$parsed" | sed -n '3p')"
        sums_url="$(echo "$parsed" | sed -n '4p')"
        target_ver="${tag_name#v}"

        if [ -z "$zip_url" ]; then
            echo "Release $tag_name does not contain a macOS universal zip asset." >&2
            return 1
        fi

        echo "Installed: ${installed_ver:+v}${installed_ver:-not installed}"
        echo "Latest:    v$target_ver"

        local cmp="1"
        if [ -n "$installed_ver" ]; then
            cmp="$(python3 - "$installed_ver" "$target_ver" <<'PY'
import re, sys
def key(v):
    m = re.match(r"^(\d+)\.(\d+)\.(\d+)", v)
    return tuple(int(x) for x in m.groups()) if m else None
a, b = key(sys.argv[1]), key(sys.argv[2])
if a is not None and b is not None:
    print(-1 if a < b else (0 if a == b else 1))
else:
    print(-1 if sys.argv[1] < sys.argv[2] else (0 if sys.argv[1] == sys.argv[2] else 1))
PY
)"
        else
            cmp="-1"
        fi

        if [ "$check" -eq 1 ]; then
            if [ -n "$installed_ver" ] && [ "$cmp" -ge 0 ]; then
                echo "Already up to date (v$installed_ver)."
            elif [ -n "$installed_ver" ]; then
                echo "Update available: v$installed_ver -> v$target_ver"
            else
                echo "openwaifu is not installed at $app_path yet. Run without --check to install v$target_ver."
            fi
            return 0
        fi

        if [ -n "$installed_ver" ] && [ "$cmp" -ge 0 ] && [ "$force" -eq 0 ]; then
            echo "Already up to date (v$installed_ver)."
            return 0
        fi

        local zip_path="$tmp_dir/$zip_name"
        echo "Downloading $zip_name ..."
        curl -fSL -o "$zip_path" "$zip_url"

        if [ -n "$sums_url" ]; then
            local sums_path="$tmp_dir/SHA256SUMS.txt"
            curl -fSL -o "$sums_path" "$sums_url"
            local expected actual
            expected="$(awk -v name="$zip_name" '{f=$2; sub(/^\*/, "", f); if (f==name) print tolower($1)}' "$sums_path" | head -n 1)"
            if [ -z "$expected" ]; then
                echo "SHA256SUMS.txt did not contain an entry for $zip_name." >&2
                return 1
            fi
            actual="$(shasum -a 256 "$zip_path" | awk '{print tolower($1)}')"
            if [ "$actual" != "$expected" ]; then
                echo "SHA-256 mismatch for $zip_name: expected $expected, got $actual." >&2
                return 1
            fi
            echo "Verified SHA-256 checksum."
        fi

        ditto -x -k "$zip_path" "$tmp_dir/extract"
        new_app="$tmp_dir/extract/openwaifu.app"
    fi

    if [ "$check" -eq 1 ]; then
        return 0
    fi

    if [ ! -d "$new_app" ]; then
        echo "Expected openwaifu.app not found in update package." >&2
        return 1
    fi

    # Close only running copies belonging to this app bundle.
    local pid path stopped=0
    while read -r pid path; do
        case "$path" in
            "$app_path/"*)
                kill "$pid" 2>/dev/null || true
                stopped=1
                ;;
        esac
    done < <(ps -axo pid=,comm=)
    if [ "$stopped" -eq 1 ]; then
        sleep 1
    fi

    local parent_dir backup_app=""
    parent_dir="$(dirname "$app_path")"
    mkdir -p "$parent_dir"

    if [ -d "$app_path" ]; then
        backup_app="$tmp_dir/openwaifu.app.backup"
        mv "$app_path" "$backup_app"
    fi

    if ! mv "$new_app" "$app_path"; then
        if [ -n "$backup_app" ] && [ -d "$backup_app" ] && [ ! -d "$app_path" ]; then
            mv "$backup_app" "$app_path" || true
        fi
        echo "Failed to replace $app_path. Previous app was restored." >&2
        return 1
    fi

    local new_ver=""
    if [ -f "$app_path/Contents/Info.plist" ] && [ -x /usr/libexec/PlistBuddy ]; then
        new_ver="$(/usr/libexec/PlistBuddy -c "Print :CFBundleShortVersionString" "$app_path/Contents/Info.plist" 2>/dev/null || true)"
    fi
    echo "Updated $app_path to ${new_ver:+v}${new_ver:-latest version} (saved looks and settings are kept)."

    if [ "$no_launch" -eq 0 ]; then
        open "$app_path"
    fi
}

main "$@"
exit $?
