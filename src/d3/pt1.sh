#!/usr/bin/env bash
mul() {
  echo "$(( $1 * $2 ))"
}

eval "$(grep -Eo 'mul\([0-9]+,[0-9]+\)' "${1:-$(dirname "$0")/../../inputs/d3}.txt" | sed "s/mul(\([0-9]*\),\([0-9]*\))/mul \1 \2/")" | awk '{s += $1} END {print s}'
