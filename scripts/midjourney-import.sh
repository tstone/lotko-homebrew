#!/usr/bin/env bash
# Moves Midjourney downloads into the place they're art for, as art-src/{place}/{shot}/.
#
#   scripts/midjourney-import.sh cargo-quay start
#   scripts/midjourney-import.sh cargo-quay completion
#
# A Midjourney download is named u{user}_{the prompt's first words}_{job id}_{image}.png, or .mp4 for a clip. The
# name is kept, so the job id still finds the image on midjourney.com. Every download that matches is moved, so download one place's images,
# import them, then start on the next. Set MIDJOURNEY_DOWNLOADS for a folder other than ~/Downloads.
#
# art-src/ is kept out of git: the images are large, and the plates made from them are what the game uses.
#
# Once they're moved, scripts/plate.sh compares them, so the next step is to pick one and make it the plate.

set -euo pipefail

if [[ $# -ne 2 ]]; then
  echo "usage: $0 <place> <shot>" >&2
  exit 1
fi
place=$1
shot=$2

HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
LOTKO=$(cd "$HERE/.." && pwd)
DOWNLOADS=${MIDJOURNEY_DOWNLOADS:-$HOME/Downloads}
DEST="$LOTKO/art-src/$place/$shot"

shopt -s nullglob nocaseglob
moved=0
images=0
for file in "$DOWNLOADS"/u*_*.{png,jpg,jpeg,webp,mp4}; do
  name=$(basename "$file")
  # u{digits}_..._{uuid}_{digit}.ext, so other files starting with "u" are left alone
  [[ $name =~ ^u[0-9]+_.+_[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}_[0-9]+\.[a-z0-9]+$ ]] || continue
  mkdir -p "$DEST"
  if [[ -e "$DEST/$name" ]]; then
    echo "already there, left in Downloads: $name"
    continue
  fi
  mv "$file" "$DEST/"
  echo "$name"
  moved=$((moved + 1))
  [[ $name == *.mp4 ]] || images=$((images + 1))
done

if [[ $moved -eq 0 ]]; then
  echo "No Midjourney downloads in $DOWNLOADS."
else
  echo "Moved $moved to art-src/$place/$shot/."
  if [[ $images -gt 0 ]]; then
    echo
    "$HERE/plate.sh" compare "$place" "$shot"
  else
    echo "Clips: make one the moving plate with: scripts/plate.sh animate $place $shot <clip>"
  fi
fi
