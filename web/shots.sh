#!/usr/bin/env bash
# Refresh Skyfire's screenshots in web/shots/ (shown in the README).
#
#   web/shots.sh
#
# Runs Skyfire's `screenshots` test, then converts the screens listed
# below to web/shots/skyfire-<n>.png with ImageMagick. A screen is a
# landscape one (`playing` reads skyfire-landscape-playing) unless it names
# its layout (`portrait-touch-playing`); <n> is the order, and 1 is the big
# picture: a busy moment of play, then a highlight and a menu screen.
set -euo pipefail

root=$(git rev-parse --show-toplevel)
src=$root/target/shots/all
out=$root/web/shots
mkdir -p "$src" "$out"

packages=(-p skyfire)
test_cmd="cd $(printf '%q' "$root") && SKYFIRE_SHOTS=$(printf '%q' "$src") cargo test -q ${packages[*]} screenshots -- --exact game::tests::screenshots game::tests::kit::screenshots"
if [ -n "${IN_NIX_SHELL:-}" ] || ! command -v nix-shell >/dev/null 2>&1; then
    bash -c "$test_cmd"
else
    nix-shell "$root/shell.nix" --run "$test_cmd"
fi

# crate, site path, then the screens in page order.
list=$(cat <<'EOF'
skyfire skyfire elites boss-carrier route
EOF
)

convert_all() {
    rm -f "$out"/*.png
    while read -r crate path screens; do
        n=1
        for screen in $screens; do
            case $screen in
                landscape-* | portrait-*) ;;
                *) screen=landscape-$screen ;;
            esac
            magick "$src/$crate-$screen.ppm" -strip \
                -define png:compression-level=9 "$out/$path-$n.png"
            n=$((n + 1))
        done
    done <<<"$list"
}

if command -v magick >/dev/null 2>&1; then
    convert_all
else
    export -f convert_all
    export src out list
    nix-shell -p imagemagick --run convert_all
fi
echo "$(find "$out" -name '*.png' | wc -l) screenshots in $out"
