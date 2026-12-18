#!/usr/bin/env python3
"""What a browser sees of the server-rendered page. Run it after backend.py, which builds the servers."""
from common import *

folder = os.path.join(WORK, "backend")
paths = {c: f"{folder}/{c}" for c in ["rust-tuned", "rust-checked", "rattle-dev", "rattle-o3"]} | {"rust-axum": f"{folder}/axum/release/server-axum"}
children, targets = [], []
for i, (config, path) in enumerate(paths.items()):
    if os.path.exists(path):
        children.append(subprocess.Popen([path, f"127.0.0.1:{18300 + i}"])); targets.append(f"{config}=http://127.0.0.1:{18300 + i}/page")
try:
    time.sleep(1)
    raw = os.path.join(WORK, "browser.json")
    subprocess.run(["node", f"{HERE}/browser.mjs", raw, os.environ.get("ROUNDS", "40"), *targets], check=True, timeout=900)
finally:
    for child in children: child.kill(); child.wait()
data = {c: {"rows": sorted({s["rows"] for s in samples}), **{k: summary([s[k] for s in samples]) for k in ("ttfb", "response", "dom", "fcp", "load")}} for c, samples in json.load(open(raw)).items() if samples}
for config, row in data.items(): print(config, row["rows"], " ".join(f"{k}={row[k]['median']:.2f}ms" for k in ("ttfb", "response", "fcp", "load")))
save("frontend", data)
