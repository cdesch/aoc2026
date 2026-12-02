#!/usr/bin/env bash
# Usage: ./new_day.sh <day number>   e.g. ./new_day.sh 2
set -euo pipefail
cd "$(dirname "$0")"
[[ "${1:-}" =~ ^[0-9]+$ ]] && (( $1 >= 1 && $1 <= 25 )) || { echo "usage: $0 <1-25>" >&2; exit 1; }
n=$(printf '%02d' "$1")
[[ -e src/bin/day$n.rs ]] && { echo "day$n already exists" >&2; exit 1; }
sed "s/{{DAY}}/$((10#$n))/" template/day.rs > src/bin/day$n.rs
mkdir -p inputs/day$n
touch inputs/day$n/{example,part1,part2}.txt
echo "created src/bin/day$n.rs and inputs/day$n/{example,part1,part2}.txt"
