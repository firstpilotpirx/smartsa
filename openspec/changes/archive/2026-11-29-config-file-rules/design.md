# Design — config-file-rules

## Context

See proposal.md § Why. Today `Language::from_path` (code-cutter) knows only the five code extensions, and a file with no language yields no pieces. `CutPieces` already makes a file piece and diff pieces for every file it reads; only method and class pieces need a parser. The rule selector compares the piece's language id with the ids of each language set as plain text, and the config loader does not check language ids, so a rule file may name any id. The prompt gets the language id as `{language}`. The shared `lines` limit of the example settings is 3 to 120, which would drop most config files.

## Goals / Non-Goals

**Goals:**
- config files reach the rule selector as file and diff pieces with a config language id;
- three built-in config rules that prove the acceptance bar.

**Non-Goals:**
- any parsing of a config file's structure; facts such as package or class stay empty for a config piece;
- a check that a rule names a known language id.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| How config languages enter the cutter | eight new variants of `Language` (`Toml`, `Yaml`, `Json`, `Xml`, `Gradle`, `GoMod`, `Dockerfile`, `Sql`) with `id()` returning `toml`, `yaml`, `json`, `xml`, `gradle`, `gomod`, `dockerfile`, `sql`, and `is_config()` | one place knows every language; ids stay what rule files write | a separate `ConfigLanguage` type: two lookups and two paths through the cutter |
| How a language is found | `from_path` takes the base name; `.gradle.kts` is checked first, then the last extension, then the name: `Dockerfile`, `Containerfile`, `Dockerfile.*` → `dockerfile`, `go.mod` → `gomod` | `Dockerfile.worker` and `go.mod` have an extension that names no language, so the name rule catches them; `build.gradle.kts` would else read as Kotlin and be dropped | name first: `Dockerfile.yaml` would read as a Dockerfile |
| Units of a config file | `TreeSitterParser::units` returns no units for a config language (`grammar` returns `Option<Grammar>`, `None` for config) | no grammar is added; `CutPieces` then makes only the file and diff pieces, with no new branch | tree-sitter grammars for YAML or TOML: out of scope (no tree parsing) |
| Diff piece name in a config file | the file's base name, as `diff_name` already does when no unit holds the line | no code change | the YAML key path: needs parsing |
| Rule K06 language sets | one rule, sets: `toml` with paths `**/Cargo.toml`, `**/pyproject.toml`; `json` with `**/package.json`; `xml` with `**/pom.xml`; `gradle`; `gomod` | one meaning ("a dependency version is left open"), the examples differ per build-file kind | one rule per build tool: six rule ids for one meaning |
| Rule K09 | `dockerfile` only, no paths | a Dockerfile is found by name already | — |
| Rule K14 paths | `yaml` with paths `.github/workflows/**`, `**/.gitlab-ci.yml`, `.gitlab-ci.yml` | any other YAML is not a pipeline | no paths: every YAML file would ask the model |
| Size limit of the config rules | `lines: {min: 1, max: 400}` in each rule file | the shared 3–120 drops a normal Dockerfile or pom; 400 keeps the prompt within a 14B model's window | no limit: a lock-file-sized JSON would be sent whole |
| Rule file fields | `scope: file`, `severity: warning` for K06, `error` for K09 and K14, `votes: 1`, `quote_required: true`, `callee_signatures: false` | matches the shape of the ten start rules; an open version is a risk, not always a bug | — |
| Built-in and turned on | `BUILT_IN` grows to 13 entries in the start-rule order (the ten, then K06, K09, K14); `docs/smartsa.example.yaml` `rules:` lists the three after the ten | same mechanism as the ten | — |
| E2E samples | folder `tests/fixtures/start-rules/config/` with `expected.tsv`; planted: `Cargo.toml` (K06, `serde = "*"`), `Dockerfile` (K09, `FROM node:latest`), `.github/workflows/ci.yml` (K14, a step named "Run tests" running `cargo build`); near misses: `tools/xtask/Cargo.toml` (pinned versions with a comment that names `*`), `worker/Dockerfile` (a pinned image with a non-root `USER`), `.github/workflows/release.yml` (a deploy job with a branch condition) | each acceptance case has one planted file and one look-alike | — |
| What the manifest's piece column holds for a config file | a marker text that only that file holds (a crate name, a stage name, a workflow name) | the stub matches a prompt by the rule name and the piece name, and a file piece's name is its base name, which two samples share and the prompt does not show | the base name: `Cargo.toml` twice and not in the prompt |
| E2E steps | the existing start-rules steps get a `config` folder like a language; the step text names "the sample config files"; `RULES` grows to 13; the near-miss and planted checks stay as they are | one set of steps for code and config samples | separate steps for config |
| Line of a planted config finding | the stub answers with the file line of the violation; the manifest's line is that file line | a file piece starts at line 1, so a piece line and a file line are the same | — |

### Test level of every scenario

| Spec | Scenario | Level |
|---|---|---|
| code-pieces | An excluded file is dropped · A file of another language is dropped · A deleted file is dropped | unchanged (existing E2E and component) |
| code-pieces | A file with no known extension or name is dropped | component, code-cutter |
| code-pieces | An untracked file is checked with the uncommitted changes · Every line of an untracked file is changed | E2E (existing, unchanged) |
| code-pieces | An ignored untracked file is not checked · The unstaged mode does not check an untracked file · The staged mode does not check an untracked file · The last-commit mode does not check an untracked file · The branch mode does not check an untracked file | adapter integration, diff-reader (existing, unchanged) |
| code-pieces | An excluded untracked file is not checked | slice, diff-reader (existing, unchanged) |
| code-pieces | A config file is read by its extension | component, code-cutter |
| code-pieces | A config file is read by its name | component, code-cutter |
| code-pieces | A rule of a code language does not reach a config file | slice, rule-selector (it has no component target) |
| code-pieces | A changed config file gives a file piece and a diff piece | component, code-cutter |
| code-pieces | A config file over the size limit is not paired | slice, rule-selector (it has no component target) |
| start-rules | Each language's samples are reported · Each language's samples reach the model with their rules · A start rule runs with no rule path | E2E (existing, kept green with 13 rules) |
| start-rules | A config start rule runs with no rule path | E2E |
| start-rules | The config samples are reported | E2E |
| start-rules | The config samples reach the model with their rules | E2E |
| start-rules | A config rule does not reach code | E2E |

Unit tests: `language_test.rs` for every extension and name rule; `grammar_test.rs` / parser test that a config language yields no units.

## Risks / Trade-offs

- [The every-file mode and the uncommitted mode now cut every YAML, JSON and TOML file, the settings file too] → only pieces a turned-on rule fits reach the model; the dry run's piece count grows. Existing tests that count pieces in a repository holding `smartsa.yaml` are rerun and fixed in this change.
- [piece-context (a running peer) adds `UnitParser::package` and piece facts] → whichever change merges second makes the config languages return an empty package and no facts; noted in the peers note.
- [diff-rules (a running peer) adds a required rule field `needs_message`] → whichever change merges second gives K06, K09 and K14 `needs_message: false`.
- [A 400-line config file may not fit a small model's context with the prompt] → the limit is per rule and the user can lower it.
- [K14 paths miss other CI systems (Jenkins, CircleCI)] → the user adds paths in a project copy of the rule.
