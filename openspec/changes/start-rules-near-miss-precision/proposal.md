## Why

With the real local model (`qwen2.5-coder-14b-instruct-mlx` in LM Studio), the five-language start-rules samples gave 15 of 50 near misses as false findings (manual run of five-language-e2e: `openspec/changes/archive/2026-11-28-five-language-e2e/manual-run.md`). Two rules cause most of them, in all five languages: L01 (error message contradicts the condition) reports a correct guard (`withdrawUnits` and its peers), and C01 (swapped arguments) reports arguments in the right order (`refillShelf` and its peers).

## What Changes

- Sharper L01 and C01 prompts and examples in `docs/smartsa.example.yaml`, so the model stops reporting correct guards and correctly ordered arguments.
- A new manual run with the real local model on the five sample sets in `smartsa/e2e/tests/fixtures/start-rules/`, its result recorded in the change.

Current stage: PoC. Target stage: PoC.
Scope: the L01 and C01 prompt texts and examples in the example settings file, and the manual run.
Acceptance bar: in the manual run, the L01 and C01 near misses are no longer reported and the planted violations are still found; the E2E start-rules scenarios still pass.
Out of scope: the other eight start rules; precision on real open-source code; new rules.
Interface: none.

## Capabilities

### Modified Capabilities

- `start-rules`: L01 and C01 report no near miss with the real model (manual check only; the E2E scenarios stay as they are).

## Impact

- `docs/smartsa.example.yaml` (rules L01 and C01).
- `openspec/changes/start-rules-near-miss-precision/manual-run.md` (new).

## Open points

- Whether the spec needs a changed requirement at all, since the stub-based E2E tests cannot see the prompt quality; proposed: no spec change, `skip_specs: true`, and the manual run as the proof.
- Whether to also tune the other rules with false reports in the same run (27 "other" findings on planted pieces); proposed: no, only L01 and C01.

## Release

SemVer: PATCH — better example prompts, no new feature.
Target version: 0.4.2.
