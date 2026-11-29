## Context

See proposal.md for the why. A run goes settings (config-loader) → changed files (diff-reader) → pieces (code-cutter) → pairs of a piece and a rule (rule-selector) → two-file pairing (command-line) → check (rule-checker) → report (report-writer). The rule-selector knows why a rule does not fit a piece but keeps only the fitting pairs. The rule-checker already hands back, per pair, a `PairCall` with `CallOutcome::Took(Duration) | Cached | Unchecked` for the verbose report, but not the answer. The result cache is SQLite in `.smartsa/cache`.

## Goals / Non-Goals

**Goals:**
- One record per piece and rule whose scope and language fit, with the detector result and the answer, kept across runs.
- A format easy to read later with `jq`, DuckDB or a script, that survives new fields.

**Non-Goals:**
- Changing any detector, rule file or start rule.
- Reading, summing or showing the stats (a later change).
- Stats of a dry run.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Format | JSON Lines: one JSON object per line, UTF-8, `\n` | the owner's choice; appending a line never rewrites the file; new fields do not break old lines | SQLite (lock contention between parallel runs); CSV (escaping, fixed columns) |
| File | `<stats_dir>/YYYY-MM.jsonl` from the run's start time in UTC | one month per file keeps files small and easy to drop; the UTC date and RFC 3339 time are computed by hand from `SystemTime` (civil-from-days), so no new crate | one file forever; one file per run (many small files) |
| Writing | after the report is written, all records of the run in one `write_all` on a file opened with append; the folder is created when missing | one append of the whole run keeps a run's lines together when runs overlap | a line per pair during the run |
| Record fields | `time` (run start, RFC 3339 UTC), `version`, `commit` (HEAD of the checked range, `null` for a diff file or stdin), `mode` (the mode text of the report header), `model`, `file`, `piece` (name), `scope`, `language`, `lines` (`"3-9"`), `rule`, `result`, `answer` (`"violation" \| "ok" \| "failed" \| null`), `cached` (bool), `ms` (integer or `null`) | the spec's list; flat keys load straight into a table | nested objects |
| Which pairs | rule-selector's `applies` (scope and language) holds; turned-on rules after `--rule`/`--skip-rule` | the spec; a rule of another language or scope says nothing about its detectors | every piece × every rule (mostly noise) |
| Detector result | rule-selector gets `explain(pieces) -> Vec<Decision>`: per applying (piece, rule) the first failing detector in the order `message`, `paths`, `size`, `name_regex`, `body_regex`, `skip_if_regex`, else `asked`; `select` keeps its output and is built on the same check | one place decides fit and reason, so they cannot drift | recomputing the reason in command-line |
| Two-file pairs | a pair whose pairing found no pair piece gets `no_pair` | it was not asked | `asked` with `failed` |
| Answer | `PairCall` gains `answer: Option<Verdict>` (`Violation`, `Ok`), set from the vote; `Unchecked` → `failed`; `Cached` → the cached verdict, `cached: true`, `ms: null` | the check already holds the verdict before the quote check; the stats record the model, not the report filter | deriving it from the findings (the changed-line and quote checks drop findings) |
| Port | command-line secondary port `StatsLog::append(&Path, &[StatsRecord]) -> Result<(), String>`; adapter `JsonLinesStatsLog` (serde_json) | file access stays in an adapter; core builds records | writing in core |
| Settings | `settings.stats: bool` (default `true`), `settings.stats_dir: path` (default `.smartsa/stats`, relative to the run folder); env `SMARTSA_STATS`, `SMARTSA_STATS_DIR`; option `--no-stats` sets `stats` false in the flags layer; merged view rows | the same shape as `cache` and `--no-cache`; no `--stats-dir` flag: `--set settings.stats_dir=…` reaches it | a `--stats-dir` flag (rarely needed) |
| Failure | a write error gives `warning: cannot write stats file <path>: <reason>` on stderr; report and exit code unchanged | stats must never break a lint run | failing the run |
| Release | MINOR, 0.14.0 | new settings, option and file | |

### Test level per scenario

Unit tests also cover the detector order, the record JSON shape and the month file name.

| Requirement | Scenario | Level |
|---|---|---|
| A record per fitting piece and rule | A check run keeps a record per fitting pair | E2E (`run_stats.feature`) |
| A record per fitting piece and rule | A dry run keeps no record | command-line slice |
| What a record holds | An asked pair records the answer | E2E (`run_stats.feature`) |
| The detector result | The name regex turns a rule away | command-line slice |
| The detector result | The skip regex turns a rule away | rule-selector slice |
| The model's answer | A failed call is recorded as failed | command-line slice |
| The model's answer | A cached answer is recorded as cached | E2E (`run_stats.feature`) |
| The stats file | Two runs append to one file | command-line slice (the adapter also gets an integration test) |
| Turning the stats off | The no-stats option writes nothing | E2E (`run_stats.feature`) |
| Turning the stats off | Another stats folder is used | command-line slice |
| A stats file that cannot be written | A blocked stats folder warns | command-line slice |

## Interface mock

[mock/rule-prefilters.page.yaml](mock/rule-prefilters.page.yaml) — three stats records, the settings and option, and the warning line.

## Risks / Trade-offs

- [Files grow without bound] → one file per month; a user deletes old months; a later change may add upkeep like the cache's 30 days.
- [Piece names or paths of a private repo end up in the stats] → the file stays in `.smartsa/` of the user's own repo, like the cache; nothing is sent anywhere.
- [Parallel runs interleave lines] → one append per run; lines of one run stay together.
- [The change name `rule-prefilters` no longer matches its scope] → kept to avoid renaming the branch and backlog entry; the proposal states the scope.

## Migration Plan

None: the stats are on by default and need no settings change.

## Open Questions

None.
