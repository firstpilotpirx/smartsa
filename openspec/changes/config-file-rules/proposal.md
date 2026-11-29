## Why

Config and infrastructure files hold bugs no code linter sees by meaning: a comment that contradicts a value, a wrong unit in a timeout, a secret in a Dockerfile. Config rules (group K of the catalog) were postponed in `docs/smartsa-spec.md` § 6: the format allows them (`scope: file`, `paths`), but none is written, and today only the five code languages are read.

## What Changes

- smartsa reads config files of this stack as their own languages: `Cargo.toml`, `go.mod`, `pyproject.toml`, `package.json`, Maven and Gradle files, Dockerfile, CI pipelines, SQL migrations, YAML and TOML in general.
- The language of such a file is found by its name or extension.
- A config file is checked as one piece (`scope: file`); a file over the `lines` limit is skipped.
- Start config rules in the example rules, each with its own language set.

Current stage: PoC. Target stage: PoC.
Scope: config file languages, file pieces for them, start config rules.
Acceptance bar: a planted violation in a sample Dockerfile, a CI file and a `Cargo.toml` is reported by its start rule; the tests prove each case.
Out of scope: parsing config files into a tree; checking two config files against each other (config profiles).
Interface: CLI.

## Capabilities

### Modified Capabilities

- `code-pieces`: config file languages and their file pieces.
- `start-rules`: the start config rules.

## Impact

- `components/code-cutter` (language detection), the example rules, E2E samples.

## Open points

- The list of config languages and their ids. Proposed: `toml`, `yaml`, `json`, `dockerfile`, `sql`, `xml`, `gradle`.
- Which start config rules. Proposed: two or three from group K of `docs/rule-catalog.md`, chosen at design.
- A long config file: skip, or cut by top-level sections. Proposed: skip now, cutting later.

## Release

SemVer: MINOR — new languages and rules.
Target version: 0.10.0.
