## 1. Settings and the detector result

Files: `smartsa/smartsa/components/config-loader/`, `smartsa/smartsa/components/rule-selector/`
Needs: none

- [x] 1.1 Red: config-loader unit tests for `settings.stats` (default true) and `settings.stats_dir` (default `.smartsa/stats`), their env vars `SMARTSA_STATS`, `SMARTSA_STATS_DIR` and their rows in the merged settings view
- [x] 1.2 Green: add the two settings to `Settings`, the layers and the merged view
- [x] 1.3 Red: rule-selector unit tests for `explain`: `asked`, and the first failing detector in the order `message`, `paths`, `size`, `name_regex`, `body_regex`, `skip_if_regex`
- [x] 1.4 Green: add `Decision` and `explain(pieces)` sharing the check with `select`, through the select gateway
- [x] 1.5 Red: rule-selector slice scenario "The skip regex turns a rule away" in `tests/features/slice/`
- [x] 1.6 Green: make "The skip regex turns a rule away" pass
- [x] 1.7 Commit the group

## 2. The model's answer per pair

Files: `smartsa/smartsa/components/rule-checker/`
Needs: none

- [x] 2.1 Red: rule-checker unit test that `PairCall.answer` holds the voted verdict, `None` for an unchecked pair, and the cached verdict for a cached pair
- [x] 2.2 Green: add `answer: Option<Verdict>` to `PairCall` and set it from the vote and the cache
- [x] 2.3 Commit the group

## 3. Records and the stats file

Files: `smartsa/smartsa/components/command-line/`
Needs: 1, 2

- [x] 3.1 Red: command-line unit tests for the record JSON shape (every field of the design, `lines` as `"3-9"`, nulls) and the month file name `YYYY-MM.jsonl` in UTC
- [x] 3.2 Green: add `StatsRecord` and the record builder from the decisions, the pair calls and the run facts
- [x] 3.3 Red: adapter integration test for `JsonLinesStatsLog`: two appends keep both lines, the folder is created
- [x] 3.4 Green: add the secondary port `StatsLog` and the adapter `JsonLinesStatsLog` (append, one `write_all`, create the folder)
- [x] 3.5 Red: command-line slice scenario "The name regex turns a rule away"
- [x] 3.6 Green: wire the stats into the check run after the report, through `RunPorts`
- [x] 3.7 Red: command-line slice scenario "A failed call is recorded as failed"
- [x] 3.8 Green: make "A failed call is recorded as failed" pass; a two-file pair with no pair piece gets `no_pair`
- [x] 3.9 Red: command-line slice scenario "Two runs append to one file"
- [x] 3.10 Green: make "Two runs append to one file" pass
- [x] 3.11 Red: command-line slice scenario "A dry run keeps no record"
- [x] 3.12 Green: make "A dry run keeps no record" pass
- [x] 3.13 Commit the group

## 4. Turning the stats off and write failures

Files: `smartsa/smartsa/components/command-line/`
Needs: 3

- [x] 4.1 Red: command-line slice scenario "Another stats folder is used"
- [x] 4.2 Green: make "Another stats folder is used" pass
- [x] 4.3 Red: command-line unit test that `--no-stats` sets `stats` false in the flags layer
- [x] 4.4 Green: add the `--no-stats` option
- [x] 4.5 Red: command-line slice scenario "A blocked stats folder warns"
- [x] 4.6 Green: print `warning: cannot write stats file <path>: <reason>` and keep the report and exit code
- [x] 4.7 Commit the group

## 5. End-to-end scenarios

Files: `smartsa/e2e/tests/features/run_stats.feature`, `smartsa/e2e/tests/steps/`, `smartsa/e2e/tests/fixtures/`
Needs: 4

- [ ] 5.1 Red: E2E scenario "A check run keeps a record per fitting pair"
- [ ] 5.2 Green: make "A check run keeps a record per fitting pair" pass
- [ ] 5.3 Red: E2E scenario "An asked pair records the answer"
- [ ] 5.4 Green: make "An asked pair records the answer" pass
- [ ] 5.5 Red: E2E scenario "A cached answer is recorded as cached"
- [ ] 5.6 Green: make "A cached answer is recorded as cached" pass
- [ ] 5.7 Red: E2E scenario "The no-stats option writes nothing"
- [ ] 5.8 Green: make "The no-stats option writes nothing" pass
- [ ] 5.9 Commit the group

## 6. Docs and release

Files: `docs/smartsa-spec.md`, `docs/smartsa.example.yaml`, `docs/architecture/cli-io.page.yaml`, `smartsa/smartsa/Cargo.toml`, `smartsa/smartsa/Cargo.lock`
Needs: 1, 2, 3, 4, 5

- [ ] 6.1 Describe the stats file, the two settings and `--no-stats` in `docs/smartsa-spec.md`, `docs/smartsa.example.yaml` and the settings and output tables of `docs/architecture/cli-io.page.yaml`
- [ ] 6.2 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.14.0
- [ ] 6.3 Commit the group
