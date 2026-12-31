#!/usr/bin/env python3
"""Paired fresh-process TODO measurements. No GUI automation or third-party Python packages."""
from datetime import datetime, timezone
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import random
import selectors
import statistics
import subprocess
import time
from wayland_observer import ToplevelObserver

ROOT = Path(__file__).resolve().parents[2]
APPS = {name: ROOT / f"benchmarks/Todo/{name}/bin/Release/net11.0/Todo.{name}.dll"
        for name in ("Cosmic", "Avalonia")}


def percentile(values, q):
    values = sorted(values)
    pos = (len(values) - 1) * q
    lo = math.floor(pos)
    return values[lo] + (values[math.ceil(pos)] - values[lo]) * (pos - lo)


def describe(values):
    return dict(n=len(values), median=statistics.median(values), p95=percentile(values, .95),
                minimum=min(values), maximum=max(values), stdev=statistics.stdev(values) if len(values) > 1 else 0)


def usage(pid):
    stat = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    status = dict(line.split(":", 1) for line in Path(f"/proc/{pid}/status").read_text().splitlines() if ":" in line)
    rollup = dict(line.split(":", 1) for line in Path(f"/proc/{pid}/smaps_rollup").read_text().splitlines() if ":" in line)
    return dict(cpu_seconds=(int(stat[11]) + int(stat[12])) / os.sysconf("SC_CLK_TCK"),
                rss_kib=int(status["VmRSS"].split()[0]), pss_kib=int(rollup["Pss"].split()[0]))


class App:
    def __init__(self, name, count, directory, tag):
        self.log = (directory / f"{tag}-{name}.stderr.log").open("w")
        env = dict(os.environ)
        env.pop("DISPLAY", None)  # Fail rather than silently benchmarking XWayland.
        env.pop("WAYLAND_DEBUG", None)
        self.observer = ToplevelObserver("TODO — Cosmic.Net" if name == "Cosmic" else "TODO — Avalonia")
        self.started = time.perf_counter()
        self.p = subprocess.Popen(["dotnet", str(APPS[name]), "--probe", "--count", str(count)],
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.log,
                                  text=True, bufsize=1, env=env, cwd=ROOT)
        self.selector = selectors.DefaultSelector()
        self.selector.register(self.p.stdout, selectors.EVENT_READ, "stdout")
        self.selector.register(self.observer.socket, selectors.EVENT_READ, "wayland")
        self.sequence = 0
        try:
            ready_at = None
            deadline = self.started + 30
            while ready_at is None or self.observer.mapped_at is None:
                events = self.selector.select(timeout=max(0, deadline - time.perf_counter()))
                if not events: raise TimeoutError("Ready/mapped window not observed within 30 seconds")
                for key, _ in events:
                    if key.data == "wayland": self.observer.pump()
                    else:
                        if self.p.stdout.readline().strip() != "READY": raise RuntimeError("Missing READY")
                        ready_at = time.perf_counter()
            self.startup_ms = (ready_at - self.started) * 1000
            self.mapped_ms = (self.observer.mapped_at - self.started) * 1000
        except BaseException:
            self.close()
            raise

    def line(self):
        deadline = time.perf_counter() + 30
        while True:
            events = self.selector.select(timeout=max(0, deadline - time.perf_counter()))
            if not events: raise TimeoutError("App did not respond in 30 seconds")
            for key, _ in events:
                if key.data == "wayland": self.observer.pump(); continue
                line = self.p.stdout.readline()
                if not line: raise RuntimeError(f"App exited unexpectedly ({self.p.poll()}); inspect stderr")
                return line.strip()

    def command(self, command):
        self.p.stdin.write(command + "\n")
        self.p.stdin.flush()
        response = json.loads(self.line())
        self.sequence += 1
        if response["sequence"] != self.sequence or response["command"] != command:
            raise AssertionError("Protocol sequence mismatch")
        return response

    def close(self):
        try:
            if self.p.poll() is None:
                self.p.stdin.write("stop\n")
                self.p.stdin.flush()
                self.p.wait(timeout=10)
            if self.p.returncode != 0:
                raise RuntimeError(f"App exit code {self.p.returncode}")
        finally:
            if self.p.poll() is None:
                self.p.kill()
                self.p.wait()
            self.selector.close()
            self.observer.close()
            self.p.stdin.close()
            self.p.stdout.close()
            self.log.close()


def summary(data):
    result = {}
    for name in APPS:
        starts = [x for x in data["startup"] if x["framework"] == name]
        result[name] = {key: describe([x[key] for x in starts])
                        for key in ("startup_ms", "mapped_ms")} if starts else {}
        runs = [x for x in data["desktop"] if x["framework"] == name]
        if runs:
            for key in ("idle_rss_kib", "idle_pss_kib", "idle_cpu_percent_one_core", "burst_cpu_seconds", "burst_wall_seconds", "burst_roundtrip_p95_ms"):
                result[name][key] = describe([x[key] for x in runs])
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--count", type=int, default=100)
    parser.add_argument("--startup-pairs", type=int, default=20)
    parser.add_argument("--desktop-pairs", type=int, default=5)
    parser.add_argument("--idle-seconds", type=float, default=30)
    parser.add_argument("--burst-seconds", type=float, default=10)
    parser.add_argument("--rate", type=int, default=30)
    parser.add_argument("--seed", type=int, default=20261231)
    args = parser.parse_args()
    if args.startup_pairs < 0 or args.desktop_pairs < 0 or args.startup_pairs + args.desktop_pairs == 0 or min(args.count, args.idle_seconds, args.burst_seconds, args.rate) <= 0:
        parser.error("Counts, durations and rate must be positive")
    if (args.output / "desktop.json").exists():
        parser.error("Output already contains desktop.json; use a new directory to preserve raw results")
    args.output.mkdir(parents=True, exist_ok=True)
    data = dict(config={k: str(v) if isinstance(v, Path) else v for k, v in vars(args).items()},
                environment=dict(timestamp_utc=datetime.now(timezone.utc).isoformat(), platform=platform.platform(),
                                 cpu_affinity=sorted(os.sched_getaffinity(0)),
                                 cpu_max=Path("/sys/fs/cgroup/cpu.max").read_text().strip() if Path("/sys/fs/cgroup/cpu.max").exists() else None,
                                 cpu=Path("/proc/cpuinfo").read_text(),
                                 dotnet=subprocess.check_output(["dotnet", "--info"], text=True),
                                 wayland=os.environ.get("WAYLAND_DISPLAY"), display_removed=True,
                                 commit=subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
                                 binaries={name: hashlib.sha256(p.read_bytes()).hexdigest() for name, p in APPS.items()},
                                 source_sha256={str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest()
                                     for folder in (ROOT / "benchmarks/Todo", ROOT / "src")
                                     for p in folder.rglob("*") if p.is_file() and p.suffix in (".cs", ".csproj", ".py")
                                     and not ({"bin", "obj", ".bdn"} & set(p.parts))},
                                 deps_sha256={name: hashlib.sha256(p.with_suffix(".deps.json").read_bytes()).hexdigest() for name, p in APPS.items()},
                                 native_sha256=hashlib.sha256((APPS["Cosmic"].parent / "libcosmic_dotnet_native.so").read_bytes()).hexdigest()),
                warmup=[], startup=[], desktop=[])
    rng = random.Random(args.seed)

    def save():
        (args.output / "desktop.json").write_text(json.dumps(data, indent=2) + "\n")

    for name in APPS:
        app = App(name, args.count, args.output, "warmup")
        data["warmup"].append(dict(framework=name, startup_ms=app.startup_ms, mapped_ms=app.mapped_ms))
        time.sleep(1)
        app.close()
    for pair in range(args.startup_pairs):
        order = list(APPS); rng.shuffle(order)
        for name in order:
            app = App(name, args.count, args.output, f"startup-{pair}")
            data["startup"].append(dict(pair=pair, framework=name, startup_ms=app.startup_ms, mapped_ms=app.mapped_ms))
            time.sleep(.25)
            app.close()
            save()
        print(f"Startup pair {pair + 1}/{args.startup_pairs}", flush=True)
    for pair in range(args.desktop_pairs):
        order = list(APPS); rng.shuffle(order)
        for name in order:
            app = App(name, args.count, args.output, f"desktop-{pair}")
            try:
                # Warm JIT and native rendering without changing final task state.
                for _ in range(30):
                    app.command("toggle"); time.sleep(1 / args.rate)
                time.sleep(2)
                maps = sorted({line.split()[-1] for line in Path(f"/proc/{app.p.pid}/maps").read_text().splitlines()
                               if any(word in line.lower() for word in ("libegl", "libgl", "vulkan", "mesa", "skia", "dri.so"))})
                before = usage(app.p.pid); idle_start = time.perf_counter()
                samples = []
                while time.perf_counter() - idle_start < args.idle_seconds:
                    samples.append(usage(app.p.pid)); time.sleep(.25)
                idle_end = time.perf_counter(); after = usage(app.p.pid)
                rounds = max(1, round(args.burst_seconds * args.rate))
                latencies = []; lateness = []
                cpu_start = after["cpu_seconds"]; start = time.perf_counter()
                for i in range(rounds):
                    target = start + i / args.rate
                    time.sleep(max(0, target - time.perf_counter()))
                    began = time.perf_counter()
                    lateness.append(max(0, (began - target) * 1000))
                    reply = app.command("toggle")
                    latencies.append((time.perf_counter() - began) * 1000)
                    expected = args.count if i % 2 == 0 else 0
                    if reply["count"] != args.count or reply["completed"] != expected:
                        raise AssertionError("Workload state mismatch")
                time.sleep(max(0, start + args.burst_seconds - time.perf_counter()) + .5)
                burst_end = time.perf_counter(); final = usage(app.p.pid)
                # Structural/filter path is validated outside the timed burst.
                app.command("filter"); app.command("filter")
                result = dict(pair=pair, framework=name, startup_ms=app.startup_ms, graphics_mappings=maps,
                              idle_samples=samples, idle_elapsed=idle_end-idle_start,
                              idle_rss_kib=statistics.median(x["rss_kib"] for x in samples),
                              idle_pss_kib=statistics.median(x["pss_kib"] for x in samples),
                              idle_cpu_percent_one_core=100*(after["cpu_seconds"]-before["cpu_seconds"])/(idle_end-idle_start),
                              burst_commands=rounds, burst_cpu_seconds=final["cpu_seconds"]-cpu_start,
                              burst_wall_seconds=burst_end-start, burst_roundtrip_ms=latencies,
                              burst_roundtrip_p95_ms=percentile(latencies,.95), schedule_lateness_ms=lateness,
                              burst_final=final)
                data["desktop"].append(result); save()
                print(f"Desktop pair {pair + 1}/{args.desktop_pairs}: {name} done", flush=True)
            finally:
                app.close()
    data["summary"] = summary(data); save()
    print(json.dumps(data["summary"], indent=2))


if __name__ == "__main__":
    main()
