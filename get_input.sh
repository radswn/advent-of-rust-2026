(
  cd ~/projects/advent-of-code-2026 || exit 1

  read -r year month dir < <(TZ=America/New_York date '+%Y %m %d')
  if [[ $year != 2026 || $month != 12 ]]; then
    printf 'The current Advent of Code date is outside December 2026.\n' >&2
    exit 1
  fi

  if [[ -d "$dir" ]]; then
    printf '%s/ already exists. Skipping download.\n' "$dir"
    exit 0
  fi

  read -rsp 'Advent of Code session cookie: ' aoc_session || exit 1
  printf '\n'

  tmp=$(mktemp .aoc-input.XXXXXX) || exit 1
  trap 'rm -f -- "$tmp"' EXIT

  curl --fail --silent --show-error \
    --cookie "session=$aoc_session" \
    --output "$tmp" \
    "https://adventofcode.com/2026/day/${dir#0}/input" || exit 1

  mkdir -- "$dir" || exit 1
  mv -- "$tmp" "$dir/input.txt" || exit 1
  printf 'Saved %s/input.txt\n' "$dir"
)