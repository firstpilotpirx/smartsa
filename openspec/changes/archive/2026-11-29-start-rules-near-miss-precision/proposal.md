## Why

With the real local model (`qwen2.5-coder-14b-instruct-mlx` in LM Studio), the five-language start-rules samples gave 15 of 50 near misses as false findings (manual run of five-language-e2e: `openspec/changes/archive/2026-11-28-five-language-e2e/manual-run.md`). Two rules cause most of them, in all five languages: L01 (error message contradicts the condition) reports a correct guard (`withdrawUnits` and its peers), and C01 (swapped arguments) reports arguments in the right order (`refillShelf` and its peers).

Three rounds of sharper L01 and C01 prompts alone did not move these verdicts (`manual-run.md`). Direct calls to the model with nine prompt strategies showed why and what helps: the model sets `"violation"` before it writes its reason, so a correct reason comes too late. Asking for the reason first fixed C01 on the 14B model (0 of 5 near misses, 0 of 76 other pieces); a reasoning model (`qwen3-30b-a3b-thinking-2507-mlx`) with the reason first answered all 20 L01 and C01 samples right.

## What Changes

- The sharper L01 and C01 prompts and a second `ok` example per language set (rule files `L01.yaml` and `C01.yaml`).
- The answer format asks for the reason first: the built-in prompt templates (single piece, change piece and pair) list `reason` before `violation` and asks the model to set the verdict from its reason; each example's sample answer gives its reason before the verdict.
- The example settings file sets `llm_timeout_seconds: 180`, since a reasoning model thinks about a minute per call.
- The project instructions name `qwen3-30b-a3b-thinking-2507-mlx` as the model for manual runs.
- The default local model becomes a reasoning model of about 30B parameters (Qwen3-30B-A3B-Thinking-2507): the example settings file names it, and the design doc and rule catalog drop the 7–14B target.
- The design doc shows the new answer order.
- A manual run with the reasoning model on the L01 and C01 samples, recorded in `manual-run.md`, beside the strategy comparison.

Current stage: PoC. Target stage: PoC.
Scope: the answer format (built-in template and sample answers), the L01 and C01 rule texts, the example model and timeout, the manual-run model in the project instructions, the model size and answer format in the design doc and rule catalog, and the manual run.
Acceptance bar: in the manual run with the reasoning model, the L01 and C01 near misses are not reported and the planted L01 and C01 violations are found; every automated test passes.
Out of scope: tuning the other eleven start rules; structured output (JSON schema), which turned the model's reasoning off and lost accuracy in a test; voting; precision on real open-source code; new rules.
Interface: none.

## Capabilities

### Modified Capabilities

- `rule-check`: each example's sample answer gives its reason before the verdict.
- `settings`: the built-in prompt template asks for the reason first.

## Impact

- `smartsa/smartsa/components/config-loader/rules/prompt_template.txt`, `change_prompt_template.txt`, `pair_prompt_template.txt`, `L01.yaml`, `C01.yaml`.
- `smartsa/smartsa/components/rule-checker/src/core/application/prompt_builder.rs` and the tests that hold sample answers.
- `docs/smartsa.example.yaml` (`model`, `llm_timeout_seconds`).
- `docs/smartsa-spec.md` (§ 1 model size, § 4 answer format) and `docs/rule-catalog.md` (level A).
- `AGENTS.md` / `CLAUDE.md` (§ Local LLM for manual runs).
- `openspec/changes/start-rules-near-miss-precision/manual-run.md`.

## Decided points

- Strategy set, from the direct-call comparison: reason first (kept), a reasoning model (kept), sharper L01 and C01 texts (kept); a separate "describe the code" call, a chain of sub-questions, check steps in the prompt, step-by-step example reasons and structured output (all dropped: no gain, lost planted findings, or much slower).
- Only L01 and C01 texts are tuned; the answer-format change reaches every rule.
- The owner chose the reasoning model on 2026-11-29, after the direct-call comparison: «Думаю с размышлением нужно не зря все умные модели размышляют так что оставь тока с размышлением и версию 3» (keep only the reasoning model, Qwen 3), and «будем использовать текущую умную модель». This replaces the 7–14B default of `lint-cli-poc` (its proposal line 10), `docs/smartsa-spec.md` line 17 ("about 7–14B parameters") and the level A meaning in `docs/rule-catalog.md` ("a local 7–14B model"). With the reason-first template, the 14B model misses the planted L01 violations; it stays usable only for comparison.

## Release

SemVer: MINOR — the prompt asks for a new answer order, which changes what every rule's model call returns first.
Target version: 0.14.0.
