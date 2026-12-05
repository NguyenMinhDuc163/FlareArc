#!/usr/bin/env bash
# Single release version source for CI image tags, release archives and the compiled UI.
set -euo pipefail
version_file="$(dirname "${BASH_SOURCE[0]}")/../VERSION"
version="$(cat "$version_file")"
# Docker tags cannot contain SemVer build metadata (+...). Do not include a leading v.
if [[ ${#version} -gt 128 || ! "$version" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z]+([.-][0-9A-Za-z]+)*)?$ ]]; then
    echo "VERSION must contain a release such as 1.0.0 or 1.1.0-rc.1 (no leading v, spaces or +metadata)." >&2
    exit 1
fi
printf '%s\n' "$version"
