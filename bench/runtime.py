#!/usr/bin/env python3
"""Run time, peak memory and size of each program, with every compiler setting taking turns on one machine."""
import glob, os, sys
from common import *

PROGRAMS = "nbody spectral mandelbrot fannkuch sieve matmul sha256 sort quicksort hashmap samehash btree trees strings json dispatch threads pathtrace raster ssr vdom".split()
PLAIN = [f[:-3] for f in sorted(os.listdir(os.path.join(HERE, "plain"))) if f.endswith(".rt")]
MIMALLOC = next(iter(sorted(glob.glob("/usr/lib/x86_64-linux-gnu/libmimalloc.so*"))), None)
ROUNDS, SAMPLES = int(os.environ.get("ROUNDS", 5)), 4
configs = [c for c in [*RUST, *RATTLES] if c in RUST or os.path.exists(RATTLE)]

def main():
    names = sys.argv[1:] or PROGRAMS
    folder = os.path.join(WORK, "runtime"); os.makedirs(folder, exist_ok=True)
    results, failures = {}, {}
    builds = [(n, c, f"{HERE}/programs/{n}.rs") for n in names for c in configs]
    if os.path.exists(RATTLE):
        builds += [(n, "rattle-plain", f"{HERE}/plain/{n}.rt") for n in names if n in PLAIN]
    for name, config, source in builds:
        output = f"{folder}/{name}-{config}"
        if config == "rattle-plain":  # beside the harness, which has to be in the crate's folder
            shutil.copytree(f"{HERE}/plain", f"{folder}/plain", dirs_exist_ok=True); shutil.copy(f"{HERE}/programs/harness.rs", f"{folder}/plain/harness.rs")
            source = f"{folder}/plain/{name}.rt"
        try:
            made = run(rattle("rattle-o3", source, output) if config == "rattle-plain" else compile_command(config, source, output))
            results.setdefault(name, {})[config] = {"build_s": made["wall"], "build_mib": made["mib"], "bytes": os.path.getsize(output), "ns": [], "mib": [], "sums": []}
        except RuntimeError as error:
            failures[f"{name} {config}"] = str(error)
            print("FAILED", name, config, str(error)[-1500:], flush=True)
    # The same executable with mimalloc in place of glibc's allocator, since Rattle's own allocator follows mimalloc's design.
    for name, row in results.items():
        if MIMALLOC and "rust-checked" in row: row["rust-mimalloc"] = row["rust-checked"] | {"ns": [], "mib": [], "sums": []}
    for round in range(ROUNDS):
        for name, row in results.items():
            for config in list(row)[round % len(row):] + list(row)[:round % len(row)]:
                try: done = run(["env", f"LD_PRELOAD={MIMALLOC}", f"{folder}/{name}-rust-checked", str(SAMPLES)] if config == "rust-mimalloc" else [f"{folder}/{name}-{config}", str(1 if config == "rust-debug" else SAMPLES)])
                except RuntimeError as error:
                    failures[f"run {name} {config}"] = str(error); del row[config]; continue
                samples = [line.split() for line in done["out"].splitlines() if line.startswith(name + " ")]
                # The first sample of a process warms its caches and its heap.
                row[config]["ns"] += [int(s[1]) for s in (samples[1:] or samples)]
                row[config]["sums"] = sorted(set(row[config]["sums"]) | {s[2] for s in samples})
                row[config]["mib"].append(done["mib"])
    for name, row in results.items():
        sums = {c: r["sums"] for c, r in row.items()}
        agree = len({s for r in sums.values() for s in r}) == 1
        if not agree: failures[f"sums {name}"] = repr(sums)
        print(f"{name:11}", "same" if agree else "DIFFERENT", " ".join(f"{c}={summary(r['ns'])['median'] / 1e6:.2f}ms/{summary(r['mib'])['median']:.0f}M" for c, r in row.items()), flush=True)
    save("runtime", {"programs": results, "failures": failures})
    print("failures:", list(failures))

main()
