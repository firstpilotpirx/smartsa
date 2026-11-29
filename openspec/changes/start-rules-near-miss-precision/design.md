# Design

## Context

The manual run of `five-language-e2e` (real model `qwen2.5-coder-14b-instruct-mlx`) reported 15 of 50 near misses; L01 and C01 report their near miss in all five languages. Three rounds of sharper L01 and C01 texts (task groups 1 and 2, `manual-run.md`) left L01 at 5 of 5 near misses reported and C01 at 4 of 5.

The answers showed the cause: the answer format puts `"violation"` first, so the model decides before it reasons; its reasons were often right while the verdict was already `true`. A direct-call harness (scratch script, not in the repo) then sent the real prompts for the 111 L01 and C01 pairs of the five sample sets to the model under nine strategies:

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

On the 14B model, B leaves L01 answering a bare `{"violation": false}` for every piece; the reasoning model reasons in a separate channel (LM Studio returns it apart from the content) and gets every piece right. It takes about 68 seconds per call. One of its 20 answers had a broken quote escape (an unreadable answer: the pair stays unchecked, it is not a false finding).

## Goals / Non-Goals

**Goals:**
- Ask for the reason before the verdict, in the built-in template and in every sample answer.
- Keep the sharper L01 and C01 texts.
- Make a reasoning model usable: a timeout that fits it, and the project's manual-run model.

**Non-Goals:**
- Other rules' texts; votes; structured output; a retry of unreadable answers.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Answer order | built-in template shows `{"reason": "...", "violation": true\|false, "line": number, "quote": "..."}`; its requirements line says "reason: write it first, one or two short sentences checking the code against the rule; then set violation from it" | strategy B: the only change that fixed C01 on the 14B model, and the base of the 20-of-20 result on the reasoning model | verdict first (today); a `"thinking"` field (one more key to parse, no gain shown) |
| Sample answers | violation: `{"reason": …, "violation": true, "line": …, "quote": …}`; allowed: `{"violation": false}` as today | B used exactly this; a generic reason on allowed examples (B3) made L01 worse | reasons on allowed examples (B2, B3) |
| Reading the answer | unchanged: JSON keys in any order are read | the answer reader already takes a JSON object by keys | |
| Model for manual runs | `qwen3-30b-a3b-thinking-2507-mlx` (LM Studio, MLX 4-bit, loaded with a context of at least 16384) in the project instructions; the 14B model stays for comparison | 20 of 20 right against 11 of 20 | Qwen3-32B (about 4 times slower); a 70B model (slower still, memory tight) |
| Default model | `docs/smartsa.example.yaml` names `qwen3:30b-a3b-thinking-2507-q4_K_M` (the same model under its Ollama name); `smartsa-spec.md` § 1 and level A in `rule-catalog.md` say "a local reasoning model of about 30B parameters (3B active)" | the owner's choice (proposal, Decided points); with reason first, the 14B model misses the planted L01 violations | keep the 14B default (loses L01) |
| Timeout | `llm_timeout_seconds: 180` in the example settings file | the reasoning model takes about 68 s per call; 60 s would leave pairs unchecked | a new default in code (the example file is where users copy it from) |
| Structured output | not used | with a JSON schema, LM Studio turned the model's reasoning off; 3 of 8 answers went wrong | `response_format: json_schema` |
| Manual run | the Java sample set, all thirteen start rules, with the reasoning model; the same run on `qwen3-30b-a3b-instruct-2507-mlx` (no reasoning) for comparison | the owner chose Java first; five languages would take hours at ~40–70 s per call | all five languages; L01 and C01 only |

### Test levels

| Scenario | Level |
|---|---|
| rule-check: Examples carry sample answers | unit (`prompt_builder_test.rs`) |
| rule-check: The reason comes before the verdict | unit (`prompt_builder_test.rs`) |
| rule-check: Example lines are numbered | unit (`prompt_builder_test.rs`) |
| settings: The built-in prompt template is used | existing component scenario, unchanged |
| settings: The settings file replaces the prompt template | existing component scenario, unchanged |
| settings: The built-in template asks for the reason first | unit (config-loader test on the built-in template text) |
| settings: The settings file replaces the change prompt template | existing component scenario, unchanged |
| settings: The built-in change prompt template asks for the reason first | unit (`defaults_layer_test.rs`) |
| settings: The built-in pair prompt template is used | existing component scenario, unchanged |
| settings: The settings file replaces the pair prompt template | existing component scenario, unchanged |
| settings: The built-in pair prompt template asks for the reason first | unit (`defaults_layer_test.rs`) |

The E2E start-rules scenarios keep passing unchanged: the stub answers by rule id and piece name. The real-model effect is shown by the manual run.

### Peers

`rule-sets` (merged) moved the rules into `components/config-loader/rules/`; this change's L01 and C01 edits now live in `L01.yaml` and `C01.yaml`. `piece-context` (merged) owns the facts block of `prompt_template.txt`; this change edits only its answer lines. `diff-rules` and `two-file-rules` target the same next version; the one merged second takes the next free one.

## Risks / Trade-offs

- A reasoning model is about 30 times slower per call → a full run of all rules takes much longer; the cache and `only_changed_lines` keep a commit check short.
- With the reason-first template, the 14B model finds 0 of 5 planted L01 violations → a user who keeps a 7–14B model loses L01; the example file and docs name the reasoning model instead.
- Reason first could change other rules' verdicts → the E2E tests cannot see it; the manual run covers every start rule, on Java only, and `manual-run.md` states this.
- A cached verdict from the old template is never reused: the cache key holds the full prompt, which changes.
