#!/usr/bin/env python3
"""Check this repo's two models. With no arguments, act as an AEL producer."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path.cwd()
HERE = Path(__file__).resolve().parent
CLAIM = "invariant.trustworthy_status"
# Only these exact bindings can earn evidence. Never execute a path from the plan.
CHECKS = {
    "fresh": ("tlc", "Freshness.tla", "omit_read_check",
              "milestone_stale_evidence_cannot_close_a_milestone"),
    "skip": ("lean4", "Acceptance.lean", "count_skip_as_pass",
             "milestone_ignored_missing_and_conflicting_tests_do_not_pass"),
}


def check_sources():
    files = ["src/milestone/evidence.rs", "src/milestone/runner.rs", "tests/milestone.rs"]
    current = [f"{hashlib.sha256(Path(p).read_bytes()).hexdigest()}  {p}" for p in files]
    if current != (HERE / "sources.sha256").read_text().splitlines():
        raise ValueError("Source drift. Review the code, models and tests before updating sources.sha256.")


def run(log, command, *, cwd=HERE, expected=0):
    result = subprocess.run(command, cwd=cwd, stdin=subprocess.DEVNULL, text=True,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log.write(result.stdout)
    if result.returncode != expected:
        raise ValueError(f"{command[0]} exited {result.returncode}. See {log.name}")
    return result.stdout.splitlines()


def freshness(out, log):
    if not os.environ.get("TLA2TOOLS"):
        raise ValueError("Set TLA2TOOLS to a trusted tla2tools.jar (tested with TLC 2.16).")
    jar = Path(os.environ["TLA2TOOLS"]).resolve(strict=True)
    print("TLA2TOOLS sha256", hashlib.sha256(jar.read_bytes()).hexdigest(), file=log)
    run(log, ["java", "--version"])
    for config, failures in [("Freshness", 0), ("WithoutCheck", 1)]:
        lines = run(log, ["java", "-cp", jar, "Reachable.java", config, out / (config + ".mmd")],
                    expected=failures)
        summary = f"NoStalePass states=9 transitions=12 violations={failures}"
        if summary not in lines:
            raise ValueError(f"Unexpected state space or invariant result in {log.name}")
        print(config, summary, file=sys.stderr)
        if failures:
            traces = [s for s in lines if s.startswith("TRACE ")]
            if len(traces) != 1 or traces[0] not in (
                "TRACE Init Finish Edit Publish Read", "TRACE Init Finish Publish Edit Read"
            ):
                raise ValueError(f"Expected a four-step stale read counterexample in {log.name}")
            print(traces[0], file=sys.stderr)


def acceptance(out, log):
    lean = os.environ.get("LEAN_BIN", "lean")
    run(log, [lean, "--version"])
    lines = run(log, [lean, "-DwarningAsError=true", "Acceptance.lean"])
    labels = {
        "bounded": "Counts cannot exceed list length",
        "acceptance_iff": "Every item passed or was reviewed",
        "skipped_never_verifies": "A skip blocks acceptance",
        "catches_count_skip_as_pass": "Counting skips accepts the singleton [skip]",
    }
    if {s.split()[1] for s in lines if s.startswith("PROVED ")} != labels.keys():
        raise ValueError(f"Missing proof or axiom audit in {log.name}")
    chart = ["flowchart LR"] + [f'  {key}["{label}"]' for key, label in labels.items()]
    for line in lines:
        if line.startswith("DEP "):
            _, dep, name = line.split()
            if dep in labels and name in labels:
                chart.append(f"  {dep} --> {name}")
    (out / "Acceptance.mmd").write_text("\n".join(chart) + "\n")
    print("Lean verified the counting rule and rejected the skip mutant.", file=sys.stderr)


def selected(plan):
    for claim in plan["claims"]:
        if claim["claim"] != CLAIM:
            continue
        for obligation in claim["obligations"]:
            key = obligation["id"]
            if key not in CHECKS:
                continue
            method, model, mutation, _ = CHECKS[key]
            verifier = "file:scripts/formal/" + model
            for scope in obligation["scopes"]:
                for check in scope["checks"]:
                    if (scope["scope"], check["method"], check["verifier"]) == ("native", method, verifier):
                        yield key, method, verifier, mutation if mutation in check["mutations"] else None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--local", choices=["fresh", "skip", "all"], nargs="?", const="all",
                        help="Run models and their Rust tests without AEL")
    args = parser.parse_args()
    if HERE != ROOT / "scripts/formal":
        raise ValueError("Run from the project root with its own scripts/formal/check.py")
    check_sources()
    if args.local:
        keys = list(CHECKS) if args.local == "all" else [args.local]
    else:
        if sys.stdin.isatty():
            parser.error("Use --local to run the checks without an AEL plan on stdin.")
        plan = json.load(sys.stdin)
        checks = list(selected(plan))
        keys = sorted({key for key, *_ in checks})
        if not keys or not plan["revision"] or plan["observations"]:
            raise ValueError("Expected a fresh AEL plan for the milestone checks")
    output_root = ROOT / ".agent-spec/formal"
    for directory in (output_root.parent, output_root):
        if directory.is_symlink():
            raise ValueError(f"Refusing linked output directory {directory}")
        directory.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(dir=output_root, prefix="run-"))
    print(f"Formal evidence and Mermaid diagrams in {out}", file=sys.stderr)
    for key in keys:
        with (out / (key + ".log")).open("x") as log:
            (freshness if key == "fresh" else acceptance)(out, log)
    if args.local:
        names = [CHECKS[key][3] for key in keys]
        with (out / "rust.log").open("x") as log:
            lines = run(log, ["cargo", "test", "--locked", "--test", "milestone", "--", "--exact", *names],
                        cwd=ROOT)
            for name in names:
                if lines.count(f"test {name} ... ok") != 1:
                    raise ValueError(f"Missing passing Rust test {name}")
                print(f"PASS {name}", file=sys.stderr)
    check_sources()
    if not args.local:
        records = []
        for key, method, verifier, mutation in checks:
            records.append(dict(claim=CLAIM, obligation=key, scope="native", method=method,
                                verifier=verifier, result="supports", producer="milestone-models",
                                artifact=str(out.relative_to(ROOT) / (key + ".log")),
                                mutations={mutation: "killed"} if mutation else {}))
        print(json.dumps(dict(version=1, revision=plan["revision"], records=records)))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError) as error:
        sys.exit(f"Formal checks blocked: {error}")
