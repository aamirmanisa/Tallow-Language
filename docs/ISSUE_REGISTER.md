# Issue register

[Phase evidence](PROGRESS.md) · Reviewed 2026-12-26

## Open

No remaining items from the initial Python runner register. Cross-runner equivalence is tracked in [TS-02](https://github.com/aamirmanisa/tallowsphere/blob/main/docs/ISSUE_REGISTER.md).

## Resolved

- TL-01 · P0 · Empty modes and unmatched filters returned success. Require nonzero executions.
- TL-02 · P0 · Refresh dropped mode selection. Round-trip metadata and preserve files on disagreement.
- TL-03 · P1 · Missing JSON raised a traceback. Continue with subsequent cases.

[PR #10](https://github.com/aamirmanisa/Tallow-Language/pull/10) and the [runner tests](../conformance/test_runner.rs) cover invalid selections, zero executions, metadata preservation, late validation failure and malformed inputs. TL-01 through TL-03 are covered by the Rust runner. Cross-runner parity remains open in Tallowsphere.
