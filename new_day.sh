#!/usr/bin/env bash
# Usage: ./new_day.sh <day number>   e.g. ./new_day.sh 2
# Creates the shared inputs, then runs <lang>/new_day.sh for every language that has one.
set -euo pipefail
cd "$(dirname "$0")"
[[ "${1:-}" =~ ^[0-9]+$ ]] && (( $1 >= 1 && $1 <= 25 )) || { echo "usage: $0 <1-25>" >&2; exit 1; }
n=$(printf '%02d' "$1")
mkdir -p inputs/day$n
touch inputs/day$n/{example,part1,part2}.txt
echo "inputs: inputs/day$n/{example,part1,part2}.txt"
for script in */new_day.sh; do
  "./$script" "$1"
done
