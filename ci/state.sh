#!/bin/bash
# state.sh save FILE | save-new FILE MARKER | load FILE...: moves the bootstrap's results between machines.
set -euo pipefail
: "${RATTLE_ROOT:=$HOME/rattle}"
cd "$RATTLE_ROOT/rattle"
lib=build/stage1/bootstrap.work/src/Lib.antt
case $1 in
  save) [ ! -e build/cargo/release/antt ] || install -D build/cargo/release/antt build/keep/antt
        tar --zstd -cf "$2" --exclude=build/cargo --exclude='*.new' build ;;
  save-new) find build -path build/cargo -prune -o \( -type f -o -type l \) -newer "$3" -print0 | tar --zstd -cf "$2" --null -T - ;;
  load)
    shift
    for file; do
      [ ! -e $lib ] || cp $lib /tmp/lib.before
      tar --zstd -xf "$file"
      # Each shard lists only its own modules, so the list is the union, in a fixed order.
      if [ -e /tmp/lib.before ] && [ -e $lib ]; then
        awk '!seen[$0]++' /tmp/lib.before $lib > /tmp/lib.after; cp /tmp/lib.after $lib
      fi
    done
    if [ -e build/keep/antt ]; then install -D build/keep/antt build/cargo/release/antt; fi ;;
esac
ls -lh "${@: -1}"; df -h / | tail -1
