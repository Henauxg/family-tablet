#!/bin/bash
# Publishes the version of Cargo.toml as a release on GitHub, from any computer: `just release`.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

stop() { echo "$*" >&2; exit 1; }
is_committed() { [ -z "$(git status --porcelain)" ]; }

gh auth status > /dev/null || stop "sign in to GitHub first: gh auth login"
is_committed || stop "there are changes that are not committed: commit them first"
commit=$(git rev-parse HEAD)
git fetch --quiet origin main
git merge-base --is-ancestor "$commit" FETCH_HEAD || stop "this commit is not on GitHub's main branch: push it first"
package_id=$(cargo pkgid -p family_tablet_server)
version=${package_id##*[#@]}
tag=v$version
existing=$(git ls-remote --tags origin "refs/tags/$tag")
[ -z "$existing" ] || stop "$tag is already released: change the version in Cargo.toml"

echo "== releasing $tag: $(git log -1 --format='%h %s')"
just check
just check-phone-app
bash scripts/package.sh
is_committed && [ "$(git rev-parse HEAD)" = "$commit" ] || stop "the code changed during the build: start again"

gh release create "$tag" target/package/*.tar.gz target/package/*.sha256 target/package/*.apk target/package/*.txt \
    --target "$commit" --title "$tag" --generate-notes
