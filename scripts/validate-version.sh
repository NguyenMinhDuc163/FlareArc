#!/usr/bin/env bash
set -euo pipefail
version="${FLAREARC_VERSION:?Set FLAREARC_VERSION manually in the env section of .github/workflows/ci.yml.}"
if [[ ${#version} -gt 128 || ! "$version" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z]+([.-][0-9A-Za-z]+)*)?$ ]]; then
    echo "FLAREARC_VERSION must contain a release such as 1.0.0 or 1.1.0-rc.1 (no leading v, spaces or +metadata)." >&2
    exit 1
fi
printf '%s\n' "$version"
