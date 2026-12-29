#!/bin/bash
# Makes the version's tag, or takes it back: tag.sh make|remove
# Only administrators may make tags, and this repository's one deploy key,
# whose private half is TAG_KEY. It can't change `main`.
set -euo pipefail
word=$1
[[ "$VERSION" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "::error::Not a version to tag"; exit 1; }
[ "$MODE" = publish ] || { echo "::error::This run is a test"; exit 1; }
[ -n "${TAG_KEY:-}" ] || { echo "::error::TAG_KEY isn't set"; exit 1; }

umask 077
keys=$(mktemp -d)
trap 'rm -rf "$keys"' EXIT
printf '%s\n' "$TAG_KEY" | tr -d '\r' >"$keys/tag"
# GitHub's own keys, from its documentation, so no other machine can answer
cp "$(dirname "$0")/github-hosts.txt" "$keys/hosts"
export GIT_SSH_COMMAND="ssh -i '$keys/tag' -o IdentitiesOnly=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile='$keys/hosts'"
address=${TAG_ADDRESS:-git@github.com:$GITHUB_REPOSITORY.git}
case $word in
make) git push --quiet "$address" "$GITHUB_SHA:refs/tags/$VERSION" ;;
remove) git push --quiet "$address" ":refs/tags/$VERSION" ;;
*) echo "::error::Neither make nor remove"; exit 2 ;;
esac
echo "Tag $VERSION: $word"
