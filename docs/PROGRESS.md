# Tallow-Language progress

Reviewed 2026-12-26 · [Roadmap](ROADMAP.md) · [Issue register](ISSUE_REGISTER.md)

## Phases 00–03

- **00 · Baseline remains open.** Preserve the [original snapshot](phases/PHASE-00.md). Current counts supersede the historical snapshot. Performance measurements and full ecosystem validation remain open.
- **01 · Test runners.** [PR #10](https://github.com/aamirmanisa/Tallow-Language/pull/10) and the [runner tests](../conformance/test_runner.py) cover invalid selections, zero executions, metadata preservation, late validation failure and malformed inputs. TL-01 through TL-03 are resolved for Python. Cross-runner parity remains open in Tallowsphere.
- **02 · Repository synchronization complete for this revision.** [tallowsphere d00faf3](https://github.com/aamirmanisa/tallowsphere/commit/d00faf323f32616e7f6484cfe4a1d8b0aa22b8de), [Tallow-Language a8c23b0](https://github.com/aamirmanisa/Tallow-Language/commit/a8c23b012db4f83e33f6ad8fdee38b02ba144624), [Tallow-Copy 53750c4](https://github.com/aamirmanisa/Tallow-Copy/commit/53750c4ee8c91a2556f0fb3ea4addcec50b0c921). Both consumers pin engine source 1.8.0 at d00faf3.
- **03 · Specification.** [Language CI](https://github.com/aamirmanisa/Tallow-Language/actions/runs/51997224142) verified reproducible generation and agreement with engine main. This covers generated content. Manual specification review remains open.

## Verification

[PR #11](https://github.com/aamirmanisa/Tallow-Language/pull/11) passed at [616992b](https://github.com/aamirmanisa/Tallow-Language/commit/616992b8d2b7dfc7affe968aebc5e1fad9363cd0) and merged as [a8c23b0](https://github.com/aamirmanisa/Tallow-Language/commit/a8c23b012db4f83e33f6ad8fdee38b02ba144624).

- [Conformance runner regressions](https://github.com/aamirmanisa/Tallow-Language/actions/runs/51997224153) — 1 passed, zero skipped jobs
- [Spec freshness and conformance](https://github.com/aamirmanisa/Tallow-Language/actions/runs/51997224142) — 4 passed, zero skipped jobs

The [generated specification](../spec/generated.json) records 93 modules and 1,249 functions. Regeneration and content comparison passed.

| Configuration | Cases run | Executions | Failures | Cases skipped by feature requirements |
| --- | ---: | ---: | ---: | --- |
| [Default](https://github.com/aamirmanisa/Tallow-Language/actions/runs/51997224142/job/160768822263) | 44 | 88 | 0 | 25-zk-range-proof, 26-fhe-addition |
| [ZK and FHE](https://github.com/aamirmanisa/Tallow-Language/actions/runs/51997224142/job/160768821913) | 45 | 88 | 0 | 24-crypto-feature-gate |

The two configurations overlap. Execution counts include multiple execution modes.

## Next verification

Share the Python regression fixtures with the Rust runner. Include a longer diagnostic token and a second invalid case after a valid refresh.
