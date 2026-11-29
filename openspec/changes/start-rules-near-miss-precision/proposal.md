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

None. The `start-rules` requirement already says a near miss is never reported; this change only makes the real model meet it for L01 and C01. The stub-based E2E scenarios cannot see prompt quality, so the change has no delta spec (`skip_specs: true`) and the manual run is the proof.

## Impact

- `docs/smartsa.example.yaml` (rules L01 and C01).
- `openspec/changes/start-rules-near-miss-precision/manual-run.md` (new).

## Decided points

- No spec change: `skip_specs: true`, the manual run is the proof.
- Only L01 and C01 are tuned; the other rules' false reports stay out of scope.

## Release

SemVer: PATCH — better example prompts, no new feature.
Target version: 0.4.2.
