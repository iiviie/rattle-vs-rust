#!/bin/bash
# bootstrap.sh PHASE: Rattle's bootstrap.sh, cut into phases that can run on different machines.
#
#   setup            Cargo builds AnTT; AnTT checks the bootstrap backend's proof
#   parse K N        shard K of N of the syntax step
#   names            name resolution, one crate at a time
#   mir K N          shard K of N of lowering to MIR
#   survey           which functions the program needs
#   piece K N        shard K of N of the machine code
#   stage1           joins the pieces
#   stage2 | stage3 | stage4 | stage5   as in Rattle's bootstrap.sh
set -euo pipefail
: "${RATTLE_ROOT:=$HOME/rattle}"
cd "$RATTLE_ROOT/rattle"
source bootstrap/steps.sh
export ANTT_CACHE_DIR=$PWD/build/stage1/antt-cache
export JOBS=${JOBS:-4}
mkdir -p build/stage{1..5}

# until_step FUNCTION K N: runs stage 1 up to the calls of FUNCTION, and shard K of N of those.
until_step() {
  local status=0
  (export SHARD_FN=$1 SHARD=$2 SHARDS=$3; compile_with_antt build/stage1/bootstrap) || status=$?
  [ $status = 86 ] || { echo "stage 1 stopped with status $status" >&2; exit 1; }
}

phase=$1
case $phase in setup | stage2 | stage4 | stage5) (cd ../antt && rustup target add $musl) ;; esac
case $phase in
  setup) build_antt; generate_sources; bootstrap/mounts/generate.sh; until_step parse -1 1 ;;
  parse) until_step parse "$2" "$3" ;;
  names) until_step translate -1 1 ;;
  mir) until_step translate "$2" "$3" ;;
  survey) until_step piece -1 1 ;;
  piece) RESUME_ASSEMBLE=1 until_step piece "$2" "$3" ;;
  stage1) export RESUME_ASSEMBLE=1; compile_with_antt build/stage1/bootstrap; ls -l build/stage1/bootstrap ;;
  stage2)
    build_antt; generate_sources
    compile_with_prover build/stage1/bootstrap build/stage2
    build_image
    link build/stage1/bootstrap build/stage2 rattle --image $image ;;
  stage3)
    optimize build/stage2/rattle build/stage3
    link build/stage2/rattle build/stage3 rattle --image $image ;;
  stage4 | stage5)
    n=${phase#stage}
    # Three crates are generated, and the compiler needs their source.
    [ -e build/compiler/cli/source-hash/src/lib.rt ] || { build_antt; generate_sources; }
    optimize build/stage$((n - 1))/rattle build/$phase -O3 --profile compiler/cli/rattle/profile.txt
    link build/stage$((n - 1))/rattle build/$phase rattle --image $image ;;
  *) echo "unknown phase $phase" >&2; exit 2 ;;
esac
