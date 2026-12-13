#!/usr/bin/env bash
# Checks evidence.sh's helpers (evidence_lib.sh) without cargo or a game:
# how a test is found in cargo's test list, and which contact sheet each
# picture name goes to. Prints one line a miss and exits non-zero on any.
#
#   .claude/skills/skyfire-critique-evidence/scripts/evidence_test.sh
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=evidence_lib.sh
. "$here/evidence_lib.sh"

misses=0
expect() {
    local what=$1 got=$2 want=$3
    if [ "$got" != "$want" ]; then
        echo "MISS $what: got '$got', want '$want'"
        misses=$((misses + 1))
    fi
}

list='game::tests::evidence_screens_are_named: test
game::tests::kit::evidence: test
game::tests::screenshots: test
game::tests::kit::evidence_csv: test
pixel::evidence::tests::evidence: benchmark'

expect "evidence in a list" "$(find_test evidence <<< "$list")" "game::tests::kit::evidence"
expect "screenshots in a list" "$(find_test screenshots <<< "$list")" "game::tests::screenshots"
expect "a name only as a prefix" "$(find_test evidence_csv_x <<< "$list")" ""
expect "an empty list" "$(find_test evidence <<< "")" ""
# A crate whose kit.rs is not built lists no evidence test, whatever
# the sources say.
expect "no evidence test built" \
    "$(find_test evidence <<< 'game::tests::screenshots: test')" ""

group() { contact_group "$1" "/out/$2"; }
expect "game-layout" "$(group skyfire skyfire-landscape-ready.png)" landscape
expect "game-layout-input" "$(group skyfire skyfire-portrait-touch-ready.png)" touch-portrait
expect "game-input-layout" "$(group kit kit-keys-landscape-over.png)" keys-landscape
expect "game-word-layout" "$(group skyfire skyfire-demo-portrait-ready.png)" portrait
expect "a dashed game name" \
    "$(group skyfire-demo skyfire-demo-landscape-play.png)" landscape
expect "a mouse screen" "$(group skyfire skyfire-mouse-portrait-over.png)" mouse-portrait
expect "an @3x copy" "$(group skyfire skyfire-landscape-ready@3x.png)" ""
expect "a sheet" "$(group skyfire skyfire-sheet-cast-grey.png)" ""
expect "a strip" "$(group skyfire skyfire-strip-crash.png)" ""
expect "a contact sheet" "$(group skyfire skyfire-contact-landscape.png)" ""
expect "no layout word" "$(group skyfire skyfire-title.png)" ""
expect "another game's picture" "$(group skyfire kit-landscape-ready.png)" ""

if [ $misses -gt 0 ]; then
    echo "$misses MISS(ES)"
    exit 1
fi
echo "evidence_lib: all checks passed"
