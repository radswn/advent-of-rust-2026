(
  cd ~/projects/advent-of-code-2026 || exit 1
  read -rsp 'Advent of Code session cookie: ' aoc_session
  printf '\n'

  for day in {1..5}; do
    printf -v dir '%02d' "$day"
    mkdir -p "$dir" || exit 1
    [[ -f "$dir/input.txt" ]] && continue

    tmp=$(mktemp "$dir/.input.XXXXXX") || exit 1
    if curl --fail --silent --show-error \
      --cookie "session=$aoc_session" \
      --output "$tmp" \
      "https://adventofcode.com/2026/day/$day/input"; then
      mv -- "$tmp" "$dir/input.txt" || exit 1
    else
      rm -- "$tmp"
      exit 1
    fi
  done
)