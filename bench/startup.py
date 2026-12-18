#!/usr/bin/env python3
"""How long a program that prints one line takes from start to end, its memory and its size."""
from common import *

folder = os.path.join(WORK, "startup"); os.makedirs(folder, exist_ok=True)
source = f"{folder}/hello.rs"
open(source, "w").write('fn main() {\n    println!("Hello, World!");\n}\n')
# A Rattle program is always static, so one of Rust's is too.
STATIC = {"rust-static": ["-Ctarget-feature=+crt-static"]} if sys.platform == "linux" else {}
configs, times, rows = [*RUST, *STATIC, *(RATTLES if os.path.exists(RATTLE) else [])], {}, {}
for config in configs:
    made = run([*rustc("rust-checked", source, f"{folder}/{config}"), *STATIC[config]] if config in STATIC else compile_command(config, source, f"{folder}/{config}"))
    stripped = f"{folder}/{config}.stripped"; shutil.copy(f"{folder}/{config}", stripped); subprocess.run(["strip", stripped], stderr=subprocess.DEVNULL)
    rows[config] = {"build_s": made["wall"], "build_mib": made["mib"], "bytes": os.path.getsize(f"{folder}/{config}"), "stripped": os.path.getsize(stripped), "mib": 0}
for _ in range(300):
    for config in configs:
        done = run([f"{folder}/{config}"])
        times.setdefault(config, []).append(done["wall"] * 1e6)
        rows[config]["mib"] = max(rows[config]["mib"], done["mib"])
for config in configs:
    rows[config]["us"] = summary(times[config])
    print(config, rows[config])
save("startup", rows)
