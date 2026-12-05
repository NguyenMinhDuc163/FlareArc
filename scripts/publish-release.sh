#!/usr/bin/env bash
set -euo pipefail
bash "$(dirname "${BASH_SOURCE[0]}")/validate-version.sh"
: "${GH_REPO:?GitHub repository is required}"
: "${GITHUB_SHA:?The build commit is required}"
: "${RELEASE_ARCHIVE:?Release archive is required}"
: "${RELEASE_CHECKSUM:?Release checksum is required}"
test -s "$RELEASE_ARCHIVE"
test -s "$RELEASE_CHECKSUM"
tag="v${FLAREARC_VERSION}"

if ! git rev-parse --verify "refs/tags/${tag}^{commit}" >/dev/null 2>&1; then
    if ! gh api --method POST "repos/${GH_REPO}/git/refs" -f "ref=refs/tags/${tag}" -f "sha=${GITHUB_SHA}" >/dev/null; then
        echo "Tag creation did not complete; checking whether the correct tag already exists." >&2
    fi
fi
commit="$(gh api "repos/${GH_REPO}/commits/${tag}" --jq '.sha')"
if [[ "$commit" != "$GITHUB_SHA" ]]; then
    echo "Tag ${tag} belongs to another commit. Set a new FLAREARC_VERSION manually in ci.yml." >&2
    exit 1
fi

if gh release view "$tag" --repo "$GH_REPO" --json tagName >/dev/null; then
    gh release upload "$tag" "$RELEASE_ARCHIVE" "$RELEASE_CHECKSUM" --repo "$GH_REPO" --clobber
else
    args=(--repo "$GH_REPO" --verify-tag --title "$tag" --generate-notes)
    if [[ "$FLAREARC_VERSION" == *-* ]]; then
        args+=(--prerelease --latest=false)
    else
        args+=(--latest)
    fi
    gh release create "$tag" "$RELEASE_ARCHIVE" "$RELEASE_CHECKSUM" "${args[@]}"
fi
