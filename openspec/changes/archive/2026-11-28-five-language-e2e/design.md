# Design

## Context

See proposal.md § Why. The full run exists since llm-check: `smartsa --all` cuts every method of every tracked file, pairs it with the rules whose language set fits, asks the model and prints the text report. The E2E workspace `smartsa/e2e/` already has a stub OpenAI-compatible server (`tests/steps/stub_llm.rs`) that answers by prompt substring and logs every request. The example settings file `docs/smartsa.example.yaml` holds the ten start rules, all at method scope, with one language set per language group and path, name and body filters.

## Goals / Non-Goals

**Goals:**
- One sample folder per language, each with a planted violation and a near miss for each start rule, laid out so the rules' path filters fit.
- E2E scenarios that run the real binary with the real example settings file on those folders.
- Fix the example settings file wherever a language set does not select its own samples.

**Non-Goals:**
- Proving the model's judgment in automated tests: the stub decides the answer; the manual run with the real model is the check of judgment.
- Changing any production code: a gap the tests find is fixed in `docs/smartsa.example.yaml`, or, if it is a code bug, as related work in this change with its own Red test.

## Decisions

### D1. Sample folders mirror real projects

`smartsa/e2e/tests/fixtures/start-rules/<language>/` holds source files at paths the filters expect: `src/main/java/.../*Controller.java` and `src/test/java/.../*Test.java` for Java, `*_handler.go` and `*_test.go` for Go, and so on. Each start rule gets one planted method and one near-miss method; every piece has a unique name, and no piece's code holds another piece's name. Every piece is at least as long as its rule's `lines` minimum (3, and 4 for C06). Names and values are invented.

Rejected: one file per rule with both pieces — path-filtered rules (S03, T02) need their own paths anyway, and real layouts test the path globs.

### D2. A manifest beside the samples

Each language folder holds `expected.tsv`, one row per piece: kind (`planted` or `near`), rule id, file, piece name, and for a planted row the expected line and the quote. The steps read it to script the stub and to build the expected report.

Rejected: expectations in the `.feature` file — 20 rows per language make the scenario unreadable; one Scenario Outline row per language stays short.

### D3. The stub answers per rule and piece

The stub gains an answer keyed by several substrings that must all appear in the prompt: `RULE: <rule name>` and the piece name. For a planted row it answers, in a ```json fence like the local model, `{"violation": true, "line": 1, "quote": "<quote>", "reason": "..."}`; the quote check moves the finding to the quote's line. T02 needs no quote: its planted row expects the piece's first line, the line the answer names. Every other pair gets the default `{"violation": false}`.

Rejected: matching on the piece name alone — C06 and C01 fit almost every method, so a planted N01 piece would also be reported under C06.

### D4. The run

The steps copy the language folder into the scenario's temp directory, add the example settings file as `smartsa.yaml`, `git init` and commit everything, then run `smartsa --all --no-cache` with `SMARTSA_LLM_URL` set to the stub and `SMARTSA_MODEL` set to a model the stub lists. The settings file is read from the repository at `docs/smartsa.example.yaml`, never copied into the fixtures, so the test always checks the file users get.

### D5. Assertions

- Report: parse every finding (file line, then `line:column [severity] <id> <name>`, then the quote) into (file, line, rule id, quote); the set must equal the manifest's planted rows; the run exits with code 1.
- Selection: for every manifest row, some chat request holds `RULE: <rule name>`, `CODE TO CHECK (<language>)` and the piece name. The rule id → name table lives in the steps (ten constants).

### D6. Gherkin

One file `smartsa/e2e/tests/features/start_rules.feature`, tags `@start_rules @e2e`, one `Rule:` per requirement, each a `Scenario Outline` with one Examples row per language (java, go, rust, python, typescript).

### D7. Manual run

After the automated groups, the agent runs `smartsa --all` with `SMARTSA_LLM_URL=http://127.0.0.1:1234/v1 SMARTSA_MODEL=qwen2.5-coder-14b-instruct-mlx` on each language folder (copied into a temp git repo) and writes the per-language counts — planted found, near misses reported — into `openspec/changes/five-language-e2e/manual-run.md`. If the server does not answer, the agent asks the user to start it. Nothing in the tests depends on this result.

### Test level per scenario

| Requirement | Scenario | Level |
|---|---|---|
| Planted violations are reported in each language | Each language's samples are reported | E2E (Scenario Outline, 5 rows) |
| Each rule reaches its pieces | Each language's samples reach the model with their rules | E2E (Scenario Outline, 5 rows) |

## Risks / Trade-offs

- [The stub hides bad judgment] → the manual run with the real model checks judgment; its result is recorded, not asserted.
- [A filter regex misses a natural sample] → that is the gap this change looks for; fix the language set in the example file and state it in the task.
- [S03 asks 3 votes] → the stub gives the same answer to each vote, so the majority holds.
- [Many pairs make the E2E slow] → about 20 pieces × up to 10 rules per language against a local stub; well under a second of model time per scenario.

## Release

PATCH, 0.4.0 → 0.4.1, bumped in the last task group.
