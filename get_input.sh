#!/usr/bin/env bash

(
  cd ~/projects/advent-of-code-2026 || exit 1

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
  tmp=
  trap 'if [[ -n $tmp ]]; then rm -f -- "$tmp"; fi' EXIT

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

    tmp=$(mktemp .aoc-input.XXXXXX) || exit 1
    curl --fail --silent --show-error \
      --cookie "session=$aoc_session" \
      --output "$tmp" \
      "https://adventofcode.com/2026/day/$day/input" || exit 1
    if [[ ! -s $tmp ]]; then
      printf 'The download for day %d was empty.\n' "$day" >&2
      exit 1
    fi

    mkdir -p -- "$dir" || exit 1
    mv -nT -- "$tmp" "$dir/input.txt" || exit 1
    if [[ -e $tmp ]]; then
      rm -f -- "$tmp" || exit 1
    else
      printf 'Saved %s/input.txt\n' "$dir"
    fi
    tmp=
  done
)
