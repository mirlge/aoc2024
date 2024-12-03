#!/usr/bin/env bash
mul() {
  echo "$(( $1 * $2 ))"
}

result_list=$(eval "$(grep -Eo 'mul\([0-9]+,[0-9]+\)' "${1:-$(dirname "$0")/input}.txt" | sed "s/mul(\([0-9]*\),\([0-9]*\))/mul \1 \2/")")

echo "$result_list" | awk '{s += $1} END {print s}'
