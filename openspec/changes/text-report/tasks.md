## 1. Crate and exit code by failure level

Files: `smartsa/smartsa/Cargo.toml`, `smartsa/smartsa/components/report-writer/` (Cargo.toml, src/lib.rs, src/core/domain/{severity,fail_on,finding,report_exit}.rs, src/core/application/, src/adapters/primary/report/gateway/, tests/arch_test.rs, tests/slice_features.rs, tests/component_features.rs, tests/steps/, tests/features/slice/report.feature)
Needs: none

- [x] 1.1 Create the crate `components/report-writer` (workspace member, `[lints] workspace = true`, owo-colors and indicatif `=0.18.6` as workspace dependencies, cucumber targets `slice_features` and `component_features`, `tests/arch_test.rs` using `arch/core_purity.rs`), with the empty gateway `ReportGateway` re-exported from `lib.rs`
- [x] 1.2 Red: slice scenario "A warning fails at level warning" in `tests/features/slice/report.feature` (`@report @slice`, one `Rule:` per requirement)
- [x] 1.3 Green: domain `Severity` (hint < warning < error), `FailOn`, `Finding`, `ReportExit::{Passed, Findings}` with `code()`; use case deciding the exit from the worst finding
- [x] 1.4 Red: slice scenarios "A warning passes at level error" and "A hint fails at level hint"
- [x] 1.5 Green: make both pass
- [x] 1.6 Red: slice scenario "Level never always passes"
- [x] 1.7 Green: `never` always passes; `ReportGateway::exit(&[Finding], FailOn)`
- [x] 1.8 Commit the group

## 2. Findings grouped by file, summary and exit line

Files: `smartsa/smartsa/components/report-writer/src/core/` (report_writer port, layout, spans, run facts, summary, durations), `src/adapters/secondary/text/`, `src/adapters/primary/report/gateway/`, `tests/features/component/report.feature`, `tests/steps/`
Needs: 1

- [x] 2.1 Red: component scenario "Findings in two files" through `ReportGateway::write` into a byte buffer, plain output
- [x] 2.2 Green: port trait `ReportWriter` in core and its adapter `TextWriter`, which the gateway writes through; core layout as lines of spans with roles (header, file block, finding lines, quote, reason), `RunFacts`, the plain adapter; files in path order, findings in line and column order
- [x] 2.3 Red: unit test "Positions are aligned" (two files, line:column aligned across the whole report)
- [x] 2.4 Green: pad positions to the widest one in the whole report
- [x] 2.5 Red: component scenario "Summary counts every kind" (separator, counts with plurals, calls, cache hits, unchecked, 2m05s, exit line)
- [x] 2.6 Green: summary and exit line layout; duration format (`48s`, `1.2s`, `2m05s`)
- [x] 2.7 Red: unit test "Nothing cached and nothing unchecked"
- [x] 2.8 Green: leave cache hits and unchecked out when 0
- [x] 2.9 Commit the group

## 3. Report with no findings

Files: `smartsa/smartsa/components/report-writer/src/core/`, `tests/features/component/report.feature`, `tests/steps/`
Needs: 2

- [ ] 3.1 Red: component scenario "A clean check"
- [ ] 3.2 Green: the `✓ no findings in N pieces` line (`[ok]` without colour) and exit 0 line
- [ ] 3.3 Commit the group

## 4. Colour only on a terminal

Files: `smartsa/smartsa/components/report-writer/src/core/` (colour decision, glyphs), `src/adapters/secondary/text/ansi/`, `src/adapters/primary/report/gateway/`, `tests/features/component/report.feature`, `tests/steps/`
Needs: 3

- [ ] 4.1 Red: component scenario "A terminal gets colour and symbols"
- [ ] 4.2 Green: the owo-colors adapter mapping each role to the agreed mock's colours; glyphs `✗ ⚠ ● ✓` with colour
- [ ] 4.3 Red: component scenario "A file gets plain text"
- [ ] 4.4 Green: colour decision from `ColorChoice`, environment and the stdout terminal flag (order of command-line's `use_color`); `[error] [warn] [hint] [ok]` without colour
- [ ] 4.5 Red: unit test "The no-colour variable wins over a terminal" (also `TERM=dumb` and `FORCE_COLOR=1`)
- [ ] 4.6 Green: make it pass
- [ ] 4.7 Red: unit test "Colour can be forced"
- [ ] 4.8 Green: make it pass
- [ ] 4.9 Commit the group

## 5. Progress on the error stream

Files: `smartsa/smartsa/components/report-writer/src/core/application/progress.rs`, `src/adapters/secondary/progress/indicatif/`, `src/adapters/primary/report/gateway/`, `tests/progress_integration_test.rs`
Needs: 4

- [ ] 5.1 Red: integration test "Progress on a terminal" with indicatif's in-memory terminal (128/200, rule, file, ETA; nothing on stdout)
- [ ] 5.2 Green: port `Progress { start, step, finish }`, the indicatif adapter with the mock's template, `ReportGateway::progress(stderr, is_terminal)`; the bar is cleared on finish
- [ ] 5.3 Red: integration test "No progress in a pipe"
- [ ] 5.4 Green: hidden draw target when stderr is not a terminal
- [ ] 5.5 Commit the group

## 6. Quiet and verbose output

Files: `smartsa/smartsa/components/report-writer/src/core/`, `tests/features/component/report.feature`, `tests/steps/`
Needs: 5

- [ ] 6.1 Red: component scenario "Quiet prints the summary only"
- [ ] 6.2 Green: `Verbosity::Quiet` prints the summary line only
- [ ] 6.3 Red: component scenario "Verbose lists the calls"
- [ ] 6.4 Green: the `calls` block before the separator (rule, file:line, time, `cached` or `unchecked`)
- [ ] 6.5 Commit the group

## 7. Docs and release

Files: `docs/modules/report-writer/overview.page.yaml`, `smartsa/smartsa/Cargo.toml`
Needs: 1, 2, 3, 4, 5, 6

- [ ] 7.1 Update the L4 page of the report writer to the built types (`ReportWriter` port and `TextWriter` adapter kept, gateway, spans and roles, `ReportExit`, `Progress`)
- [ ] 7.2 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.2.0 (0.3.0 if code-pieces landed 0.2.0 first)
- [ ] 7.3 Commit the group

## Manual checks

none
