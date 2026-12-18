#!/usr/bin/env bash
# Print the Flathub manifest for a released tag: fills TAG, COMMIT and the dist tarball SHA256 in
# io.github.saumilp.kaalchakra.yml. The tag must already have a GitHub release with kaalchakra-desktop-dist-<tag>.tar.gz.
#   packaging/flatpak/release-manifest.sh v0.3.0 > /path/to/flathub-repo/io.github.saumilp.kaalchakra.yml
set -euo pipefail
tag="${1:?usage: release-manifest.sh vX.Y.Z}"
cd "$(dirname "$0")"
commit="$(git ls-remote https://github.com/SaumilP/KaalChakra.git "refs/tags/${tag}^{}" | cut -f1)"
[ -n "$commit" ] || commit="$(git ls-remote https://github.com/SaumilP/KaalChakra.git "refs/tags/${tag}" | cut -f1)"
[ -n "$commit" ] || { echo "tag $tag not found" >&2; exit 1; }
sum="$(curl -sSfL "https://github.com/SaumilP/KaalChakra/releases/download/${tag}/kaalchakra-desktop-dist-${tag}.tar.gz" | sha256sum | cut -d' ' -f1)"
sed -e "s/tag: TAG/tag: ${tag}/" -e "s/commit: COMMIT/commit: ${commit}/" -e "s/sha256: SHA256/sha256: ${sum}/" \
    -e "s#download/TAG/kaalchakra-desktop-dist-TAG#download/${tag}/kaalchakra-desktop-dist-${tag}#" \
    io.github.saumilp.kaalchakra.yml
