#!/usr/bin/env python3
"""Fail when a count written in prose disagrees with the tree it describes.

DOC-1 / DOC-2 (2026-12-14): the error-code count was 176 in three places and
206 in the generated chapter, and the conformance count had seven different
values across README files. tools/check_drift.py compares the generated spec
with the engine; nothing compared hand-written prose with either. This does.

Sources of truth:
  error codes        spec/generated.json  "error_codes"
  conformance cases  conformance/cases/*.tl
  default run/skip   cases whose .json has "requires" are skipped on a default
                     binary; every other case runs

    python3 tools/check_counts.py      # exit 0 clean, 1 on any stale count
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def truth() -> dict[str, int]:
    gen = json.loads((ROOT / "spec" / "generated.json").read_text())
    cases = sorted((ROOT / "conformance" / "cases").glob("*.tl"))
    gated = sum(
        1 for c in cases
        if "requires" in json.loads(c.with_suffix(".json").read_text())
    )
    return {"codes": int(gen["error_codes"]), "cases": len(cases),
            "run": len(cases) - gated, "skipped": gated}


# (file, regex with one or two groups, which truth key(s) the groups must equal)
CHECKS = [
    ("README.md", r"error%20catalogue-(\d+)%20codes", ("codes",)),
    ("README.md", r"error catalogue (\d+) codes", ("codes",)),
    ("README.md", r"\*\*(\d+) distinct `E…` codes\*\*", ("codes",)),
    ("README.md", r"conformance-(\d+)%20cases", ("cases",)),
    ("README.md", r"!\[conformance (\d+) cases\]", ("cases",)),
    ("README.md", r"cases/ \((\d+) programs", ("cases",)),
    ("README.md", r"(\d+) case\(s\) run, (\d+) skipped", ("run", "skipped")),
    ("spec/README.md", r"the (\d+)-code catalogue", ("codes",)),
    ("spec/05-errors.md", r"\((\d+) codes\)", ("codes",)),
    ("conformance/README.md", r"(\d+) case\(s\) run, (\d+) skipped", ("run", "skipped")),
]


def main() -> int:
    t = truth()
    bad = 0
    seen = 0
    for rel, pat, keys in CHECKS:
        text = (ROOT / rel).read_text(encoding="utf-8")
        for m in re.finditer(pat, text):
            seen += 1
            line = text.count("\n", 0, m.start()) + 1
            for g, key in enumerate(keys, 1):
                if int(m.group(g)) != t[key]:
                    print(f"STALE {rel}:{line}: says {m.group(g)} {key}, the tree has {t[key]}")
                    bad += 1
    print(f"counts: {t['codes']} error codes, {t['cases']} cases "
          f"({t['run']} run, {t['skipped']} skipped on a default binary); "
          f"{seen} written count(s) checked, {bad} stale")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
