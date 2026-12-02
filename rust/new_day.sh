#!/usr/bin/env bash
# Usage: rust/new_day.sh <day number>   (normally run via the root ./new_day.sh)
set -euo pipefail
cd "$(dirname "$0")"
n=$(printf '%02d' "$1")
[[ -e src/bin/day$n.rs ]] && { echo "rust: day$n already exists" >&2; exit 1; }
sed "s/{{DAY}}/$((10#$n))/" template/day.rs > src/bin/day$n.rs
echo "rust: created rust/src/bin/day$n.rs"
