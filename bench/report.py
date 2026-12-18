#!/usr/bin/env python3
"""report.py FOLDER...: turns the raw results of one or more machines into RESULTS.md. Every number in it comes from there.

Each folder is one machine. Times are compared only within a machine, and then the ratios are averaged."""
import json, os, statistics as st, sys

NAMES = {"rust-debug": "Rust debug", "rust-release": "Rust release", "rust-tuned": "Rust tuned", "rust-checked": "Rust checked", "rust-mimalloc": "Rust checked, mimalloc", "rust-static": "Rust checked, static",
         "rattle-dev": "Rattle dev", "rattle-o3": "Rattle O3", "rattle-plain": "Rattle O3, no checks", "rust-axum": "Rust axum",
         "cargo-debug": "cargo build", "cargo-debug-noinfo": "cargo build, no debug info", "cargo-check": "cargo check", "cargo-release": "cargo build --release",
         "rattle-service": "Rattle dev, resident (`--incremental`)"}
folders = sys.argv[1:]
out = []
say = out.append

def load(kind):
    found = []
    for folder in folders:
        path = os.path.join(folder, kind + ".json")
        if os.path.exists(path): found.append(json.load(open(path)))
    return found

def geo(values): return st.geometric_mean(values) if values else None
def show(value, digits=2): return "–" if value is None else f"{value:,.{digits}f}"
def table(head, rows):
    say("| " + " | ".join(head) + " |"); say("|" + "---|" + "--:|" * (len(head) - 1))
    for row in rows: say("| " + " | ".join(row) + " |")
    say("")

def failures(found):
    for it in found:
        for name, text in (it["data"].get("failures") or {}).items():
            last = [l for l in text.strip().splitlines() if l.strip()][-1][:200]
            say(f"- Failed on one machine: `{name}`: `{last}`")
    say("")

def runtime():
    found = load("runtime")
    if not found: return
    order = ["rust-debug", "rust-release", "rust-tuned", "rust-checked", "rust-mimalloc", "rattle-dev", "rattle-o3", "rattle-plain"]
    configs = [c for c in order if any(c in row for it in found for row in it["data"]["programs"].values())]
    programs = list(found[0]["data"]["programs"])
    def cell(program, config, pick):
        got = [pick(it["data"]["programs"][program][config]) for it in found if config in it["data"]["programs"].get(program, {})]
        return st.median(got) if got else None
    first = found[0]["data"]["programs"]
    def here(program, config): return st.median(first[program][config]["ns"]) / 1e6 if config in first.get(program, {}) else None
    def ratio(program, config):
        got = []
        for it in found:
            row = it["data"]["programs"].get(program, {})
            if config in row and "rust-checked" in row: got.append(st.median(row[config]["ns"]) / st.median(row["rust-checked"]["ns"]))
        return geo(got)
    say(f"## Run time\n\nMedian milliseconds for one pass on the first machine, {found[0]['machine']['cpu']}. Lower is better.\n")
    table(["Program"] + [NAMES[c] for c in configs], [[p] + [show(here(p, c)) for c in configs] for p in programs])
    say(f"As a multiple of Rust checked, averaged over {len(found)} machines (" + ", ".join(it["machine"]["cpu"] for it in found) + "). Rust checked does the same checks as Rattle's Rust dialect. Below 1 is faster than it.\n")
    rows = [[p] + [show(ratio(p, c)) for c in configs] for p in programs]
    rows.append(["**Geometric mean**"] + ["**" + show(geo([r for p in programs if (r := ratio(p, c))])) + "**" + ("" if all(ratio(p, c) for p in programs) else f" of {sum(bool(ratio(p, c)) for p in programs)}") for c in configs])
    table(["Program"] + [NAMES[c] for c in configs], rows)
    say("### Peak memory at run time\n\nMiB, the whole process.\n")
    table(["Program"] + [NAMES[c] for c in configs], [[p] + [show(cell(p, c, lambda r: st.median(r["mib"])), 1) for c in configs] for p in programs])
    failures(found)

def startup():
    found = load("startup")
    if not found: return
    say("## A program that prints one line\n")
    configs = list(found[0]["data"]); pick = lambda c, f: st.median(f(it["data"][c]) for it in found)
    table(["", "Start to end, µs", "Peak MiB", "File, KiB", "Stripped, KiB", "Build, ms"], [[NAMES[c], show(pick(c, lambda r: r["us"]["median"]), 0), show(pick(c, lambda r: r["mib"]), 1),
        show(pick(c, lambda r: r["bytes"]) / 1024, 0), show(pick(c, lambda r: r["stripped"]) / 1024, 0), show(pick(c, lambda r: r["build_s"]) * 1e3, 0)] for c in configs])

def build():
    found = load("build")
    if not found: return
    sizes = list(found[0]["data"]["sizes"]); order = [c for c in ["cargo-debug", "cargo-debug-noinfo", "cargo-check", "cargo-release", "rattle-dev", "rattle-service", "rattle-o3"] if any(c in it["data"]["sizes"][s]["clean"] for it in found for s in sizes)]
    say(f"## Build time\n\nMedian milliseconds, on {len(found)} machines.\n")
    for kind, title in (("clean", "Clean build"), ("edit", "Rebuild after changing one constant in one module"), ("mib", "Peak memory of the largest compiler process, MiB"), ("bytes", "Executable, KiB")):
        say(f"### {title}\n")
        scale = {"mib": 1, "bytes": 1 / 1024}.get(kind, 1e3); digits = 1 if kind == "edit" else 0
        def cell(c, s):
            got = [it["data"]["sizes"][s][kind][c] for it in found if c in it["data"]["sizes"][s][kind]]
            return st.median(st.median(g) if isinstance(g, list) else g for g in got) * scale if got else None
        table([""] + [f"{found[0]['data']['sizes'][s]['lines']:,} lines" for s in sizes], [[NAMES[c]] + [show(cell(c, s), digits) for s in sizes] for c in order if any(cell(c, s) is not None for s in sizes)])
    failures(found)

def backend():
    found = load("backend")
    if not found: return
    servers = [c for c in ["rust-release", "rust-tuned", "rust-checked", "rust-axum", "rattle-dev", "rattle-o3"] if any(c in it["data"]["servers"] for it in found)]
    routes = list(found[0]["data"]["servers"]["rust-tuned"]["routes"])
    get = lambda c, f: st.median(x for it in found if c in it["data"]["servers"] for x in f(it["data"]["servers"][c]))
    say(f"## Backend\n\nAn HTTP/1.1 server under 64 connections, on {len(found)} machines, with the load on other cores.\n")
    say("Requests a second. Higher is better.\n"); table([""] + routes, [[NAMES[c]] + [show(get(c, lambda r: r["routes"][n]["rps"]), 0) for n in routes] for c in servers])
    say("The server's CPU time for each request, µs. Lower is better, and it holds even where the load generator is the limit.\n"); table([""] + routes, [[NAMES[c]] + [show(get(c, lambda r: r["routes"][n]["cpu_us"]), 1) for n in routes] for c in servers])
    say("Latency at the median and at the 99th percentile, µs.\n"); table([""] + routes, [[NAMES[c]] + [show(get(c, lambda r: r["routes"][n]["p50"]), 0) + " / " + show(get(c, lambda r: r["routes"][n]["p99"]), 0) for n in routes] for c in servers])
    table(["", "Idle MiB", "Peak MiB", "File, KiB", "Build, s"], [[NAMES[c], show(get(c, lambda r: r["idle_mib"]), 1), show(get(c, lambda r: r["peak_mib"]), 1), show(get(c, lambda r: [r["bytes"]]) / 1024, 0), show(get(c, lambda r: [r["build_s"]]))] for c in servers])
    failures(found)

def frontend():
    found = load("frontend")
    if not found: return
    say(f"## The page in a browser\n\nA server-rendered page of 200 rows in headless Chrome, median ms on {len(found)} machines.\n")
    configs = list(found[0]["data"]); keys = ["ttfb", "response", "fcp", "load"]
    table(["", "First byte", "Last byte", "First contentful paint", "Load"], [[NAMES[c]] + [show(st.median(it["data"][c][k]["median"] for it in found if c in it["data"])) for k in keys] for c in configs])

def codecs():
    found = load("zlib")
    if not found: return
    say(f"## zlib\n\nMB/s of plain data, the geometric mean over the 12 files of Silesia, on {len(found)} machines. Higher is better.\n")
    drivers = list(found[0]["data"]["drivers"]); tasks = ["compress-1", "compress-6", "compress-9", "decompress"]
    def cell(d, t, key):
        got = [it["data"]["drivers"][d][t][key] for it in found if it["data"]["drivers"].get(d, {}).get(t, {}).get(key)]
        return st.median(got) if got else None
    table([""] + tasks + ["Ratio at 6"], [[d] + [show(cell(d, t, "mb_per_s"), 0) for t in tasks] + [show(cell(d, "compress-6", "ratio"), 3)] for d in drivers])
    failures(found)

def proofs():
    for it in load("proof-library"):
        say("## Proof time\n"); table(["Checked once", "Seconds", "Passed"], [[f"`{k}`", show(v["s"], 0), str(v["ok"])] for k, v in it["data"].items()])
    for it in load("proved"):
        say("### Programs, after the library\n"); table(["", "Seconds", "Proved"], [[f"`{k}`", show(v["s"], 1), str(v["ok"])] for k, v in it["data"]["programs"].items()])
        say("## Planted bugs\n"); table(["Bug", "Rust compiles it, with `-D warnings`", "A quick test", "Then at run time", "Rattle builds it"], [[k, "yes", v["rust"]["tests"], v["rust"]["outcome"], "yes" if v["rattle"]["accepts"] else "**no**"] for k, v in it["data"]["bugs"].items()])

for part in (startup, runtime, build, backend, frontend, codecs, proofs): part()
machines = sorted({json.load(open(os.path.join(f, n)))["machine"]["cpu"] for f in folders for n in os.listdir(f) if n.endswith(".json")})
print("# Results\n\nMade by `bench/report.py` from `results/raw`. Machines: " + "; ".join(machines) + ".\n")
print("\n".join(out))
