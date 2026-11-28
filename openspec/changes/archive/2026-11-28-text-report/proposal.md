## Why

A developer reads smartsa in the terminal and CI reads its exit code. The report must be easy to read, coloured where colour works, and the exit code must follow `--fail-on`.

## What Changes

- One report-writer interface for every format (`docs/modules/report-writer/`); v1 has one writer: coloured text.
- The text report as on the L1 page (`docs/architecture/context.page.yaml`, box "Report and exit code"): a header line, findings grouped by file with line:column, severity symbol, rule id and name, the quote and the reason, then a separator and a summary line.
- The summary also counts unchecked pairs, cache hits, model calls and run time.
- Colour through owo-colors; it turns off when stdout is not a terminal, with `NO_COLOR`, with `--color never` or `--no-color`; then the symbols become `[error]`, `[warn]`, `[hint]`.
- The report goes to stdout; a progress bar with ETA goes to stderr, only when stderr is a terminal.
- `--quiet` prints only the summary; `--verbose` also prints each call's time and the cache hits.
- `--fail-on error|warning|hint|never` sets the exit code: 0 when no finding is at or above it, 1 when one is.

Current stage: PoC. Target stage: PoC.
Scope: the report-writer interface, the text writer, the progress bar, `--quiet`, `--verbose`, colour rules, `--fail-on` and exit codes 0 and 1, as a component with its own entry point; a real `smartsa` run does not call it yet.
Acceptance bar: given a list of findings, the text report matches the mock of the L1 page with colour and without it, and the exit code follows `--fail-on`; the tests prove it.
Out of scope: JSON, SARIF, YAML and other formats; PR and MR comments; producing findings and plugging the report into the run (both the `llm-check` change, which feeds its findings to this component).
Interface: CLI.

## Capabilities

### New Capabilities

- `report`: the text report, colour, progress, the summary and the exit code by `--fail-on`.

## Impact

- A new component crate `report-writer` in the Cargo workspace `smartsa/smartsa/`; no change to the run of the `command-line` component.

## Open points

- The target version depends on which of `code-pieces` and `text-report` lands first: 0.3.0 here, since code-pieces took 0.2.0; the one landing second takes the next MINOR.
- Plugging the report into the run: decided at explore, left to `llm-check`.

## Release

SemVer: MINOR — a new feature: the text report.
Target version: 0.3.0 (code-pieces landed 0.2.0 first).
