#!/bin/sh
set -Eeo pipefail

mkdir -p src/bin
mkdir -p input

YEAR="$(basename "$(cd "$(dirname "$0")" && pwd)")"
DATE="${1:-$(date +%d)}"
DAY="$(echo "$DATE" | sed 's/^0//')"
URL="https://adventofcode.com/$YEAR/day/$DAY"
: "${AOC_SESSION:?set AOC_SESSION in the repo-root .env and enter the dev shell}"

FILENAME="src/bin/day$DATE.rs"
if [ ! -f "$FILENAME" ]; then
    sed "s/DAYNUM/$DATE/g" template.rs > "$FILENAME"
fi
if [ ! -f "input/$DATE" ]; then
    curl -sf -A "advent-of-code start.sh" -b "session=$AOC_SESSION" "$URL/input" > "input/$DATE" \
        || { rm -f "input/$DATE"; exit 1; }
fi
if [ ! -f "input/$DATE.ex" ]; then
    echo "Enter example input (Ctrl-D to finish):"
    cat > "input/$DATE.ex"
fi
