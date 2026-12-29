#!/usr/bin/env bash
# Draws the pictures of the screens anew, and the texts of what TalkBack says beside them. They lie in src/test/pictures of each module,
# and the tests compare each screen with them. Whoever runs this looks at every picture that has changed: git shows them.
#
#   scripts/pictures.sh --pack ui pairing     on a build server: draws those of these modules into target/pictures.tgz
#   scripts/pictures.sh --unpack              here: puts them into the modules, and the ones three times as large into target/pictures/
#
# A picture that no test draws any more is deleted.
#
#   scripts/pictures.sh --language de ui pairing     draws the pages of these modules in German, into target/pictures-de/<module>/, and packs
#                                                    them into target/pictures-de.tgz for a build server to send back. The pictures of the
#                                                    repository stay as they are.
#
# Beside the pictures lie two lists. misfits.txt has what fits in English and not there: a text that is cut off, two that lie over each other,
# a word that is broken without a hyphen, a mark in the wrong line, a button that needs more lines, and what is wider than the page. stayed.txt has the texts that are the
# same in both languages. The picture of a run (flows) draws its words itself, so the lists know nothing of them: look at it.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

case "${1:-}" in
--pack)
  shift
  source scripts/android-env.sh
  rm -rf target/pictures target/pictures.tgz
  tasks=()
  for module in "$@"; do
    tasks+=(":${module//\//:}:testDebugUnitTest")
    # A build server keeps target/ from one branch to the next, and the pictures of the last one would be packed with those of this one.
    rm -rf "target/gradle/$module/pictures"
  done
  # The tests that compare nothing still have to be right, but the pictures come back also when one of them isn't.
  result=0
  ./gradlew --no-daemon --continue "${tasks[@]}" -Palfonso.pictures=new || result=$?
  for module in "$@"; do
    mkdir -p "target/pictures/$module"
    cp -R "target/gradle/$module/pictures/testDebugUnitTest/." "target/pictures/$module/" || true
  done
  tar -czf target/pictures.tgz -C target pictures
  exit "$result"
  ;;
--language)
  language="${2:?which language?}"
  shift 2
  source scripts/android-env.sh
  all="target/pictures-$language"
  rm -rf "$all" "$all.tgz"
  tasks=()
  for module in "$@"; do
    tasks+=(":${module//\//:}:testDebugUnitTest")
    rm -rf "target/gradle/$module/pictures/testDebugUnitTest-$language"
  done
  result=0
  ./gradlew --no-daemon --continue "${tasks[@]}" "-Palfonso.language=$language" || result=$?
  for module in "$@"; do
    drawn="target/gradle/$module/pictures/testDebugUnitTest-$language"
    # Not every module of the list has pages.
    [ -d "$drawn/new" ] || continue
    mkdir -p "$all/$module"
    cp -R "$drawn/new/." "$all/$module/"
    for list in misfits stayed; do
      find "$drawn/$list" -name '*.txt' | LC_ALL=C sort | while read -r file; do
        picture="$(basename "$file" .txt)"
        while IFS= read -r line; do echo "$module/$picture | $line"; done <"$file"
      done >>"$all/$list.txt"
    done
    # A page whose test has stopped before it was drawn would otherwise only be missing.
    comm -13 <(cd "$all/$module" && ls | LC_ALL=C sort) <(cd "$module/src/test/pictures" && ls -- *.png | LC_ALL=C sort) | sed "s|^|not drawn: $module/|"
  done
  wc -l "$all"/*.txt
  tar -czf "$all.tgz" -C target "pictures-$language"
  exit "$result"
  ;;
--unpack)
  rm -rf target/pictures
  tar -xzf target/pictures.tgz -C target
  find target/pictures -type d -name new | while read -r new; do
    module="${new#target/pictures/}"
    module="${module%/new}"
    rm -rf "$module/src/test/pictures"
    mkdir -p "$module/src/test/pictures"
    cp "$new"/* "$module/src/test/pictures/"
    echo "$module: $(find "$module/src/test/pictures" -name '*.png' | wc -l | tr -d ' ') pictures"
  done
  ;;
*)
  sed -n '2,17p' "$0" >&2
  exit 2
  ;;
esac
