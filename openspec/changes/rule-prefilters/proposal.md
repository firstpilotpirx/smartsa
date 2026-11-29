## Why

smartsa sends every turned-on rule to the model for every piece of a change. With the reasoning model (`qwen3-30b-a3b-thinking-2507-mlx`) one call takes about 40–70 seconds. Thirteen start rules on the small Java sample set already take about 72 calls; with about 100 rules, a commit that touches 5 methods would need about 500 calls, about 9 hours. The owner chose the slow reasoning model for precision, because a false finding is very bad for a linter; so the number of calls must drop, not the model's quality.

Most rules can apply only to some code: L01 (message contradicts its condition) only to code that throws or returns an error; the logging rules only to code that calls a logger; S03 (missing ownership check) only to request handlers. `docs/rule-catalog.md` already plans a pre-filter per rule: a cheap deterministic check that decides whether to ask the rule at all.

The owner's use case: a small, fairly fast rule set on every change, and the full rule set in a nightly run. The main focus is precise selection of which rules run where.

## What Changes

- Each rule can carry a pre-filter: cheap deterministic detectors (a regex on the piece's code, file path globs, the language, the piece kind) that decide per piece whether the rule is asked.
- A piece whose pre-filter does not match is not sent to the model for that rule; the dry run shows which pairs a pre-filter skipped.
- The start rules get pre-filters that keep every planted sample and drop pairs that cannot match.
- A way to keep a small rule set for every change and the full set for a nightly run (for example two settings files or a named rule set).

Current stage: PoC. Target stage: PoC.
Scope: the pre-filter field of a rule file, its check before the model call, pre-filters for the start rules, the dry-run view of skipped pairs, and a per-change versus nightly rule set.
Acceptance bar: on the Java sample set, the start rules with pre-filters still find every planted sample, and the number of model calls drops clearly (the exact drop is measured in the design); every automated test passes.
Out of scope: tuning rule prompts; new rules; a model-based pre-filter.
Interface: CLI (dry-run output, settings and rule files).

## Capabilities

### Modified Capabilities

- `rule-check`: a pair is asked only when the rule's pre-filter matches the piece.
- `settings`: the rule file format holds a pre-filter; a rule set for every change and one for a nightly run.

## Impact

- Rule file format and loader (`components/config-loader`), the start rule files.
- Pair planning before the model call (`components/rule-checker`), the dry-run output.
- `docs/rule-catalog.md`, `docs/smartsa-spec.md`, `docs/smartsa.example.yaml`.

## Open points

- Detector kinds: regex on code, path globs, language, piece kind — proposed all four, combined with "all must match"; check what exists in code first.
- Per-change versus nightly sets: two settings files, or named rule sets in one file — proposed named sets.
- Manual runs use only the Java sample set and the reasoning model, as the owner decided for now.

## Release

SemVer: MINOR — a new rule file field and fewer model calls.
Target version: 0.13.0 (the next MINOR after start-rules-near-miss-precision).
