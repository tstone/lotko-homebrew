#!/usr/bin/env bash
# Updates the machine to the latest code and rebuilds the game: lotko-homebrew on main, and frontbox-rs on a branch of
# your choosing, as lotko builds against whichever frontbox is checked out beside it.
#
#   scripts/update.sh                 update both; frontbox stays on the branch it's on
#   scripts/update.sh my-feature      switch frontbox to my-feature (and `main` to go back)
#   scripts/update.sh --status        what's checked out, and what's new upstream. Changes nothing.
#
#   --run        run the game here once it's built, as you and from the repo as `cargo run` would, rather than as the
#                service. Ctrl+C, or closing the terminal, shuts it down. The service is stopped first, and left so.
#   --start      start the game's service after building, even if it wasn't running
#   --stop       stop the game's service before building, rather than restarting it after. A failed build leaves it
#                stopped.
#   --no-build   update the code only
#   --logs       follow the game's log once it's restarted
#   --discard    throw away changes made by hand on the machine, rather than stopping
#
# From another computer: ssh pinball1 lotko-homebrew/scripts/update.sh my-feature
#
# Each repo is reset to its branch on GitHub rather than merged, so a feature branch that's been rebased still updates.
# lotko's Cargo.lock is always thrown away first: it changes with whichever frontbox branch is built against.
#
# The work is all in functions, and `main` runs at the very end, so bash has read the whole script before running any
# of it. Updating lotko replaces this file part way through.

set -euo pipefail

LOTKO_DIR="${LOTKO_DIR:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
FRONTBOX_DIR="${FRONTBOX_DIR:-$LOTKO_DIR/../frontbox-rs}"
SERVICE=lotko

bold() { printf '\033[1m%s\033[0m\n' "$*"; }
fail() {
  printf '\033[31m%s\033[0m\n' "$*" >&2
  exit 1
}

usage() {
  # the comment at the top, up to the line naming how to run it from another computer
  sed -n '2,/^# From another computer/p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

# Tracked files changed on the machine, other than lotko's Cargo.lock
local_changes() {
  git -C "$1" status --porcelain --untracked-files=no | grep -v ' Cargo.lock$' || true
}

# Prints the repo's branch, its commit, and how far behind GitHub it is
describe() {
  local dir=$1 branch=$2 name
  name=$(basename "$dir")
  local here behind
  here=$(git -C "$dir" log -1 --format='%h %s' HEAD)
  printf '  %-15s %-20s %s\n' "$name" "$(git -C "$dir" rev-parse --abbrev-ref HEAD)" "$here"
  # for another branch, the caller says what switching to it would get
  if [ "$(git -C "$dir" rev-parse --abbrev-ref HEAD)" = "$branch" ] &&
    git -C "$dir" rev-parse --verify --quiet "origin/$branch" >/dev/null; then
    behind=$(git -C "$dir" rev-list --count "HEAD..origin/$branch")
    if [ "$behind" -gt 0 ]; then
      printf '  %-15s %d new on origin/%s\n' "" "$behind" "$branch"
    fi
  fi
  local changed
  changed=$(local_changes "$dir")
  if [ -n "$changed" ]; then
    printf '  %-15s changed on the machine:\n%s\n' "" "$(sed 's/^/                    /' <<<"$changed")"
  fi
}

# Resets the repo in `dir` to `branch` on GitHub, switching to it first if needed. Prints the commits it picked up.
update_repo() {
  local dir=$1 branch=$2 discard=$3 name
  name=$(basename "$dir")

  if ! git -C "$dir" rev-parse --verify --quiet "origin/$branch" >/dev/null; then
    echo "No branch '$branch' on GitHub for $name. Its most recent ones:" >&2
    git -C "$dir" for-each-ref --sort=-committerdate --count=10 --format='  %(refname:lstrip=3)' refs/remotes/origin |
      grep -v '^  HEAD$' >&2
    exit 1
  fi

  git -C "$dir" checkout --quiet -- Cargo.lock 2>/dev/null || true
  local changed
  changed=$(local_changes "$dir")
  if [ -n "$changed" ]; then
    if [ "$discard" = 1 ]; then
      echo "  throwing away changes made on the machine to $name"
      git -C "$dir" reset --quiet --hard
    else
      printf '%s has changes made on the machine:\n%s\nCommit them somewhere, or run again with --discard.\n' \
        "$name" "$changed" >&2
      exit 1
    fi
  fi

  local before
  before=$(git -C "$dir" rev-parse HEAD)
  git -C "$dir" checkout --quiet -B "$branch" "origin/$branch"
  git -C "$dir" branch --quiet --set-upstream-to="origin/$branch" "$branch"

  local after
  after=$(git -C "$dir" rev-parse HEAD)
  if [ "$before" = "$after" ]; then
    echo "  $name: already up to date on $branch ($(git -C "$dir" log -1 --format='%h %s'))"
  elif git -C "$dir" merge-base --is-ancestor "$before" "$after"; then
    echo "  $name on $branch, picked up:"
    # git limits itself: cut short by `head`, it fails, which ends the script
    git -C "$dir" log --format='    %h %s' --max-count=15 "$before..$after"
    local count
    count=$(git -C "$dir" rev-list --count "$before..$after")
    if [ "$count" -gt 15 ]; then
      echo "    …and $((count - 15)) more"
    fi
  else
    # another branch, or this one rewritten
    echo "  $name now on $branch:"
    git -C "$dir" log --format='    %h %s' -5 "$after"
  fi
}

# Runs the debug build in the foreground from the repo, as `cargo run` does, until it exits. It's in a process group
# of its own, so a hangup (the terminal closing) or Ctrl+C reaches this script rather than the game, which passes it on as
# Ctrl+C: the game shuts down properly on that, letting the hardware go and saving its metrics, where a hangup would
# just end it. One that hasn't stopped 10 seconds later is killed.
run_game() {
  bold "Running the game (Ctrl+C to stop it)"
  cd "$LOTKO_DIR"
  # as the service has them, for the sound
  export RUST_LOG=${RUST_LOG:-info}
  export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
  if [ -S /tmp/pulse-socket ]; then
    export PULSE_SERVER=unix:/tmp/pulse-socket
  fi
  # With job control, the game is in a process group of its own, which a hangup or Ctrl+C at the terminal doesn't
  # reach. Without it, bash would also start it with Ctrl+C ignored.
  set -m
  target/debug/lotko &
  local game=$! deadline=""
  trap 'kill -INT "$game" 2>/dev/null; deadline=${deadline:-$((SECONDS + 10))}' INT HUP TERM
  # checked in steps rather than with `wait`, which could sit past the deadline
  while kill -0 "$game" 2>/dev/null; do
    if [ -n "$deadline" ] && [ "$SECONDS" -ge "$deadline" ]; then
      echo "The game didn't stop within 10 seconds of being asked, so it's killed."
      kill -KILL "$game" 2>/dev/null
    fi
    sleep 0.5
  done
  wait "$game" 2>/dev/null || true
  echo "The game has stopped. Its service is stopped too; start it with: sudo systemctl start $SERVICE"
}

main() {
  local branch="" status=0 start=0 stop=0 run=0 build=1 logs=0 discard=0
  while [ $# -gt 0 ]; do
    case $1 in
      --status) status=1 ;;
      --start) start=1 ;;
      --stop) stop=1 ;;
      --run) run=1 ;;
      --no-build) build=0 ;;
      --logs) logs=1 ;;
      --discard) discard=1 ;;
      -h | --help)
        usage
        exit 0
        ;;
      -*) fail "Unknown option $1. See --help." ;;
      *)
        if [ -n "$branch" ]; then
          fail "Only one frontbox branch, please (got '$branch' and '$1')."
        fi
        branch=$1
        ;;
    esac
    shift
  done

  [ -d "$LOTKO_DIR/.git" ] || fail "No lotko-homebrew at $LOTKO_DIR"
  [ -d "$FRONTBOX_DIR/.git" ] || fail "No frontbox-rs at $FRONTBOX_DIR"
  FRONTBOX_DIR=$(cd "$FRONTBOX_DIR" && pwd)

  bold "Fetching"
  git -C "$LOTKO_DIR" fetch --quiet --prune origin
  git -C "$FRONTBOX_DIR" fetch --quiet --prune origin
  if [ -z "$branch" ]; then
    branch=$(git -C "$FRONTBOX_DIR" rev-parse --abbrev-ref HEAD)
  fi

  if [ "$status" = 1 ]; then
    bold "On the machine"
    describe "$LOTKO_DIR" main
    describe "$FRONTBOX_DIR" "$branch"
    if [ "$branch" != "$(git -C "$FRONTBOX_DIR" rev-parse --abbrev-ref HEAD)" ]; then
      if git -C "$FRONTBOX_DIR" rev-parse --verify --quiet "origin/$branch" >/dev/null; then
        printf '  %-15s would switch to %s (%s)\n' "" "$branch" \
          "$(git -C "$FRONTBOX_DIR" log -1 --format='%h %s' "origin/$branch")"
      else
        printf '  %-15s no branch %s on GitHub\n' "" "$branch"
      fi
    fi
    printf '  %-15s %s\n' "game" "$(systemctl is-active "$SERVICE" 2>/dev/null || true)"
    exit 0
  fi

  bold "Updating"
  update_repo "$FRONTBOX_DIR" "$branch" "$discard"
  update_repo "$LOTKO_DIR" main "$discard"

  [ "$build" = 1 ] || exit 0

  if [ "$run" = 1 ] && systemctl is-active --quiet "$SERVICE"; then
    bold "Stopping the game's service"
    sudo systemctl stop "$SERVICE"
  elif [ "$stop" = 1 ] && systemctl is-active --quiet "$SERVICE"; then
    bold "Stopping the game"
    sudo systemctl stop "$SERVICE"
    # it was running, so it's started again once built
    start=1
  fi
  # one started by hand isn't the service's to stop, and holds the serial ports the service would want
  if pgrep -x lotko >/dev/null && ! systemctl is-active --quiet "$SERVICE"; then
    echo "  A lotko started by hand is running (pid $(pgrep -x lotko | tr '\n' ' ')). Stop it before the new one starts."
  fi

  bold "Building"
  # not on the PATH of a shell started by ssh
  # shellcheck disable=SC1091
  if [ -f "$HOME/.cargo/env" ]; then
    . "$HOME/.cargo/env"
  fi
  local started=$SECONDS
  # a debug build to run here, as `cargo run` makes, and a release one for the service
  local profile=(--release)
  if [ "$run" = 1 ]; then
    profile=()
  fi
  if ! (cd "$LOTKO_DIR" && cargo build "${profile[@]}"); then
    if [ "$stop" = 1 ]; then
      fail "The build failed. The game is stopped; start the old one with: sudo systemctl start $SERVICE"
    fi
    fail "The build failed. The game that was running is still running."
  fi
  echo "  built in $(((SECONDS - started) / 60))m $(((SECONDS - started) % 60))s"

  if [ "$run" = 1 ]; then
    run_game
    exit
  fi

  if systemctl is-active --quiet "$SERVICE"; then
    bold "Restarting the game"
    sudo systemctl restart "$SERVICE"
  elif [ "$start" = 1 ]; then
    bold "Starting the game"
    sudo systemctl start "$SERVICE"
  else
    echo "The game isn't running, so it's left that way. Start it with: sudo systemctl start $SERVICE (or --start)"
  fi

  if [ "$logs" = 1 ]; then
    journalctl -u "$SERVICE" -f -n 20
  fi
}

main "$@"
exit
