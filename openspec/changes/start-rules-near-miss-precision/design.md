# Design

## Context

The manual run of `five-language-e2e` (real model `qwen2.5-coder-14b-instruct-mlx`) reported 15 of 50 near misses. L01 and C01 report their near miss in all five languages:

- L01 `withdrawUnits` and peers: `if (units > shelf.units()) throw "units must not exceed the units on the shelf"`. The message states a negative requirement ("must not exceed"); the guard fires exactly when it is broken. The rule's only `ok` example is a positive requirement ("must be positive"), so the model has no anchor for "must not".
- C01 `refillShelf` and peers: `moveUnits(reserve, target, units)` against `moveUnits(Shelf source, Shelf target, int units)`. The argument `reserve` is not named like `source`, but means the source; `target` matches. The rule's `ok` example and `not_violation` items do not cover an argument whose name differs from the parameter but fits its meaning.

The rules live only in `docs/smartsa.example.yaml`; the E2E start-rules scenarios and the config-loader tests read that file, so its shape must stay valid. The stub model in the E2E tests answers when the prompt body contains both the rule id and a sample piece's name, so a new example must never contain a name or code from the E2E sample sets: it would make the stub report a near miss, and the manual run would measure a memorised answer.

## Goals / Non-Goals

**Goals:**
- L01 and C01 report none of their five near misses with the real model, and still find their five planted violations.

**Non-Goals:**
- Other rules' false reports (L05, C06, S01, S03).
- Precision on real open-source code.
- Any code change in smartsa.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| How to fix L01 | ask the model to first restate the message as a requirement, then check that the condition is true exactly when that requirement is broken; add `not_violation` items for negative requirements ("must not exceed", "cannot be empty") whose guard checks the opposite; add a second `ok` example with a "must not exceed" message, in each language set | the near miss is a negative requirement, the one shape the prompt does not show | a new rule option or code change (out of scope); raising `votes` (slower, hides the cause) |
| How to fix C01 | ask the model to pair each argument with the parameter at its position and report only when an argument clearly means a different parameter of the same signature; add `not_violation` items: an argument whose name differs from the parameter but fits its meaning (a reserve passed as source), and the case where only one argument's name can be matched; add a second `ok` example with such a call, in each language set | the near miss passes a correct but differently named argument | turning C01 off; adding real callee signatures (`callee_signatures` is not built) |
| How to check | a manual run with the real model on the five sample sets, as `five-language-e2e` did, recorded in `manual-run.md` with the same count table plus L01 and C01 rows | the stub E2E tests cannot see prompt quality | an automated test against a real model (tests never call a real model) |
| How many prompt rounds | at most 3 rounds of edit → run; if the bar still fails, record the best round and what remains in `manual-run.md` | bounds the time of a PoC tuning task | unbounded tuning |
| Spec change | none (`skip_specs: true`) | the `start-rules` requirement already says a near miss is never reported | a manual-only requirement no test can hold |

### Test levels

No delta spec. The existing E2E scenarios of `start-rules` (both requirements) keep passing at E2E level; the real-model behavior is checked by the manual run.

### Peers

`piece-context` also edits `docs/smartsa.example.yaml`, but only the `prompt_template`; this change edits only the L01 and C01 rule entries. `rule-sets` splits the example file into a settings example and rule files. No dependency on either: the one merged second resolves the text conflict and keeps the new L01 and C01 entries.

## Risks / Trade-offs

- A sharper "not a violation" pull may make the model miss planted L01 or C01 pieces → the manual run counts planted pieces too; the bar requires them still found.
- A 14B model is noisy between runs → each round runs all five languages; the result is one run, stated as such.
- Longer prompts make each call slower → accepted; the run time is recorded.
