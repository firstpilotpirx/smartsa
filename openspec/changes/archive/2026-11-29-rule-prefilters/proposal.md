## Why

smartsa sends every turned-on rule to the model for every piece that passes the rule's detectors: the language, path globs and the name, body and skip regexes of the rule's language set. With the reasoning model (`qwen3-30b-a3b-thinking-2507-mlx`) one call takes about 40–70 seconds, so which rules are asked about which pieces decides how long a run takes. On the Java start-rule samples a run makes 72 calls, and 47 of them come from two rules (C01 and C06).

The owner wants to keep the detectors exactly as they are for now and first collect data: for each piece, which rules were asked, which detector turned a rule away, and what the model answered. With that data kept over many runs, the detectors can later be tuned from facts, not guesses. Today a run leaves nothing behind but its report.

## What Changes

- Every check run (not a dry run) appends one JSON Lines record per piece and rule whose scope and language fit: the run's time, smartsa version, commit, mode and model; the piece's file, name, scope, language and lines; the rule id; the detector result (`asked`, or the first detector that turned the rule away); the model's answer (`violation`, `ok`, `failed`), whether it came from the cache, and the call time.
- Records go to a file per month, `<stats_dir>/YYYY-MM.jsonl`, by default `.smartsa/stats/`.
- New settings `stats` (on by default) and `stats_dir`, with the usual layers, and the option `--no-stats`.
- A stats file that cannot be written gives a warning on the error stream; the run and its exit code do not change.
- The detectors, the rule files and the start rules stay as they are.

Current stage: PoC. Target stage: PoC.
Scope: the stats records of a check run, their file and format, the two settings and the option.
Acceptance bar: a check run over the Java start-rule samples writes one record per fitting piece and rule, with `asked` for each pair the run checked and the detector's name for each turned-away one, and the answers match the report; every automated test passes.
Out of scope: new or changed detectors; changes to the start rules; rule sets for different runs; a command that reads or sums the stats; stats of a dry run.
Interface: CLI (the stats file format, the `--no-stats` option, the `stats` and `stats_dir` settings, a warning line).

## Capabilities

### New Capabilities

- `run-stats`: the records a check run keeps of each fitting piece and rule, their file, format and settings.

## Impact

- `components/rule-selector`: name the first detector that turns a rule away from a piece.
- `components/rule-checker`: hand back per pair whether it was answered from the cache and the call time (already measured for the verbose report).
- `components/command-line`: build the records, a new secondary port and its JSON Lines file adapter, the `--no-stats` option.
- `components/config-loader`: the `stats` and `stats_dir` settings.
- `docs/smartsa-spec.md`, `docs/smartsa.example.yaml`, `docs/architecture/cli-io.page.yaml` (settings rows, the stats warning).

## Release

SemVer: MINOR — new settings, a new option and a new output file.
Target version: 0.15.0.
