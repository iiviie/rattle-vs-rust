"""What the measuring scripts share: the compilers' settings, and timing a process with its peak memory."""
import json, os, shutil, statistics, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
WORK = os.path.abspath(os.environ.get("WORK", os.path.join(HERE, "..", "build")))
TOOLCHAIN = os.environ.get("RATTLE_TOOLCHAIN", os.path.expanduser("~/rattle-toolchain"))
RATTLE = os.path.join(TOOLCHAIN, "rattle")
LIBRARY = os.path.join(TOOLCHAIN, "library")
CRATES = "core,os,access,heap,global,alloc,std"
V3 = ["-Ctarget-cpu=x86-64-v3"]
TUNED = ["-Copt-level=3", "-Ccodegen-units=1", "-Clto=fat", "-Cpanic=abort"] + V3

# Rattle always targets x86-64-v3 and aborts on a panic. Its Rust dialect always checks for overflow.
RUST = {
    "rust-debug": [],
    "rust-release": ["-Copt-level=3"],  # what `cargo build --release` does
    "rust-tuned": TUNED,  # the same target and panics as Rattle
    "rust-checked": TUNED + ["-Coverflow-checks=on"],  # and the same checks: the fair comparison
}
RATTLES = {"rattle-dev": [], "rattle-o3": ["-O3", "--whole-program"]}

def rustc(config, source, output):
    return ["rustc", "--edition=2024", "-Awarnings", "--crate-name=app", *RUST[config], "-o", output, source]

def rattle(config, source, output, extra=()):
    library = [f"{c}={LIBRARY}/{c}.rti" for c in CRATES.split(",")]
    return [RATTLE, "build", "--unproved", *RATTLES[config], *extra, "--crate-name", "app", "--library-crates", CRATES,
            "--output", output, *library, f"app={source},core,std"]

def compile_command(config, source, output):
    return rustc(config, source, output) if config in RUST else rattle(config, source, output)

def launcher():
    path = os.path.join(os.path.abspath(WORK), "launch")
    if not os.path.exists(path):
        os.makedirs(os.path.dirname(path), exist_ok=True)
        subprocess.run(["cc", "-O2", "-o", path, f"{HERE}/launch.c"], check=True)
    return path

def run(command, **options):
    """Returns the seconds of wall time, the peak resident MiB of its largest process, its CPU seconds and its output."""
    report = os.path.join(os.path.abspath(WORK), f"report-{os.getpid()}")
    done = subprocess.run([launcher(), report, *command], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **options)
    text = done.stdout.decode("utf-8", "replace")
    if done.returncode: raise RuntimeError(f"the launcher failed: {text}")
    wall, peak, cpu, status = map(int, open(report).read().split())
    if status: raise RuntimeError(f"{' '.join(command)[:300]}\nexited with {status}\n{text[-3000:]}")
    return {"wall": wall / 1e9, "mib": peak / (1024 if sys.platform == "linux" else 1 << 20), "cpu": cpu / 1e6, "out": text}

def summary(values):
    values = sorted(values)
    return {"median": statistics.median(values), "min": values[0], "max": values[-1], "n": len(values)}

def machine():
    def out(*command):
        try: return subprocess.run(command, capture_output=True, text=True).stdout.strip()
        except OSError: return ""
    cpu = next((l.split(":")[1].strip() for l in open("/proc/cpuinfo") if l.startswith("model name")), "") if os.path.exists("/proc/cpuinfo") else ""
    return {"cpu": cpu, "cores": os.cpu_count(), "kernel": out("uname", "-r"), "rustc": out("rustc", "--version"),
            "rattle": open(os.path.join(HERE, "..", "ci", "rattle.commit")).read().strip(), "topology": out("lscpu", "-e=CPU,CORE,SOCKET")}

def save(name, data):
    folder = os.environ.get("RESULTS", os.path.join(HERE, "..", "results", "raw"))
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, name + ".json"), "w") as f:
        json.dump({"machine": machine(), "data": data}, f, indent=1)
