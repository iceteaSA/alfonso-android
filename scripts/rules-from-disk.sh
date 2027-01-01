#!/usr/bin/env bash
# Tries a change of the rules that the three apps share (https://github.com/cortexkit/alfonso-rules) before it's published there.
#
# scripts/rules-from-disk.sh on [<checkout of alfonso-rules>]   builds with the files of that checkout, as they are now. Without a
#                                                              folder it's the checkout beside this repository
# scripts/rules-from-disk.sh off                               builds with the commit that rust/Cargo.toml names
#
# The files are copied, because a build server gets only what lies in this repository. After another change over there: on again.
# scripts/check.sh refuses a commit that has any of it.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

WHERE=https://github.com/cortexkit/alfonso-rules.git
COPY=rules-from-disk
MARK="# From here on: scripts/rules-from-disk.sh"

off() {
  rm -rf "$COPY"
  if grep -qF "$MARK" rust/Cargo.toml; then
    # Everything from the mark on, and the empty line before it.
    python3 - "$MARK" <<'END'
import sys
from pathlib import Path

file = Path("rust/Cargo.toml")
file.write_text(file.read_text().split(sys.argv[1])[0].rstrip("\n") + "\n")
END
  fi
}

# Writes into the lock file where the crates come from now, and leaves the version of everything else as it is.
lock() {
  (cd rust && cargo metadata --format-version 1 >/dev/null)
}

# The names of the crates that come from disk now.
from_disk() {
  python3 - "$MARK" <<'END'
import re
import sys
from pathlib import Path

ours = Path("rust/Cargo.toml").read_text().split(sys.argv[1])[1]
print("\n".join(re.findall(r"(?m)^([a-z-]+) = ", ours)))
END
}

case "${1:-}" in
on)
  from="${2:-$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")/../alfonso-rules}"
  if [ ! -d "$from/crates" ]; then
    echo "$from is no checkout of alfonso-rules" >&2
    exit 1
  fi
  off
  mkdir "$COPY"
  tar -C "$from" -cf - Cargo.toml crates | tar -C "$COPY" -xf -
  {
    printf '\n%s\n[patch."%s"]\n' "$MARK" "$WHERE"
    for crate in "$COPY"/crates/*/; do
      crate="$(basename "$crate")"
      # Cargo warns of a replacement that nobody uses.
      if grep -q "^$crate = .*$WHERE" rust/Cargo.toml; then
        echo "$crate = { path = \"../$COPY/crates/$crate\" }"
      fi
    done
  } >>rust/Cargo.toml
  # With another version than the locked one, Cargo would go on building the locked commit, and every test would be about that. A crate
  # that isn't locked yet is new, and Cargo takes it by itself.
  crates="$(from_disk | while read -r crate; do if grep -qx "name = \"$crate\"" rust/Cargo.lock; then echo "$crate"; fi; done)"
  # Without a name, Cargo would update everything.
  [ -n "$crates" ]
  # shellcheck disable=SC2046
  (cd rust && cargo update --quiet $(printf -- '-p %s ' $crates))
  if grep -qF "[[patch.unused]]" rust/Cargo.lock; then
    echo "Cargo doesn't use all of these files. See [[patch.unused]] in rust/Cargo.lock" >&2
    exit 1
  fi
  echo "builds with the files of $from"
  ;;
off)
  off
  lock
  echo "builds with $(sed -n 's/^phone-signed = .*rev = "\([0-9a-f]*\)".*/\1/p' rust/Cargo.toml)"
  ;;
*)
  sed -n '2,10p' "${BASH_SOURCE[0]}" >&2
  exit 2
  ;;
esac
