#!/usr/bin/env python3
"""Build time and memory for generated programs of several sizes: clean, and after an edit to one function's module."""
import re, select, sys
from common import *

SIZES = [int(n) for n in os.environ.get("MODULES", "10,50,200").split(",")]
ROUNDS = int(os.environ.get("ROUNDS", 5))
CARGO = {
    # Cargo leaves this off on a CI machine, where a developer's has it on.
    "cargo-debug": (["build"], {"CARGO_INCREMENTAL": "1"}),
    "cargo-debug-noinfo": (["build"], {"CARGO_INCREMENTAL": "1", "CARGO_PROFILE_DEV_DEBUG": "0"}),  # Rattle writes no debug information either
    "cargo-check": (["check"], {"CARGO_INCREMENTAL": "1"}),
    "cargo-release": (["build", "--release"], {}),
}

def edit(folder, module, value):
    path = f"{folder}/src/m{module}.rs"
    text = open(path).read()
    open(path, "w").write(re.sub(r"const EDIT: u64 = \d+;", f"const EDIT: u64 = {value};", text))

def output_of(program): return run([program])["out"].strip()

class Service:
    """`rattle build --incremental`, which builds once, then again for each line that it reads. It prints `ok` after each."""
    def __init__(self, command):
        self.start = time.perf_counter()
        self.child = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        self.seen = b""
        self.peak = 0
        if not self.wait(): raise RuntimeError(self.seen.decode()[-2000:])
        self.first = time.perf_counter() - self.start
    def wait(self):
        while True:
            line = self.child.stdout.readline()
            if not line: raise RuntimeError("the service ended: " + self.seen.decode()[-2000:])
            self.seen += line
            if line.strip() in (b"ok", b"failed"): return line.strip() == b"ok"
    def build(self):
        start = time.perf_counter()
        self.child.stdin.write(b"\n"); self.child.stdin.flush()
        if not self.wait(): raise RuntimeError(self.seen.decode()[-2000:])
        return time.perf_counter() - start
    def end(self):
        self.peak = int(re.search(r"VmHWM:\s+(\d+)", open(f"/proc/{self.child.pid}/status").read()).group(1)) / 1024
        self.child.stdin.close()
        self.child.wait()
        return self.peak

def main():
    results, failures = {}, {}
    for size in SIZES:
        folder = os.path.abspath(f"{WORK}/compile/{size}")
        shutil.rmtree(folder, ignore_errors=True)
        lines = int(run([sys.executable, f"{HERE}/compile/generate.py", folder, str(size)])["out"])
        row = results[size] = {"lines": lines, "clean": {}, "edit": {}, "mib": {}, "cpu": {}, "bytes": {}}
        def note(kind, config, done):
            row[kind].setdefault(config, []).append(done["wall"])
            if kind == "clean":
                row["mib"].setdefault(config, []).append(done["mib"]); row["cpu"].setdefault(config, []).append(done["cpu"])
        expected = {}
        for round in range(ROUNDS):
            value = round + 1
            for config, (words, variables) in CARGO.items():
                target = f"{folder}/target-{config}"; shutil.rmtree(target, ignore_errors=True)
                environment = os.environ | variables | {"CARGO_TARGET_DIR": target}
                command = ["cargo", *words, "--offline", "--quiet"]
                edit(folder, size // 2, 0)
                note("clean", config, run(command, cwd=folder, env=environment))
                edit(folder, size // 2, value)
                note("edit", config, run(command, cwd=folder, env=environment))
                if config != "cargo-check":
                    program = f"{target}/{'release' if 'release' in config else 'debug'}/app"
                    expected.setdefault(value, set()).add(output_of(program)); row["bytes"][config] = os.path.getsize(program)
            if not os.path.exists(RATTLE): continue
            for config in RATTLES:
                try:
                    program = f"{folder}/{config}"
                    edit(folder, size // 2, 0)
                    note("clean", config, run(rattle(config, f"{folder}/src/main.rs", program)))
                    edit(folder, size // 2, value)
                    note("edit", config, run(rattle(config, f"{folder}/src/main.rs", program)))
                    expected[value].add(output_of(program)); row["bytes"][config] = os.path.getsize(program)
                except RuntimeError as error: failures[f"{size} {config}"] = str(error); print(str(error)[-2500:], flush=True)
        if os.path.exists(RATTLE):
            try:
                edit(folder, size // 2, 0)
                program = f"{folder}/service"
                service = Service(rattle("rattle-dev", f"{folder}/src/main.rs", program, ["--incremental"]))
                row["clean"]["rattle-service"] = [service.first]
                seen = {output_of(program)}
                for value in range(1, ROUNDS * 2 + 1):
                    edit(folder, size // 2, value)
                    taken = service.build(); output = output_of(program)
                    row["edit"].setdefault("rattle-service", []).append(taken)
                    # Each edit changes the output, so an old program can't pass for a new one.
                    if output in seen: raise RuntimeError(f"edit {value} left the program as it was")
                    seen.add(output)
                    if value in expected: expected[value].add(output)
                row["mib"]["rattle-service"] = [service.end()]
            except (RuntimeError, BrokenPipeError) as error: failures[f"{size} service"] = str(error); print(str(error)[-2500:], flush=True)
        wrong = {v: list(s) for v, s in expected.items() if len(s) != 1}
        if wrong: failures[f"{size} outputs"] = repr(wrong)
        for kind in ("clean", "edit"):
            print(size, lines, kind, " ".join(f"{c}={statistics.median(t):.3f}s" for c, t in row[kind].items()), flush=True)
        print(size, "MiB", " ".join(f"{c}={statistics.median(t):.0f}" for c, t in row["mib"].items()), flush=True)
    save("build", {"sizes": results, "failures": failures})
    print("failures:", failures)

main()
