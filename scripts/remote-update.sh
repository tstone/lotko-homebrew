#!/usr/bin/env bash
# Runs update.sh on the machine from this computer. It sends the copy here, so a change to it works before it's pushed.
#
#   scripts/remote-update.sh --this-branch     test the branch frontbox-rs is on here
#   scripts/remote-update.sh [update.sh's arguments]
#
# The machine fetches from GitHub, so it warns when what's here isn't pushed. Set PINBALL_HOST for a machine other than
# pinball1.

set -euo pipefail

HOST=${PINBALL_HOST:-pinball1}
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
LOTKO=$(cd "$HERE/.." && pwd)
FRONTBOX=$(cd "$LOTKO/../frontbox-rs" && pwd)

warn() { printf '\033[33m%s\033[0m\n' "$*"; }

# Warns when `dir`'s branch here isn't what GitHub has, which is what the machine gets
check_pushed() {
  local dir=$1 branch=$2 name
  name=$(basename "$dir")
  git -C "$dir" fetch --quiet origin "$branch" 2>/dev/null || true
  local upstream
  if ! upstream=$(git -C "$dir" rev-parse --quiet --verify "origin/$branch"); then
    echo "$name's $branch isn't on GitHub yet. Push it first." >&2
    exit 1
  fi
  local ahead
  ahead=$(git -C "$dir" rev-list --count "$upstream..HEAD")
  if [ "$ahead" -gt 0 ]; then
    warn "$name: $ahead commit(s) on $branch here aren't pushed, so the machine won't have them."
  fi
  if [ -n "$(git -C "$dir" status --porcelain --untracked-files=no)" ]; then
    warn "$name: uncommitted changes here won't be on the machine."
  fi
}

# All in a function that runs on the last line, so bash has read the whole file first: bash reads a script as it goes,
# and this one waits on a build for a long while, in which time the file can change under it.
main() {
  local args=() arg branch
  for arg in "$@"; do
    if [ "$arg" = --this-branch ]; then
      branch=$(git -C "$FRONTBOX" rev-parse --abbrev-ref HEAD)
      check_pushed "$FRONTBOX" "$branch"
      args+=("$branch")
    else
      args+=("$arg")
    fi
  done

  # the machine always builds lotko's main
  check_pushed "$LOTKO" main
  [ "$(git -C "$LOTKO" rev-parse --abbrev-ref HEAD)" = main ] ||
    warn "lotko-homebrew is on $(git -C "$LOTKO" rev-parse --abbrev-ref HEAD) here; the machine builds main."

  # The script goes as an argument rather than on stdin, so the session can have a terminal (-tt). Closing this one
  # then hangs that up, which ends a build part way rather than leaving it to finish and start the game.
  local script
  script=$(cat "$HERE/update.sh")
  ssh -tt -o ConnectTimeout=10 "$HOST" \
    "LOTKO_DIR=\$HOME/lotko-homebrew bash -c $(printf '%q' "$script") update.sh $(printf '%q ' "${args[@]}")"
}

main "$@"
exit
