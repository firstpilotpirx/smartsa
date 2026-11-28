## Why

The acceptance bar of smartsa v1: the ten start rules work on all five languages. The user asked for an end-to-end test set per language, with sample code and our rules run on it.

## What Changes

- Invented sample code for each language (Java, Go, Rust, Python, TypeScript): for each of the ten start rules (N01, D01, L01, L05, C01, C06, U02, S01, S03, T02), one piece with a planted violation and one near miss that is not a violation. Fake names and values only.
- End-to-end tests per language: smartsa runs with `docs/smartsa.example.yaml` on the samples against a stub OpenAI-compatible server and reports each planted violation with its rule id, line and quote, and nothing on the near misses.
- The tests also prove that each rule's language set picks the right pieces: every planted piece and every near miss reaches the model with its rule, in the prompt of its own language.
- A manual run against the real local model in LM Studio on the same samples, as `AGENTS.md` § Local LLM for manual runs says (server at http://127.0.0.1:1234/v1, model id `qwen2.5-coder-14b-instruct-mlx`); its result is noted in the change, not asserted in tests.

Current stage: PoC. Target stage: PoC.
Scope: the sample code, the five end-to-end test sets, the manual run with a real model.
Acceptance bar: the five end-to-end test sets pass; the manual run reports most planted violations.
Out of scope: precision measurement on real open-source code; new rules.
Interface: none — no new output or option; the change adds tests and sample code; the example rules file needed no fix.

## Capabilities

### New Capabilities

- `start-rules`: the ten start rules and what each one reports on each of the five languages.

## Impact

- Test fixtures per language and the end-to-end tests; possible fixes to the language sets in `docs/smartsa.example.yaml`.

## Open points

- None.

## Release

SemVer: PATCH — tests and fixes to the example rules, no new feature.
Target version: 0.4.1 (main is at 0.4.0 since llm-check).
