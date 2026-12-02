#!/usr/bin/env bash
# Usage: gleam/new_day.sh <day number>   (normally run via the root ./new_day.sh)
set -euo pipefail
cd "$(dirname "$0")"
n=$(printf '%02d' "$1")
[[ -e src/day$n.gleam ]] && { echo "gleam: day$n already exists" >&2; exit 1; }
sed -e "s/{{DAY2}}/$n/g" -e "s/{{DAY}}/$((10#$n))/g" template/day.gleam.tmpl > src/day$n.gleam
sed -e "s/{{DAY2}}/$n/g" -e "s/{{DAY}}/$((10#$n))/g" template/day_test.gleam.tmpl > test/day${n}_test.gleam
echo "gleam: created gleam/src/day$n.gleam and gleam/test/day${n}_test.gleam"
