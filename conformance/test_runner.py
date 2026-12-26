"""Regression tests for run.py, independent of a Tallow installation."""
import contextlib
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("runner", Path(__file__).with_name("run.py"))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
OK = dict(exit=0, stdout="ok", stderr="")


class RunnerTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.meta = self.root / "a.json"
        self.meta.with_suffix(".tl").touch()
        self.write()

    def write(self, **fields):
        self.meta.write_text(json.dumps(dict(kind="accept", stdout="ok", **fields)))

    def invoke(self, *args, outcomes=None):
        output = io.StringIO()
        with patch.object(runner, "CASES", self.root), \
             patch.object(sys, "argv", ["run.py", "--tallow", "stub", *args]), \
             patch.object(runner, "run_one", return_value=OK, side_effect=outcomes) as run, \
             contextlib.redirect_stdout(output):
            result = runner.main()
        self.assertEqual(run.call_count, self.calls)
        return result

    calls = 2

    def test_duplicate_metadata_keys_fail_before_execution(self):
        self.calls = 0
        for args in ((), ("--refresh",)):
            for fields in ('"planes":["native"],"planes":["interpret"]',
                           '"kind":"reject","kind":"accept","stdout":"ok"'):
                with self.subTest(args=args, fields=fields):
                    raw = "{" + fields + "}"
                    self.meta.write_text(raw)
                    self.assertEqual(self.invoke(*args), 1)
                    self.assertEqual(self.meta.read_text(), raw)

    def test_default(self):
        self.assertEqual(self.invoke(), 0)

    def test_invalid_modes(self):
        self.calls = 0
        for modes in ([], ["other"], ["native", "bad"], ["native", "native"], "native", None):
            with self.subTest(modes=modes):
                self.write(planes=modes)
                self.assertEqual(self.invoke(), 1)

    def test_empty_filter(self):
        self.calls = 0
        self.assertEqual(self.invoke("--only", "absent"), 1)

    def test_all_skipped(self):
        self.calls = 0
        self.write(requires="missing")
        self.assertEqual(self.invoke(), 1)

    def test_round_trip(self):
        self.calls = 1
        for mode in ("interpret", "native"):
            self.write(planes=[mode], requires="extra", requires_absent="other", note="keep")
            before = json.loads(self.meta.read_text())
            self.assertEqual(self.invoke("--refresh", "--features", "extra"), 0)
            self.assertEqual(json.loads(self.meta.read_text()), before)

    def test_missing(self):
        self.calls = 0
        self.meta.unlink()
        self.assertEqual(self.invoke(), 1)

    def test_new_case(self):
        self.meta.unlink()
        self.assertEqual(self.invoke("--refresh"), 0)
        self.assertEqual(json.loads(self.meta.read_text())["stdout"], "ok")

    def test_invalid_json_continues(self):
        self.meta.write_text("{")
        (self.root / "b.tl").touch()
        (self.root / "b.json").write_text('{"kind":"accept","stdout":"ok"}')
        self.assertEqual(self.invoke(), 1)

    def test_different_codes(self):
        before = self.meta.read_bytes()
        errors = [dict(exit=1, stdout="", stderr=c) for c in ("E0001", "E0002")]
        self.assertEqual(self.invoke("--refresh", outcomes=errors), 1)
        self.assertEqual(self.meta.read_bytes(), before)

    def test_timeout(self):
        self.calls = 1
        self.assertEqual(self.invoke(outcomes=subprocess.TimeoutExpired("stub", 120)), 1)

    def test_signal(self):
        self.meta.write_text('{"kind":"reject"}')
        self.assertEqual(self.invoke(outcomes=[dict(OK, exit=-9)] * 2), 1)

    def test_runtime_message(self):
        meta = dict(kind="runtime", message="expected failure", note="preserve")
        self.meta.write_text(json.dumps(meta))
        error = dict(exit=1, stdout="", stderr=meta["message"])
        self.assertEqual(self.invoke("--refresh", outcomes=[error] * 2), 0)
        self.assertEqual(json.loads(self.meta.read_text()), meta)

    def test_unrecognized_error(self):
        error = dict(exit=1, stdout="", stderr="tool unavailable")
        before = self.meta.read_bytes()
        self.assertEqual(self.invoke("--refresh", outcomes=[error] * 2), 1)
        self.assertEqual(self.meta.read_bytes(), before)

    def test_divergent_output(self):
        before = self.meta.read_bytes()
        self.assertEqual(self.invoke("--refresh", outcomes=[OK, dict(OK, stdout="x")]), 1)
        self.assertEqual(self.meta.read_bytes(), before)

    def test_failed_replace(self):
        before = self.meta.read_bytes()
        with patch.object(Path, "replace", side_effect=OSError("replace failed")):
            self.assertEqual(self.invoke("--refresh"), 1)
        self.assertEqual(self.meta.read_bytes(), before)
        self.assertEqual(len(list(self.root.iterdir())), 2)

    def test_failure_requires_diagnostic_evidence(self):
        unrelated = dict(exit=1, stdout="", stderr="compiler unavailable")
        for kind, key in (("reject", "code"), ("runtime", "message")):
            for value in (None, "", "  "):
                with self.subTest(kind=kind, value=value):
                    meta = {"kind": kind}
                    if value is not None:
                        meta[key] = value
                    self.meta.write_text(json.dumps(meta))
                    self.assertEqual(self.invoke(outcomes=[unrelated] * 2), 1)

    def test_diagnostic_code_boundaries(self):
        self.meta.write_text('{"kind":"reject","code":"E0117"}')
        good = dict(exit=1, stdout="", stderr="error[E0117]: type mismatch")
        self.assertEqual(self.invoke(outcomes=[good] * 2), 0)
        for wrong in ("E01170", "OTHER_E0117", "E0117a"):
            with self.subTest(wrong=wrong):
                self.assertEqual(self.invoke(outcomes=[good, dict(good, stderr=wrong)]), 1)

    def test_refresh_cannot_reclassify_invalid_runtime_metadata(self):
        error = dict(exit=1, stdout="", stderr="error[E0117]: type mismatch")
        for fields in ({}, {"message": ""}, {"message": None}, {"message": False}):
            with self.subTest(fields=fields):
                self.meta.write_text(json.dumps({"kind": "runtime", **fields}))
                before = self.meta.read_bytes()
                self.assertEqual(self.invoke("--refresh", outcomes=[error] * 2), 1)
                self.assertEqual(self.meta.read_bytes(), before)

    def test_refresh_refuses_blank_runtime_message(self):
        self.meta.write_text('{"kind":"runtime","message":"  "}')
        before = self.meta.read_bytes()
        error = dict(exit=1, stdout="", stderr="compiler  unavailable")
        self.assertEqual(self.invoke("--refresh", outcomes=[error] * 2), 1)
        self.assertEqual(self.meta.read_bytes(), before)

    def test_late_validation_failure_preserves_earlier_expectations(self):
        before = self.meta.read_bytes()
        (self.root / "b.tl").touch()
        (self.root / "b.json").write_text("{")
        changed = dict(OK, stdout="changed")
        self.assertEqual(self.invoke("--refresh", outcomes=[changed] * 2), 1)
        self.assertEqual(self.meta.read_bytes(), before)

    def test_successful_batch_refresh_keeps_each_case_output(self):
        self.calls = 4
        second = self.root / "b.json"
        second.with_suffix(".tl").touch()
        outputs = [dict(OK, stdout=value) for value in ("one", "one", "two", "two")]
        self.assertEqual(self.invoke("--refresh", outcomes=outputs), 0)
        for path, value in ((self.meta, "one"), (second, "two")):
            self.assertEqual(json.loads(path.read_text()), {"kind": "accept", "stdout": value})
