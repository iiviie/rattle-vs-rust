#!/usr/bin/env python3
"""Rattle's zlib example against Rust's zlib-rs and miniz_oxide, and libdeflate in C, on the Silesia corpus.

The Rattle programs are built at O3 from the source that its repository proves, but this build skips the proofs."""
import io, urllib.request, zipfile, zlib
from common import *

NAMES = "dickens mozilla mr nci ooffice osdb reymont samba sao webster xml x-ray".split()
URL = "https://raw.githubusercontent.com/MiloszKrajewski/SilesiaCorpus/master/%s.zip"
ROOT = os.path.join(os.environ.get("RATTLE_ROOT", os.path.expanduser("~/rattle")), "rattle")
ROUNDS = int(os.environ.get("ROUNDS", 7))
folder = os.path.abspath(os.path.join(WORK, "zlib")); os.makedirs(folder, exist_ok=True)

def rattle_driver(variant):
    build = f"{ROOT}/examples/zlib/benchmark/drivers/rattle/BUILD.bazel"
    text = open(build).read()
    if "unproved_driver" not in text:
        rule = text[text.index("rattle_binary("):].replace('name = "driver"', 'name = "unproved_driver",\n    proved = False,\n    root = "src/main.rt"')
        open(build, "a").write("\n" + rule)
    target = "examples/zlib/benchmark/drivers/rattle"
    made = subprocess.run(["bazel", "build", f"--define=variant={variant}", f"//{target}:unproved_driver"], cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    print(made.stdout[-1500:], flush=True)
    if made.returncode: raise RuntimeError(made.stdout[-3000:])
    shutil.copy(f"{ROOT}/bazel-bin/{target}/unproved_driver", f"{folder}/rattle-{variant}")
    os.chmod(f"{folder}/rattle-{variant}", 0o755)

def main():
    failures, drivers = {}, []
    for name in NAMES:
        path = f"{folder}/{name}"
        if not os.path.exists(path):
            archive = zipfile.ZipFile(io.BytesIO(urllib.request.urlopen(URL % name).read()))
            data = archive.read(archive.namelist()[0]); open(path, "wb").write(data); open(path + ".z", "wb").write(zlib.compress(data, 6))
    for feature in ("zlib-rs", "miniz", "libdeflate"):
        target = f"{folder}/target-{feature}"
        run(["cargo", "build", "--release", "--quiet", "--features", feature], cwd=f"{HERE}/zlib/driver", env=os.environ | {"CARGO_TARGET_DIR": target, "RUSTFLAGS": "-Ctarget-cpu=native", "CFLAGS": "-O3 -march=native"})
        shutil.copy(f"{target}/release/zlib-driver", f"{folder}/{feature}"); drivers.append(feature)
    for variant in ("faster", "assembly", "lean-zip") if os.path.exists(f"{ROOT}/build/rattle") else ():
        try: rattle_driver(variant); drivers.append(f"rattle-{variant}")
        except RuntimeError as error: failures[variant] = str(error)
    sizes = {n: os.path.getsize(f"{folder}/{n}") for n in NAMES}
    tasks = {"compress-1": ("compress-zlib", "1", ""), "compress-6": ("compress-zlib", "6", ""), "compress-9": ("compress-zlib", "9", ""), "decompress": ("decompress-zlib", "6", ".z")}
    data = {d: {t: {n: {"ns": [], "bytes": 0} for n in NAMES} | {"mib": []} for t in tasks} for d in drivers}
    for round in range(ROUNDS):
        for task, (word, level, suffix) in tasks.items():
            if task == "compress-9" and round > 2: continue
            for driver in drivers[round % len(drivers):] + drivers[:round % len(drivers)]:
                words = [w for n in NAMES for w in (str(sizes[n]), f"{folder}/{n}{suffix}")]
                with open(f"{folder}/out", "wb") as out, open(f"{folder}/err", "wb") as err:
                    child = subprocess.Popen([launcher(), f"{folder}/report", "taskset", "-c", "1", f"{folder}/{driver}", word, level, *words], stdout=out, stderr=err)
                    child.wait(); _, peak, _, status = map(int, open(f"{folder}/report").read().split())
                if status: failures[f"{driver} {task}"] = open(f"{folder}/err").read()[-500:] + f" status {status}"; continue
                lines = [l.split() for l in open(f"{folder}/err").read().splitlines()]
                data[driver][task]["mib"].append(peak / 1024)
                with open(f"{folder}/out", "rb") as out:
                    for n, (ns, written) in zip(NAMES, lines, strict=True):
                        got = out.read(int(written))
                        if round == 0:  # zlib itself checks each answer.
                            good = got == open(f"{folder}/{n}", "rb").read() if suffix else zlib.decompress(got) == open(f"{folder}/{n}", "rb").read()
                            if not good: failures[f"{driver} {task} {n}"] = "wrong output"
                        data[driver][task][n]["ns"].append(int(ns)); data[driver][task][n]["bytes"] = int(written)
    for driver in drivers:
        for task in tasks:
            cell = data[driver][task]
            if not cell["mib"]: continue
            speeds = [sizes[n] / statistics.median(cell[n]["ns"]) * 1e3 for n in NAMES]
            cell["mb_per_s"] = statistics.geometric_mean(speeds)
            cell["ratio"] = sum(sizes.values()) / sum(cell[n]["bytes"] for n in NAMES) if task != "decompress" else None
            print(f"{driver:16} {task:11} {cell['mb_per_s']:8.0f} MB/s  ratio {cell['ratio'] or 0:.3f}  {statistics.median(cell['mib']):.0f} MiB", flush=True)
    save("zlib", {"drivers": data, "sizes": sizes, "failures": failures}); print("failures:", failures)

main()
