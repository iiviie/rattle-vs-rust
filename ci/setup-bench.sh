#!/bin/bash
# Prepares a runner to measure: the pinned Rust, and the Rattle toolchain if one was downloaded to /tmp/toolchain.
set -euo pipefail
rustup toolchain install 1.99.0 --profile minimal --no-self-update > /dev/null 2>&1
rustup default 1.99.0
rustc -vV
if [ -e /tmp/toolchain/toolchain.tar.zst ]; then
  tar --zstd -xf /tmp/toolchain/toolchain.tar.zst -C "$HOME"
  ls -l ~/rattle-toolchain ~/rattle-toolchain/library
fi
lscpu; free -m
