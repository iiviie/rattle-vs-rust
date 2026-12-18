#!/bin/bash
# library.sh COMPILER FOLDER: compiles Rattle's standard library once, to the files that `rattle build` reads.
# These are the steps of rattle/bazel/rules.bzl (_compile) for a library, without Bazel.
set -euo pipefail
: "${RATTLE_ROOT:=$HOME/rattle}"
compiler=$(realpath "$1"); mkdir -p "$2"; out=$(realpath "$2")
cd "$RATTLE_ROOT/rattle"
source bootstrap/steps.sh
run() { "$compiler" "$1" --library-crates core,os,access,heap,global,alloc,std --crate-name "$2" --threads 4 "${@:3}"; }
for crate in $(crates library/std); do
  n=$(name "$crate"); interfaces=(); below=(); start=$SECONDS
  for dependency in $(dependencies "$crate"); do
    d=$(name "$dependency"); interfaces+=(--interface "$out/$d.rti" --codegen-interface "$out/$d.rtc")
  done
  for dependency in $(crates "$crate" | sed '$d'); do below+=("$out/$(name "$dependency").rtb"); done
  run interface "$n" "${interfaces[@]}" --codegen-output "$out/$n.rtc" --output "$out/$n.rti" "$(root "$crate")"
  run bodies "$n" "${interfaces[@]}" --export-output "$out/$n.rtg" --output "$out/$n.rtb" "$(root "$crate")"
  run object "$n" -O3 --output "$out/$n.rto" "$out/$n.rtb" "${below[@]}"
  ln -sf "$n.rto" "$out/$n.rts"
  echo "$n $((SECONDS - start)) s"
done
ls -l "$out"
