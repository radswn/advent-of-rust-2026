#!/usr/bin/env bash

(
  CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")" || exit 1

  today=$(TZ=America/New_York date '+%Y%m%d') || exit 1
  if (( today < 20261201 )); then
    printf 'No 2026 Advent of Code inputs have been released yet.\n'
    exit 0
  fi

  last_day=12
  if (( today < 20261212 )); then
    last_day=$((10#${today:6:2}))
  fi

  aoc_session=
  tmp_dir=
  cleanup() {
    if [[ -n $tmp_dir ]]; then
      rm -f -- "$tmp_dir/input.txt" && rmdir -- "$tmp_dir"
    fi
  }
  trap cleanup EXIT

  for (( day = 1; day <= last_day; day++ )); do
    printf -v dir '%02d' "$day"
    [[ -f "$dir/input.txt" ]] && continue

    if [[ -z $aoc_session ]]; then
      read -rsp 'Advent of Code session cookie: ' aoc_session || exit 1
      printf '\n'
      if [[ -z $aoc_session ]]; then
        printf 'An Advent of Code session cookie is required.\n' >&2
        exit 1
      fi
    fi

    mkdir -p -- "$dir" || exit 1
    tmp_dir=$(mktemp -d "$dir/.aoc-input.XXXXXX") || exit 1
    (
      umask 077
      curl --fail --silent --show-error \
        --cookie "session=$aoc_session" \
        --output "$tmp_dir/input.txt" \
        "https://adventofcode.com/2026/day/$day/input"
    ) || exit 1
    if [[ ! -s "$tmp_dir/input.txt" ]]; then
      printf 'The download for day %d was empty.\n' "$day" >&2
      exit 1
    fi

    # Publish the completed file without overwriting a concurrent download.
    if ln -- "$tmp_dir/input.txt" "$dir/" 2>/dev/null; then
      printf 'Saved %s/input.txt\n' "$dir"
    elif [[ ! -f "$dir/input.txt" ]]; then
      printf 'Could not save %s/input.txt\n' "$dir" >&2
      exit 1
    fi
    cleanup || exit 1
    tmp_dir=
  done
)
