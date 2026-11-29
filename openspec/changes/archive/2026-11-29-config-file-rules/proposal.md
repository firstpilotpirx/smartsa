## Why

Config and infrastructure files hold bugs no code linter sees by meaning: a dependency version left open, a Dockerfile that runs as root, a CI step whose name does not match its command. Config rules (group K of the catalog) were postponed in `docs/smartsa-spec.md` § 6: the format allows them (`scope: file`, `paths`), but none is written, and today smartsa reads only the five code languages.

## What Changes

- smartsa reads config files as eight config languages: `toml`, `yaml`, `json`, `xml`, `gradle`, `gomod`, `dockerfile` and `sql`. This covers `Cargo.toml`, `pyproject.toml`, `package.json`, `pom.xml`, `build.gradle(.kts)`, `go.mod`, Dockerfiles, CI pipelines, SQL migrations, and YAML, TOML, JSON and XML in general.
- The language of a config file is found by its extension, or by its name when it has none (`Dockerfile`, `Dockerfile.worker`, `Containerfile`, `go.mod`).
- A config file gives a file piece and diff pieces, never a method or class piece.
- A config file longer than its rule's `lines` limit is not checked; the three config rules set their own limit (1 to 400 lines), so the shared limit of the example settings does not drop them.
- Three new built-in start rules, turned on in the example settings file:
  - K06: a build file leaves a dependency version open (`*`, `latest`, a SNAPSHOT, a range);
  - K09: a Dockerfile uses the `latest` tag, runs as root, or puts a secret in `ENV` or `ARG`;
  - K14: a CI pipeline step's name does not match its command, a deploy has no branch condition, or tests run with `continue-on-error`.
- E2E sample config files with one planted violation and one near miss per new rule.

Current stage: PoC. Target stage: PoC.
Scope: config languages, their file and diff pieces, the start config rules K06, K09 and K14.
Acceptance bar: a planted violation in a sample Dockerfile, a CI file and a `Cargo.toml` is reported by its start rule, and its near miss is not; the tests prove each case.
Out of scope: parsing config files into a tree; checking two config files against each other (config profiles); cutting a long config file by its top-level sections; rule K03 (a secret in any config).
Interface: none — no new flag and no new output; config pieces show in the dry run and the report as code pieces do.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `code-pieces`: config languages, how a file's language is found, and the pieces of a config file.
- `start-rules`: the start config rules K06, K09 and K14 and their samples.

## Impact

- `components/code-cutter`: language detection by extension and name; no units for config languages.
- `components/config-loader/rules`: three new built-in rule files.
- `docs/smartsa.example.yaml`: the three rules turned on.
- `smartsa/e2e`: config samples and their scenarios.
- `docs/smartsa-spec.md` § 6: config rules are no longer postponed.

## Release

SemVer: MINOR — new languages and rules.
Target version: 0.10.0 (0.9.0 is taken by two-file-rules, which runs beside this change).
