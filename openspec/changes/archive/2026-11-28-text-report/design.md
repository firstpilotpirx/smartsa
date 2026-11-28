# Design

## Context

cli-foundation built the Cargo workspace `smartsa/smartsa/` with one crate per component (`command-line`, `config-loader`), each split into `core/` (domain, application) and `adapters/` (primary gateway, secondary adapters), with an arch test that bans `owo_colors`, `clap`, serde and the process in `core/`. Cross-component calls go only through gateways. Colour is owo-colors only. No component produces findings yet: `code-pieces` (running beside this change, no shared files) cuts pieces, and `llm-check` asks the model and then feeds this component. The L4 page `docs/modules/report-writer/overview.page.yaml` sketches the types; the L1 page `docs/architecture/context.page.yaml` holds the report mock this change follows.

## Goals / Non-Goals

**Goals:**
- A new crate `components/report-writer` with a primary gateway that takes finished-check facts and writes the text report, decides the exit code by the failure level, and drives a progress bar.
- The `ReportWriter` port with `TextWriter` as its only adapter; text report, colour rules, symbol fallback, quiet and verbose output and exit codes as the `report` spec says, proved by tests that feed ready findings.

**Non-Goals:**
- Calling the gateway from a real `smartsa` run (`llm-check` does it).
- JSON, SARIF, YAML writers; PR comments.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Where the code lives | new crate `components/report-writer` | cli-foundation's rule: each component is its own crate | a module of `command-line` |
| Plug into the run now | no; `llm-check` calls the gateway | decided at explore; code-pieces edits the run at the same time | a run that prints a header with no counts |
| One interface for every format | port trait `ReportWriter { write(&Report, &mut dyn Write) -> io::Result<()> }` in core; `TextWriter` is its only v1 adapter and the gateway writes through it; JSON, SARIF, YAML come later as new writers | L1 page and the L4 page (`ReportWriter` port, `TextWriter` adapter) | the gateway calling the text layout directly |
| How core stays free of owo-colors | core builds the report as lines of spans, each span text plus a role (header-name, path, position, severity(error/warning/hint), rule-id, quote, reason, dim, ok, exit-fail, exit-pass); the secondary adapter `ansi` maps roles to owo-colors styles, the adapter `plain` drops them | the arch test bans colour crates in core; layout is unit-testable as plain data | owo-colors calls in core |
| Symbol fallback | core picks the glyph from the colour mode: `✗ ⚠ ● ✓` with colour, `[error] [warn] [hint] [ok]` without; `→` and `─` stay | `terminal-output.md`: symbols fall back when colour is off; the arrow and the line read fine in a log | swapping every non-ASCII char |
| Who decides colour for stdout | the gateway, from the colour choice (auto, always, never; the no-colour option already maps to never in the settings), the environment (`NO_COLOR`, `FORCE_COLOR`, `TERM`) and whether stdout is a terminal, in the order of command-line's `use_color` | the report is written after settings load, so the merged `color` value is the source; same order as the error output | sharing command-line's `use_color` (it reads raw args before settings and crates talk only through gateways); deciding in the caller |
| Own domain types | `Severity`, `FailOn`, `ColorChoice` defined in report-writer core; the caller maps config-loader's types | no crate dependency between components except through gateways | depending on `config-loader` |
| Exit code type | `ReportExit::{Passed, Findings}` with `code()` 0 and 1; failed runs (2) stay with command-line | the report only knows findings; a failed run never reaches it | reusing command-line's `ExitCode` |
| Exit rule | worst finding severity ≥ the level → `Findings`; `never` → `Passed`; order hint < warning < error | the L1 table | |
| Exit line wording | `exit 1: a/an <worst> finding (--fail-on <level>)` ("an error", "a warning", "a hint"), `exit 0: no finding at or above <level> (--fail-on <level>)`, `exit 0: --fail-on never` | names the cause in one line | a bare code |
| Progress bar | indicatif `=0.18.6`, drawn to stderr only when stderr is a terminal (`std::io::IsTerminal`), hidden draw target otherwise; template `{spinner} checking  {bar:10}  {pos}/{len}  {msg}  ETA {eta}` with the mock's styles; cleared at the end | the standard Rust progress crate, with ETA built in | own drawing code |
| Progress port | core trait `Progress { start(total), step(rule, file), finish() }`; gateway returns a handle wrapping the indicatif adapter | `llm-check` drives it per pair without knowing indicatif | the report writer drawing progress itself |
| Time format | under 60 s: `1.2s` in verbose, `48s` in the summary; else `2m05s` | the mock | `Duration`'s Debug |
| Alignment | `line:column` padded to the widest one in the whole report, so severities line up across files | L1 page: "aligned in one column", and its mock | padding per file |
| Plural | `1 error`, `2 errors`; zeros shown for the three severities | the mock | hiding zero counts |
| Cache hits and unchecked | shown only when above 0 | spec | always shown |
| Header facts | gateway input `RunFacts { version, mode, files, pieces, rules, model }`; `files` in the summary is the count of files with findings | the L1 mock | |
| Verbose call lines | `calls` block before the separator: rule id, `file:line` of the piece, then its time, `cached` or `unchecked` | spec; one line per call | a log on stderr |
| Gateway API | `ReportGateway::write(&ReportRequest, &mut dyn Write) -> io::Result<ReportExit>`, `ReportGateway::exit(&[Finding], FailOn) -> ReportExit`, `ReportGateway::progress(stderr_is_terminal) -> ProgressHandle` (draws to the process stderr; a hidden test seam `progress_on(term, is_terminal)` takes an in-memory terminal); `ReportRequest { facts, findings, calls, summary_counts, duration, fail_on, color: ColorChoice, env, stdout_is_terminal, verbosity: Quiet/Normal/Verbose }` | everything the spec needs comes in as data; writing to `dyn Write` makes the component testable without a terminal | a writer that reads the process env itself |

### Test level per scenario

| Requirement | Scenario | Level |
|---|---|---|
| Findings grouped by file | Findings in two files | component |
| Findings grouped by file | Positions are aligned | unit |
| Summary and exit line | Summary counts every kind | component |
| Summary and exit line | Nothing cached and nothing unchecked | unit |
| Report with no findings | A clean check | component |
| Colour only on a terminal | A terminal gets colour and symbols | component |
| Colour only on a terminal | A file gets plain text | component |
| Colour only on a terminal | The no-colour variable wins over a terminal | unit |
| Colour only on a terminal | Colour can be forced | unit |
| Progress on the error stream | Progress on a terminal | integration (indicatif adapter, in-memory terminal; a code scan checks that the bar takes stderr and never names stdout) |
| Progress on the error stream | No progress in a pipe | integration |
| Quiet and verbose output | Quiet prints the summary only | component |
| Quiet and verbose output | Verbose lists the calls | component |
| Exit code by failure level | A warning fails at level warning | slice |
| Exit code by failure level | A warning passes at level error | slice |
| Exit code by failure level | A hint fails at level hint | slice |
| Exit code by failure level | Level never always passes | slice |

No E2E scenario: the binary does not call the component until `llm-check`, which adds the E2E scenarios for the report.

## Interface mock

[Text report mock](mock/text-report.page.yaml) — the report on a terminal and in a file, no findings, quiet, verbose and the exit lines, with their colours; agreed by the owner on 2026-11-28.

## Risks / Trade-offs

- [The colour decision order is written twice: command-line's error path and the report gateway] → both have unit tests on the same cases; a later change may move it into one shared crate.
- [indicatif's drawing on a real terminal is not seen by automated tests] → the adapter is tested with indicatif's in-memory terminal; the look is checked once by hand in `llm-check`.
- [code-pieces and this change both target 0.2.0] → the one that lands second takes the next MINOR before its merge.
