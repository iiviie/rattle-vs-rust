#!/usr/bin/env python3
"""Load on one HTTP server at a time, pinned to half of the cores, with wrk on the other half."""
import http.client, re
from common import *

ROUTES = {"text": "/", "json": "/json", "lookup": "/users/42", "page": "/page"}
ROUNDS, SECONDS, CONNECTIONS = int(os.environ.get("ROUNDS", 3)), int(os.environ.get("SECONDS_EACH", 5)), 64

def halves():
    """Two lists of CPUs that share no core."""
    rows = [line.split() for line in subprocess.run(["lscpu", "-e=CPU,CORE"], capture_output=True, text=True).stdout.splitlines()[1:]]
    cores = sorted({int(core) for _, core in rows})
    first = set(cores[:max(1, len(cores) // 2)])
    pick = lambda wanted: ",".join(cpu for cpu, core in rows if (int(core) in first) == wanted)
    return pick(True), pick(False)

def get(port, path):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=10)
    connection.request("GET", path); reply = connection.getresponse(); body = reply.read(); connection.close()
    return reply.status, body

def status(pid, field):
    return int(re.search(field + r":\s+(\d+)", open(f"/proc/{pid}/status").read()).group(1)) / 1024

def cpu(pid):
    """The CPU seconds that the process has used."""
    fields = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")

def seconds(text):
    number, unit = re.match(r"([\d.]+)(us|ms|s)", text).groups()
    return float(number) * {"us": 1e-6, "ms": 1e-3, "s": 1}[unit]

def main():
    folder = os.path.join(WORK, "backend"); os.makedirs(folder, exist_ok=True)
    servers, rows, failures, bodies = {}, {}, {}, {}
    for config in ["rust-release", "rust-tuned", "rust-checked", "rattle-dev", "rattle-o3"]:
        if config.startswith("rattle") and not os.path.exists(RATTLE): continue
        try:
            made = run(compile_command(config, f"{HERE}/programs/server.rs", f"{folder}/{config}"))
            servers[config] = f"{folder}/{config}"; rows[config] = {"build_s": made["wall"], "build_mib": made["mib"]}
        except RuntimeError as error: failures[config] = str(error); print(config, str(error)[-2500:], flush=True)
    environment = os.environ | {"CARGO_TARGET_DIR": f"{folder}/axum", "RUSTFLAGS": V3[0]}
    made = run(["cargo", "build", "--release", "--quiet"], cwd=f"{HERE}/axum", env=environment)
    servers["rust-axum"] = f"{folder}/axum/release/server-axum"; rows["rust-axum"] = {"build_s": made["wall"], "build_mib": made["mib"]}
    for config in servers:
        rows[config] |= {"bytes": os.path.getsize(servers[config]), "ready_ms": [], "idle_mib": [], "peak_mib": [], "routes": {r: {"rps": [], "p50": [], "p99": [], "cpu_us": [], "errors": 0} for r in ROUTES}}
    mine, load = halves()
    port = 18100
    for round in range(ROUNDS):
        order = list(servers); order = order[round % len(order):] + order[:round % len(order)]
        for config in order:
            port += 1
            start = time.perf_counter()
            child = subprocess.Popen(["taskset", "-c", mine, servers[config], f"127.0.0.1:{port}"])
            try:
                while True:
                    try: get(port, "/"); break
                    except OSError:
                        if child.poll() is not None or time.perf_counter() - start > 20: raise RuntimeError(f"{config} didn't start")
                        time.sleep(0.0005)
                row = rows[config]
                row["ready_ms"].append((time.perf_counter() - start) * 1e3); row["idle_mib"].append(status(child.pid, "VmRSS"))
                for name, path in ROUTES.items():
                    code, body = get(port, path)
                    body = re.sub(rb'"visits":\d+', b'"visits":N', body)
                    bodies.setdefault(name, {}).setdefault((code, body), set()).add(config)
                    before = cpu(child.pid)
                    text = subprocess.run(["taskset", "-c", load, "wrk", "-t2", f"-c{CONNECTIONS}", f"-d{SECONDS}s", "--latency", f"http://127.0.0.1:{port}{path}"], capture_output=True, text=True).stdout
                    cell = row["routes"][name]
                    cell["rps"].append(float(re.search(r"Requests/sec:\s+([\d.]+)", text).group(1)))
                    cell["cpu_us"].append((cpu(child.pid) - before) / int(re.search(r"(\d+) requests in", text).group(1)) * 1e6)
                    for q in ("50", "99"): cell["p" + q].append(seconds(re.search(rf"^\s+{q}%\s+(\S+)$", text, re.M).group(1)) * 1e6)
                    if "Non-2xx" in text or "Socket errors" in text: cell["errors"] += 1; print(config, name, text, flush=True)
                row["peak_mib"].append(status(child.pid, "VmHWM"))
            except RuntimeError as error: failures[f"{config} {round}"] = str(error); print(error, flush=True)
            finally: child.kill(); child.wait()
    for name, seen in bodies.items():
        if len(seen) != 1: failures[f"bodies {name}"] = repr([(code, len(body), sorted(who)) for (code, body), who in seen.items()])
    for config, row in rows.items():
        print(config, f"idle {statistics.median(row['idle_mib']):.1f} peak {statistics.median(row['peak_mib']):.1f} MiB", " ".join(f"{n}={statistics.median(c['rps']):.0f}/s p99 {statistics.median(c['p99']):.0f}us cpu {statistics.median(c['cpu_us']):.1f}us" for n, c in row["routes"].items()), flush=True)
    save("backend", {"servers": rows, "failures": failures, "server_cpus": mine, "load_cpus": load})
    print("failures:", failures)

main()
