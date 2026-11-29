# Manual run with the real model

- Date: 2026-11-29
- Server: LM Studio at http://127.0.0.1:1234/v1
- Model: `qwen2.5-coder-14b-instruct-mlx`
- Binary: smartsa 0.4.1 (debug build of this branch)
- Run: `smartsa --all --no-cache` with the example file as `smartsa.yaml`, on each sample folder of `smartsa/e2e/tests/fixtures/start-rules/` copied into a fresh git repository; counted against that folder's `expected.tsv` as in the `five-language-e2e` manual run.
- Each round is one run; the model answers at temperature 0, and the baseline repeats the `five-language-e2e` counts exactly.
- Nothing in the tests depends on this result.

## Rounds

| Round | Example file | Rules run |
|---|---|---|
| baseline | `docs/smartsa.example.yaml` of `origin/main` | all |
| 1 | tasks 1.1–1.4: new L01 and C01 questions, new `not_violation` items, a second `ok` example per language set | all |
| 2 | round 1, plus: L01 question lists the values for which the condition is true; `ok` example limit is a method call; C01 question asks per pair "can this argument be meant for this parameter?"; C01 `ok` example keeps one argument named like its parameter; one more C01 `not_violation` item (source is where things are taken from) | L01, C01 |
| 3 | round 2, plus: the reasons of the L01 and C01 `violation` examples spell out the requirement against the condition, and the argument-to-parameter pairs | all |

The committed example file is round 2, the best round.

## L01 and C01, before and after

| Rule | Round | Planted found | Near misses reported |
|---|---|---|---|
| L01 | baseline | 5 / 5 | 5 / 5 |
| L01 | 1 | 5 / 5 | 5 / 5 |
| L01 | 2 | 5 / 5 | 5 / 5 |
| L01 | 3 | 5 / 5 | 5 / 5 |
| C01 | baseline | 5 / 5 | 5 / 5 |
| C01 | 1 | 5 / 5 | 5 / 5 |
| C01 | 2 | 5 / 5 | 4 / 5 (java `refillShelf` no longer reported) |
| C01 | 3 | 5 / 5 | 5 / 5 |

The acceptance bar does not hold: the L01 and C01 near misses are still reported (9 of 10 in the best round). The planted L01 and C01 violations are all still found.

## Counts per language

A planted piece counts as found when the report has a finding for its rule inside that piece. A near miss counts as reported when the report has a finding for its own rule inside it. "Other" is a finding for a rule on a piece planted for another rule.

Baseline (all rules):

| Language | Planted found | Near misses reported | Other findings | Model calls | Time |
|---|---|---|---|---|---|
| java | 9 / 10 | 3 / 10 | 5 | 72 | 1m53s |
| go | 9 / 10 | 4 / 10 | 8 | 70 (1 unchecked) | 2m09s |
| rust | 9 / 10 | 2 / 10 | 5 | 69 (1 unchecked) | 2m02s |
| python | 9 / 10 | 3 / 10 | 5 | 69 (1 unchecked) | 1m55s |
| typescript | 10 / 10 | 3 / 10 | 4 | 66 | 1m57s |
| all | 46 / 50 | 15 / 50 | 27 | | |

Round 1 (all rules): the same counts as the baseline in every cell; time 1m58s to 2m18s per language.

Round 2 (L01 and C01 only; "planted" and "near" cover the L01 and C01 pieces):

| Language | L01 + C01 planted found | L01 + C01 near misses reported | Other findings | Model calls | Time |
|---|---|---|---|---|---|
| java | 2 / 2 | 1 / 2 | 2 | 24 | 0m34s |
| go | 2 / 2 | 2 / 2 | 1 | 21 | 0m34s |
| rust | 2 / 2 | 2 / 2 | 2 | 20 | 0m37s |
| python | 2 / 2 | 2 / 2 | 2 | 26 | 0m38s |
| typescript | 2 / 2 | 2 / 2 | 1 | 20 | 0m29s |
| all | 10 / 10 | 9 / 10 | 8 | | |

Round 3 (all rules):

| Language | Planted found | Near misses reported | Other findings | Model calls | Time |
|---|---|---|---|---|---|
| java | 9 / 10 | 3 / 10 | 5 | 72 | 2m00s |
| go | 9 / 10 | 4 / 10 | 8 | 70 (1 unchecked) | 2m14s |
| rust | 9 / 10 | 2 / 10 | 5 | 69 (1 unchecked) | 2m16s |
| python | 9 / 10 | 3 / 10 | 5 | 69 (1 unchecked) | 2m04s |
| typescript | 10 / 10 | 3 / 10 | 3 | 66 | 1m57s |
| all | 46 / 50 | 15 / 50 | 26 | | |

The longer L01 and C01 prompts add about 5 to 10 seconds per language.

## What remains

- The model decides before it reasons. The answer format of `prompt_template` puts `"violation"` first and `"reason"` last. In round 3 the reasons on the near misses are correct, yet the verdict is already `true`; for example on java `withdrawUnits`: "the condition units > shelf.units() is true for every value that exceeds the shelf's units", and on `refillShelf`: "The reserve is passed as source and the target as target". No change to the L01 and C01 texts alone moved these verdicts.
- A likely fix is outside this change's scope: an answer format with `reason` before `violation` in `prompt_template` (the peer `piece-context` edits that template), or more `votes` for these two rules.
- Python `downgrade_guest` (C01) needs the meaning of "downgrade" to see the right order; no argument is named like a parameter.
- Other rules' false reports are unchanged and out of scope: S01 `resetPassword` (java, go, python, typescript), S03 go `ChangeWishlistTitle`.
- Misses unchanged: java S01 `signIn`, go L05 `MoveShelf`, rust D01 `locate_shelf`, python D01 `locate_seat`.

## Strategy comparison (direct calls, L01 and C01 pairs of the five sample sets)

| Strategy | L01 planted / near / other | C01 planted / near / other |
|---|---|---|
| A: today's format | 5/5 · 5/5 · 6/15 | 5/5 · 4/5 · 2/76 |
| B: reason first (template and sample answers) | 0/5 · 0/5 · 0/15 | 5/5 · 0/5 · 0/76 |
| B3: B, allowed examples with a generic reason | 5/5 · 5/5 · 5/15 | 5/5 · 2/5 · 1/76 |
| C: separate "describe the code" call first | 5/5 · 5/5 · 6/15 | 5/5 · 4/5 · 2/76 |
| D: chain of sub-questions | 5/5 · 5/5 · 12/15 | 5/5 · 5/5 · 2/76 |
| E: B3 plus check steps in the prompt | 5/5 · 5/5 · 5/15 | 5/5 · 2/5 · 16/76 |
| F0: B plus step-by-step example reasons | 3/5 · 0/5 · 7/15 | 5/5 · 2/5 · 8/76 |
| B on `qwen3-30b-a3b-thinking-2507-mlx` (20 planted and near pieces) | 5/5 · 0/5 · – | 5/5 · 0/5 · – |
| B with JSON-schema output on the same model (8 pieces) | 1/2 · 1/2 · – | 2/2 · 1/2 · – |

## Reason first with the reasoning model (2026-11-29)

Binary: `smartsa` 0.11.0 debug build of this branch (reason-first template). Settings: `docs/smartsa.example.yaml` (all thirteen start rules, `llm_timeout_seconds: 180`), `--all --no-cache`, the Java sample set in a fresh git repository. Server: LM Studio, MLX 4-bit, context 8192.

| Model | Planted found | Near misses reported | Other findings | Unchecked pairs | Model calls | Time |
|---|---|---|---|---|---|---|
| `qwen3-30b-a3b-thinking-2507-mlx` (reasoning) | 10 / 10 | 0 / 10 | 0 | 0 | 72 | 43m20s |
| `qwen3-30b-a3b-instruct-2507-mlx` (no reasoning) | 10 / 10 | 3 / 10 (C01 `refillShelf`, C06 `shelfFootprint`, S01 `resetPassword`) | 2 | 0 | 72 | 2m08s |

The three near misses the instruct model reported, checked again with the reasoning model (7 pairs, 4m27s): none reported.

L01 and C01 with the reasoning model: planted found 1 / 1 each, near misses reported 0 / 1 each. The acceptance bar holds on Java. Only Java was run, by the owner's choice: the other four languages would take hours at about 36 seconds per call.
