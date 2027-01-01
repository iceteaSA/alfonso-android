#!/usr/bin/env bash
# Everything that has to be right before a commit lands on master: the layout of
# the repository, the length of the files, the Rust workspace, and the finished app.
#
# scripts/check.sh          all of it
# scripts/check.sh layout   only what needs no compiler and no network
# scripts/check.sh rust     that, and the Rust workspace
# scripts/check.sh app      that, and the app

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

part="${1:-all}"
case "$part" in
all | layout | rust | app) ;;
*)
  echo "scripts/check.sh knows layout, rust and app, not \"$part\"" >&2
  exit 2
  ;;
esac

scripts/check-cortexkit-layout.sh

# Build servers receive untracked scripts too. Those scripts and their output
# belong only to the local run and must not enter the repository.
scratch=$(git ls-files -- ':(glob)**/zz-*' ':(glob)**/target/**')
if [ -n "$scratch" ]; then
  printf 'Local build files are tracked:\n%s\n' "$scratch" >&2
  exit 1
fi

# These recorded tool calls are unchanged copies, so the checksums cover exactly the files that came with them.
for folder in rust/phone-display/fixtures/occipital-call-view; do
  (
    cd "$folder"
    shasum -a 256 --check --quiet SHA256SUMS
    if ! diff <(cut -c67- SHA256SUMS) <(find . -type f ! -name SHA256SUMS ! -path './target/*' | LC_ALL=C sort); then
      echo "$folder has files that aren't in the original" >&2
      exit 1
    fi
  )
done

# A try with rules that aren't published yet stays here (scripts/rules-from-disk.sh).
if git grep -q '^\[patch' -- '*Cargo.toml' || [ -n "$(git ls-files -- rules-from-disk)" ]; then
  echo "a commit can't have rules from the disk: scripts/rules-from-disk.sh off" >&2
  exit 1
fi

# The two demo apps ship the same world (scripts/take-demo-world.sh). The generator is checked at import and stays upstream.
shasum -a 256 --check --quiet rust/phone-demo/alfonso.sha256
(
  cd rust/phone-demo/alfonso
  sums="$(grep -v '  \.\./make-world\.py$' SHA256SUMS)"
  shasum -a 256 --check --quiet <<< "$sums"
  if ! diff <(cut -c67- <<< "$sums") <(find . -type f ! -path './SHA256SUMS' ! -path './README.md' | LC_ALL=C sort | cut -c3-); then
    echo 'rust/phone-demo/alfonso has files that are not in the original' >&2
    exit 1
  fi
)

# A longer file rebuilds slowly and is read by nobody as a whole. Tests, recorded
# samples and generated files may be longer.
long="$(git ls-files -- '*.rs' '*.kt' '*.kts' '*.py' '*.sh' | grep -vE '(^|/)(tests?|androidTest|fixtures|generated|generatedTest)/' | while read -r file; do
  lines="$(wc -l <"$file")"
  if [ "$lines" -gt 5000 ]; then echo "  $file has $lines lines"; fi
done)"
if [ -n "$long" ]; then
  printf 'files with more than 5,000 lines, split them by area:\n%s\n' "$long" >&2
  exit 1
fi

# Also when somebody has changed the generated code by hand.
# A file that isn't made any more has no sum, so the list of the files is compared, too.
if ! shasum -a 256 --check --quiet rust/phone-flat/written.sha256 ||
  ! diff <(cut -c67- rust/phone-flat/written.sha256) <(echo rust/phone-flat/bridge.fbs && find bridge/src/generated/java rust/phone-flat/src/generated -type f | LC_ALL=C sort); then
  echo "the schema of the bridge and its generated code don't belong together: scripts/mirror.sh" >&2
  exit 1
fi

# Two libraries of one app are built with one Rust.
if ! diff <(grep channel rust/rust-toolchain.toml) <(grep channel diagram/rust/rust-toolchain.toml); then
  echo "rust/ and diagram/rust/ name two versions of Rust" >&2
  exit 1
fi

# The page with the licenses is made for the libraries in the lock files. A new library without a new page fails here, and
# so does one whose license isn't allowed.
scripts/licenses.py pins

# The icon's files are made from the brand's drawings. A change by hand would be gone after the next time.
scripts/make-icons.py --check

# The programs that say whether a release is right, the one that makes the icon, what is worked out from a measurement, and the way of
# the sentences to a translator and back.
for test in test_app_texts test_build_release test_compare_builds test_licenses test_make_icons test_measure_app test_take_demo_world; do
  python3 "scripts/tests/$test.py"
done

if [ "$part" = all ] || [ "$part" = rust ]; then
  (
    cd rust
    cargo fmt --all --check
    cargo clippy --locked --all-targets -- -D warnings
    # The debug app and the tests of bridge/ have a library with other computers and more in it.
    cargo clippy --locked --package phone-jni --all-targets --no-default-features --features test-world,test-hooks -- -D warnings
    # All of them, so that one red test doesn't hide those behind it.
    cargo test --locked --no-fail-fast
  )
  (
    cd diagram/rust
    cargo fmt --all --check
    cargo clippy --locked --all-targets -- -D warnings
    # All of them, so that one red test doesn't hide those behind it.
    cargo test --locked --no-fail-fast
  )
  scripts/mirror.sh --check
fi

if [ "$part" = all ] || [ "$part" = app ]; then
  source scripts/android-env.sh
  # Shows that each check still works: the tests make small packages with one fault each, and the check has to name it.
  python3 scripts/tests/android_checks.py
  # Once more, because only here Android's compiler is there to read a translation.
  python3 scripts/tests/test_app_texts.py
  scripts/check-app.py
fi
