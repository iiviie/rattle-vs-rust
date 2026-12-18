#!/bin/bash
# Frees disk and adds swap: the bootstrap asks for 32 GiB, and a public runner has 16.
set -euo pipefail
lscpu | grep -E 'Model name|^CPU\(s\)|L3'; free -g; df -h /
sudo rm -rf /usr/share/dotnet /usr/local/lib/android /opt/ghc /opt/hostedtoolcache/CodeQL &
if [ "${1:-}" ]; then
  sudo fallocate -l "$1" /swap.bench; sudo chmod 600 /swap.bench; sudo mkswap -q /swap.bench; sudo swapon /swap.bench
fi
wait
df -h /; free -g; grep -o -m1 -w avx2 /proc/cpuinfo
