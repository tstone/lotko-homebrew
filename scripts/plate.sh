#!/usr/bin/env bash
# Runs examples/plate.rs, which turns Midjourney images into the DMD's place intro plates, and opens the image it
# writes in VS Code.
#
#   scripts/plate.sh compare cargo-quay start     the newest grid's images side by side, as the panel shows them
#   scripts/plate.sh make cargo-quay start 2      image 2 of the newest grid made into the place's plate
#   scripts/plate.sh animate skyrail-station start 2   clip 2 of the newest video job made into a moving plate
#   scripts/plate.sh menu cargo-quay                   the mode select page set to the intro's first frame
#
# See examples/plate.rs for what each does.

set -euo pipefail

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
LOTKO=$(cd "$HERE/.." && pwd)
cd "$LOTKO"

# the build's warnings are frontbox's and the game's, not the tool's: shown only if it fails
if ! cargo build -q --example plate 2>/dev/null; then
  cargo build --example plate
  exit 1
fi

output=$("$LOTKO/target/debug/examples/plate" "$@")
echo "$output"
written=$(echo "$output" | tail -n 1)
if [[ -f "$written" ]] && command -v code >/dev/null; then
  code "$written"
fi
