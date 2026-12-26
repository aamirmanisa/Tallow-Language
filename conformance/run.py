#!/usr/bin/env python3
"""Run the conformance suite against a Tallow binary.

Every case is a `.tl` program plus a `.json` expectation produced by `--refresh`.
A case is accepted only when all selected planes agree with the
expectation, so a plane that silently diverges fails the suite instead of the user.

    python3 conformance/run.py --tallow /path/to/tallow
    python3 conformance/run.py --tallow /path/to/tallow --refresh
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

CASES = Path(__file__).resolve().parent / "cases"
PLANES = (("interpret", ["--interpret"]), ("native", ["--require-native"]))


def _child_env() -> dict:
    # A minimal environment, but PATH comes from the caller: a hard-coded
    # "/usr/bin:/bin" hid any clang installed elsewhere (Homebrew, /opt, a CI
    # toolchain), so every native case failed with "clang not found on PATH"
    # even though the caller had one.
    env = {"TALLOW_ALLOW_DIRECT": "1", "PATH": os.environ.get("PATH", "/usr/bin:/bin")}
    # Network cases need a scope register that authorizes their loopback host;
    # pass the caller's through (cases that need it declare "requires_env").
    if os.environ.get("TALLOW_SCOPE_REGISTER"):
        env["TALLOW_SCOPE_REGISTER"] = os.environ["TALLOW_SCOPE_REGISTER"]
    return env


def run_one(tallow: str, program: Path, plane_args: list[str]) -> dict:
    p = subprocess.run([tallow, "run", *plane_args, str(program)],
                       capture_output=True, text=True, timeout=120,
                       env=_child_env())
    return {"stdout": p.stdout, "stderr": p.stderr, "exit": p.returncode}


DIAGNOSTIC_CODE = re.compile(r"\bE[0-9]{4}\b")


def agrees(expect: dict, got: dict) -> tuple[bool, str]:
    kind = expect["kind"]
    if kind == "accept":
        if got["exit"] != 0:
            return False, f"exit {got['exit']}: {got['stderr'].strip()[:200]}"
        if got["stdout"] != expect["stdout"]:
            return False, f"stdout {got['stdout']!r} != {expect['stdout']!r}"
        return True, ""
    if kind == "reject":
        if got["exit"] == 0:
            return False, "accepted, but the suite expects a diagnostic"
        code = expect.get("code")
        if not isinstance(code, str) or not DIAGNOSTIC_CODE.fullmatch(code):
            return False, "reject expectation requires an E#### diagnostic code"
        if code not in DIAGNOSTIC_CODE.findall(got["stderr"]):
            return False, f"missing {expect['code']} in diagnostics"
        return True, ""
    if kind == "runtime":
        if got["exit"] == 0:
            return False, "ran, but the suite expects a runtime error"
        message = expect.get("message")
        if not isinstance(message, str) or not message.strip():
            return False, "runtime expectation requires a nonblank diagnostic message"
        if message not in got["stderr"]:
            return False, f"missing {expect['message']!r} in stderr"
        return True, ""
    raise ValueError(f"unknown kind {kind}")


def expectation(result: dict, meta: dict) -> dict:
    if result["exit"] == 0:
        return {"kind": "accept", "stdout": result["stdout"]}
    if meta.get("kind") == "runtime":
        if not isinstance(meta.get("message"), str) or not meta["message"].strip():
            raise ValueError("invalid runtime message, refresh refused")
        if meta["message"] not in result["stderr"]:
            raise ValueError("runtime diagnostic changed, refresh refused")
        return {"kind": "runtime", "message": meta["message"]}
    if "non-exhaustive match" in result["stderr"]:
        return {"kind": "runtime", "message": "non-exhaustive match"}
    code = DIAGNOSTIC_CODE.search(result["stderr"])
    if not code:
        raise ValueError("unrecognized failure, refresh refused")
    return {"kind": "reject", "code": code.group()}


def unique_fields(pairs: list[tuple[str, object]]) -> dict:
    fields = {}
    for key, value in pairs:
        if key in fields:
            raise ValueError(f"duplicate JSON field: {key!r}")
        fields[key] = value
    return fields


def save(path: Path, data: dict) -> None:
    with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as f:
        tmp = Path(f.name)
    try:
        tmp.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
        if path.exists():
            shutil.copymode(path, tmp)
        tmp.replace(path)
    finally:
        tmp.unlink(missing_ok=True)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tallow", required=True)
    ap.add_argument("--only", default="", help="run only cases whose filename contains this text")
    ap.add_argument("--features", default="", help="comma-separated engine features this binary was built with")
    ap.add_argument("--refresh", action="store_true",
                    help="rewrite expectations from the reference engine (selected planes must agree)")
    a = ap.parse_args()

    available = {f.strip() for f in a.features.split(",") if f.strip()}
    # Say which compiler the native plane will find, so a report can be tied
    # to the toolchain that produced it.
    clang = shutil.which("clang", path=_child_env()["PATH"])
    print(f"tallow: {a.tallow}\nclang:  {clang or 'not found on PATH'}\n")
    failures = 0
    skipped = 0
    ran = 0
    executions = 0
    pending = []
    for program in sorted(CASES.glob("*.tl")):
        if a.only and a.only not in program.name:
            continue
        meta_path = program.with_suffix(".json")
        try:
            if not meta_path.exists():
                if not a.refresh:
                    raise ValueError("no expectation (run --refresh)")
                meta = {}
            else:
                meta = json.loads(meta_path.read_text(), object_pairs_hook=unique_fields)
            if not isinstance(meta, dict):
                raise ValueError("expected a JSON object")
            names = [name for name, _ in PLANES]
            wanted = meta.get("planes", names)
            if (not isinstance(wanted, list) or not wanted
                    or any(name not in names for name in wanted)
                    or len(set(wanted)) != len(wanted)):
                raise ValueError(f"invalid planes: {wanted!r}")
            for field in ("requires", "requires_absent", "requires_env"):
                if field in meta and not isinstance(meta[field], str):
                    raise ValueError(f"invalid {field}")
            needed = meta.get("requires")
            absent = meta.get("requires_absent")
            env_needed = meta.get("requires_env")
            if ((needed and needed not in available) or absent in available
                    or (env_needed and not os.environ.get(env_needed))):
                print(f"SKIP     {program.name}: requirements not met")
                skipped += 1
                continue

            results = {}
            for name, args in PLANES:
                if name in wanted:
                    results[name] = run_one(a.tallow, program, args)
                    executions += 1
            ran += 1
            for name, got in results.items():
                if got["exit"] < 0:
                    raise ValueError(f"[{name}] terminated by signal {-got['exit']}")
            if a.refresh:
                first = next(iter(results.values()))
                expect = expectation(first, meta)
                for got in results.values():
                    if (got["exit"] != first["exit"] or got["stdout"] != first["stdout"]
                            or expectation(got, meta) != expect):
                        raise ValueError("planes disagree, refresh refused")
                preserved = {k: v for k, v in meta.items()
                             if k not in ("kind", "stdout", "code", "message")}
                pending.append((program, meta_path, {**preserved, **expect}))
                continue

            for name, got in results.items():
                ok, why = agrees(meta, got)
                if not ok:
                    raise ValueError(f"[{name}] {why}")
        except (ValueError, KeyError, TypeError, OSError, subprocess.TimeoutExpired) as error:
            print(f"FAIL     {program.name}: {error}")
            failures += 1

    if executions == 0 and not failures:
        print("FAIL     no executions for selected cases")
        failures += 1
    # Validate the entire selection before replacing any expectation.
    if not failures:
        for program, meta_path, data in pending:
            try:
                save(meta_path, data)
            except OSError as error:
                print(f"FAIL     {program.name}: {error}")
                failures += 1
                break
            print(f"refreshed {program.name}: {data}")
    print(f"Execution count: {executions}")
    print(f"\n{failures} failure(s), {ran} case(s) run, {skipped} skipped")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
