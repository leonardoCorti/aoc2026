# justfile


# day := `if [ "$(date +%Y%m%d)" -gt "20251225" ]; then echo 25; else date +%d; fi`
day := `today=$(date +%Y%m%d); if [ "$today" -lt "20261201" ]; then echo 00; elif [ "$today" -gt "20261225" ]; then echo 25; else date +%d; fi`

table +DAYS:
  #!/bin/env bash
  # echo "| day | part | time |"
  cargo r -q -r -- {{DAYS}} | grep 'Day' | while read -r line; do
  day=$(echo "$line" | sed -E 's/Day ([0-9]+)  Part.*/\1/')
  part=$(echo "$line" | sed -E 's/.*Part ([0-9]+).*/\1/')
  time=$(echo "$line" | sed -E 's/.*\((.*)\)/\1/')
  echo "| $day | $part | $time |"
  done

newday DAY:
    #!/usr/bin/env bash
    set -euo pipefail

    DAY="day{{DAY}}"
    TEMPLATE="src/days/day00.rs"
    TARGET="src/days/${DAY}.rs"
    MOD="src/days/mod.rs"

    if [ -f "$TARGET" ]; then
        echo "Error: $TARGET already exists"
        exit 1
    fi

    cp "$TEMPLATE" "$TARGET"

    sed -i.bak -E \
        "s/(register_day_and_module!\([^)]*)\);/\1, ${DAY});/" "$MOD"

    rm -f "${MOD}.bak"

    echo "Created $TARGET and registered ${DAY}"
