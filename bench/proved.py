#!/usr/bin/env python3
"""Plants bugs in a small proved crate and in its Rust twin, and records which compiler notices.
It also times the proofs: the standard library's once, and then each program's. Run it on a checkout with build/rattle."""
import re, sys
from common import *

ROOT = os.path.join(os.environ.get("RATTLE_ROOT", os.path.expanduser("~/rattle")), "rattle")
BUGS = {
    "none": None,
    "wrong comparison": ("x < limit", "x <= limit"),
    "one past the end": ("while i < items.len()", "while i <= items.len()"),
    "skips elements": ("i += 1;", "i += 2;"),
}
PROGRAMS = ["//tests/first_programs/bank", "//tests/first_programs/word_frequency", "//tests/programs/cat", "//tests/programs/set/app", "//tests/programs/counter", "//tests/programs/vec/app"]

def bazel(*words, timeout=5 * 3600):
    start = time.perf_counter()
    done = subprocess.run(["bazel", *words], cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=timeout)
    return time.perf_counter() - start, done.returncode, done.stdout

def main():
    what = sys.argv[1]
    data = {}
    if what == "library":
        for label in ("//library/core", "//library/std"):
            seconds, code, text = bazel("build", label); data[label] = {"s": seconds, "ok": code == 0}; print(label, seconds, code, text[-1500:], flush=True)
        save("proof-library", data); return
    package = os.path.join(ROOT, "ours"); shutil.rmtree(package, ignore_errors=True); shutil.copytree(f"{HERE}/proved", package)
    folder = os.path.join(WORK, "proved"); os.makedirs(folder, exist_ok=True)
    for name, change in BUGS.items():
        row = data[name] = {}
        for path, into in ((f"{HERE}/proved/sift/src/lib.rt", f"{package}/sift/src/lib.rt"), (f"{HERE}/proved/sift.rs", f"{folder}/sift.rs")):
            text = open(path).read()
            if change: assert text.count(change[0]) == 1, (path, change); text = text.replace(*change)
            open(into, "w").write(text)
        made = run(["rustc", "--edition=2024", "-Dwarnings", "-Adead_code", "-o", f"{folder}/sift", f"{folder}/sift.rs"])
        tests = run([f"{folder}/sift"]); after = subprocess.run([f"{folder}/sift", "more"], capture_output=True, text=True)
        row["rust"] = {"compiles": True, "s": made["wall"], "tests": tests["out"].strip(), "outcome": "panics" if after.returncode else after.stdout.splitlines()[-1]}
        seconds, code, text = bazel("build", "//ours/sift")
        goals = [line.strip() for line in text.splitlines() if re.search(r"error|goal|prove", line)]
        row["rattle"] = {"accepts": code == 0, "s": seconds, "says": goals[:12]}
        print(name, row["rust"], code, f"{seconds:.1f}s\n", text[-2500:], flush=True)
    programs = {}
    for label in PROGRAMS:
        seconds, code, text = bazel("build", label); programs[label] = {"s": seconds, "ok": code == 0}; print(label, seconds, code, text[-800:], flush=True)
    save("proved", {"bugs": data, "programs": programs})

main()
