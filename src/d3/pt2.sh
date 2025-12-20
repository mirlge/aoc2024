#!/usr/bin/env bash
do=true

doit() {
  do=true
}

dont() {
  do=false
}

mul() {
  if $do; then
    echo "$(( $1 * $2 ))"
  fi
}

eval "$(grep -Eo "mul\([0-9]+,[0-9]+\)|do(n't)?\(\)" "${1:-$(dirname "$0")/../../inputs/d3}.txt" | sed "s/mul(\([0-9]*\),\([0-9]*\))/mul \1 \2/" | sed "s/do()/doit/" | sed "s/don't()/dont/")" | awk '{s += $1} END {print s}'
