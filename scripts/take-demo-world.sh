#!/usr/bin/env bash
# Take the iPhone's demo world without changing any of its files.
# Usage: scripts/take-demo-world.sh <tag, commit or folder>
#
# A tag and a commit are looked up in alfonso-ios, which lies beside this repository, or where ALFONSO_IOS_REPO says. A folder is one that has
# demo-world/ in it, as somebody hands over a world that isn't published yet. All three go through the same checks: the page about the format and
# the folder check/ are those that our player was tested with, every file has its digest, and no file is there that the list doesn't name.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

if [ "$#" -ne 1 ]; then
  echo 'usage: scripts/take-demo-world.sh <tag, commit or folder>' >&2
  exit 2
fi
to=rust/phone-demo/alfonso

mkdir -p target
work="$(mktemp -d "$PWD/target/take-demo-world.XXXXXX")"
trap 'rm -rf "$work"' EXIT
if [ -d "$1" ]; then
  cp -R "$1/demo-world" "$work/demo-world"
  what="the one in $1"
else
  from="${ALFONSO_IOS_REPO:-../alfonso-ios}"
  # A tag goes before anything else of the same name. No branch is taken: it can be another world tomorrow.
  commit="$(git -C "$from" rev-parse --quiet --verify "refs/tags/$1^{commit}")" || {
    [[ "$1" =~ ^[0-9a-f]{7,40}$ ]] || { echo "$from has no tag $1, and it's neither a commit nor a folder" >&2; exit 1; }
    commit="$(git -C "$from" rev-parse --verify "$1^{commit}")"
  }
  # With the time of now: Cargo looks at that to see whether it has to pack the files again.
  git -C "$from" archive "$commit" demo-world | tar -xmf - -C "$work"
  what="$1 at $commit"
fi
# A link could lead to something that no digest was made of.
strange="$(find "$work/demo-world" ! -type f ! -type d)"
if [ -n "$strange" ]; then
  printf 'neither a file nor a folder:\n%s\n' "$strange" >&2
  exit 1
fi

cmp rust/phone-demo/FORMAT.md "$work/demo-world/README.md"
diff -qr rust/phone-demo/check "$work/demo-world/check"
(
  cd "$work/demo-world/alfonso"
  # The upstream list also covers the generator. Check it here; Android only needs the generated data.
  shasum -a 256 --check --quiet SHA256SUMS
  diff <(cut -c67- SHA256SUMS | grep -Fxv ../make-world.py) \
    <(find . -type f ! -path './SHA256SUMS' ! -path './README.md' | LC_ALL=C sort | cut -c3-)
)

rm -rf "$to"
mv "$work/demo-world/alfonso" "$to"
# Keep the untouched manifest and the separately written README under the same copy check as the data.
shasum -a 256 "$to/SHA256SUMS" "$to/README.md" > rust/phone-demo/alfonso.sha256
echo "$to is $what"
