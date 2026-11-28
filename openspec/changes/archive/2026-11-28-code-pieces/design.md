# Design

## Context

cli-foundation built the workspace, the command line and the config loader: a run checks the settings and exits 0. The design board names three more components for this step: Diff reader, Code cutter and Rule selector (`docs/architecture/smartsa-cli.page.yaml`, L4 pages under `docs/modules/`). The domain `Config` holds every rule with its language sets; `--rule` and `--skip-rule` are already parsed and checked against the rule ids. See proposal.md for the why and specs/code-pieces/spec.md for the behavior.

## Goals / Non-Goals

**Goals:**
- Three new component crates, each called only through its primary gateway, as cli-foundation set.
- `--dry-run` runs settings → diff → pieces → pairs and prints the listing.
- The piece keeps everything the later rule checker needs: its text, language, scope, name, first and last line and changed lines.

**Non-Goals:**
- A run without `--dry-run` keeps doing nothing beyond the settings check (the `llm-check` change).
- Untracked files: `git diff` does not show them, so no mode checks them.
- `callee_signatures`: the rule checker's job.

## Decisions

### Layout

```
smartsa/smartsa/components/
  diff-reader/                        # L3 Diff reader
    src/core/domain/                  #   DiffMode, ChangedFile, LineRange, UnifiedDiff (pure parser), Revision
    src/core/application/             #   ReadChanges use case; ports DiffSource, TextSource
    src/adapters/primary/diff/gateway/        # DiffGateway::read(&DiffRequest) -> Result<Vec<ChangedFileView>, DiffError>
    src/adapters/secondary/git/command/       # GitDiffSource, GitTextSource: run `git`
    src/adapters/secondary/patch/file/        # PatchDiffSource: a diff file or the stdin text
  code-cutter/                        # L3 Code cutter
    src/core/domain/                  #   Language, Scope, CodeUnit, Piece
    src/core/application/             #   CutPieces use case; port UnitParser
    src/adapters/primary/cut/gateway/         # CutGateway::cut(&[SourceFile]) -> Vec<PieceView>
    src/adapters/secondary/parser/tree_sitter/  # TreeSitterParser, one module per language
  rule-selector/                      # L3 Rule selector
    src/core/domain/                  #   CompiledRule, CompiledSet, LineLimit, Pair, PatternError
    src/core/application/             #   SelectRules use case
    src/adapters/primary/select/gateway/      # SelectGateway::new(&SelectRequest) -> Result<Self, SelectError>; select(&[PieceSpec]) -> Vec<PairView>
  command-line/
    src/core/application/             #   RunCheck runs the dry run; ports ChangedCode, CodeCutting, RuleSelection
    src/core/domain/                  #   ChangedFile, Piece, Pair, RuleFilter, DryRunListing
    src/adapters/secondary/{diff,cut,select}/gateway/  # call the three primary gateways
    src/adapters/primary/cli/clap/dry_run_output.rs    # renders DryRunListing, colour by the stdout policy
  config-loader/
    src/adapters/primary/settings/gateway/  # MergedSettings gains exclude_paths(), lines(), rules() -> Vec<RuleView>
```

- One crate per L3 component, gateways for every cross-component call, `arch_test.rs` with the shared core-purity check in each new crate.
- The command line is the only caller of the three gateways; it maps each gateway's view types to its own domain types (`ChangedFile`, `Piece`, `Pair`, `RuleFilter`). No crate depends on another's core.
- `regex` and `globset` are pure computation and live in the core of rule-selector and diff-reader; `std::process` and tree-sitter stay in adapters.

### Reading git: the `git` command

- Every git read runs `git -C <cwd> …` through `std::process::Command` in `GitDiffSource` / `GitTextSource`. Git: 64.5k stars (GitHub mirror) against gix 12.2k and git2 2.1k: over 3×, so the command wins (`tech-matrix.md` § Choosing a library); it also gives the user's own git answer (config, attributes, worktrees) and adds no native build.
- Paths are relative to `git rev-parse --show-toplevel`, with `/`. The diff-file and stdin modes run no git (`PatchDiffSource`, as `cli-io.page.yaml` says "no git needed for the diff"): the patch's paths are read from the current folder.
- Diffs run with `--no-color --no-ext-diff -U0 --find-renames`; the patch parser reads `+++ b/<path>`, `@@ -a,b +c,d @@`, `Binary files … differ` and `+++ /dev/null` (deleted).

| Mode | Diff | Text that is cut |
|---|---|---|
| branch against `base` | `git merge-base <base> HEAD` = M; `git diff M HEAD` | `git show HEAD:<path>` |
| range `A..B` | `git diff A B` | `git show B:<path>` |
| uncommitted | `git diff HEAD` | working tree |
| staged | `git diff --cached` | `git show :<path>` (the index) |
| unstaged | `git diff` | working tree |
| last commit | `git show --format= HEAD` (works on a root commit) | `git show HEAD:<path>` |
| diff file, stdin | the given patch, no git call | working tree; a missing file is an error |
| every file | `git ls-files -z`, every line changed | working tree |

- Each ref is checked first with `git rev-parse --verify --quiet <ref>^{commit}`, so the error names the ref; a failing `rev-parse --show-toplevel` gives "not a git repository"; any other failing git call gives `git <command> failed: <git's reason>` with a hint.
- A hunk `+c,0` (removal only) marks line `c` (the line above the removal), or line 1 when `c` is 0.
- Text that is not UTF-8 or holds a NUL byte counts as binary: the file is dropped.
- `exclude_paths` and `--exclude` are compiled once into a `globset::GlobSet` with `literal_separator(true)` (`*` stays in one folder, `**` crosses folders) and matched against the repository-relative path.
- The diff reader returns the text with each file, so git and the choice of revision live in one crate; this changes the L4 board, where the code cutter had its own `SourceReader` (the board pages are updated).

### Cutting: tree-sitter

- `tree-sitter` 0.27 with `tree-sitter-java`, `-go`, `-rust`, `-python`, `-typescript` (its `typescript` and `tsx` grammars), pinned exactly at apply after a build check. tree-sitter: 27.6k stars; the proposal picked it, and it is the only parser family with all five grammars.
- Language by extension: `.java`; `.go`; `.rs`; `.py`; `.ts`, `.mts`, `.cts` (typescript grammar), `.tsx` (tsx grammar); config language ids `java`, `go`, `rust`, `python`, `typescript`.
- The parser returns code units; the core picks pieces from them:

| Language | Method units | Class units |
|---|---|---|
| Java | `method_declaration`, `constructor_declaration`, `compact_constructor_declaration` | `class_declaration`, `interface_declaration`, `enum_declaration`, `record_declaration`, `annotation_type_declaration` |
| Go | `function_declaration`, `method_declaration` | `type_declaration` (name of its first `type_spec`) |
| Rust | `function_item` | `struct_item`, `enum_item`, `union_item`, `trait_item`, `impl_item` (name: the impl's type text) |
| Python | `function_definition` | `class_definition` |
| TypeScript | `function_declaration`, `generator_function_declaration`, `method_definition`, a `variable_declarator` whose value is an `arrow_function` or `function_expression` (name: the variable) | `class_declaration`, `abstract_class_declaration`, `interface_declaration`, `enum_declaration` |

- A method unit is kept only when no other method unit holds it (nested functions and closures belong to their method); a class unit only when no class or method unit holds it.
- Anchor and start line: the unit's wrapper when it has one (`decorated_definition` in Python, `export_statement` in TypeScript), then every directly preceding sibling that is a comment, annotation, attribute or decorator, with no blank line between, moves the start up. Java annotations sit in the node's `modifiers` and are already inside it.
- Pieces of one file: a method piece per kept method unit that holds a changed line, a class piece per kept class unit that holds one, one file piece (name: the file's base name), and a diff piece per run of adjacent changed lines (name: the innermost kept unit holding its first line, else the file's base name). A whole-file change (every-file mode) makes no diff pieces.
- tree-sitter tolerates syntax errors: a file that does not parse cleanly still gives the units it finds.

### Selecting rules

- `SelectGateway::new` compiles each set's `paths` (globset, as above), `name_regex`, `body_regex` and `skip_if_regex` (`regex` crate, search anywhere, as the example rules anchor with `^` themselves) once; the first pattern that fails gives `SelectError` with the rule id and the key path (`rules.N01.language_sets[0].name_regex`).
- A pair needs every filter of the spec requirement; the size limit is the rule's `lines`, else `settings.lines`, inclusive, over the piece's line count (doc comment included).
- `--rule` keeps only the named rules; `--skip-rule` drops the named rules; both run after `enabled`.
- `regex` (rust-lang, 4.1k stars) and `globset` (part of ripgrep, 70.4k) are the standard picks; `glob` (599) is under the 1,000-star bar.

### Dry run

- `RunCheck` with `dry_run`: settings → mode (the chosen one, else the branch against `settings.base`) → `ChangedCode` → `CodeCutting` → `RuleSelection` → `DryRunListing` in `RunOutcome`. Without `dry_run` it stays as now.
- The stdin text is read by the clap adapter (as `CliIo.stdin`) only in the stdin mode and passed in the run command.
- Listing order: files by path; in a file pieces by first line, then scope in the order diff, method, class, file, then rules in file order. Columns are padded across the whole listing.
- Counts: pairs; model calls = the sum of the paired rules' `votes`; pieces = every piece cut, paired or not; files = files that gave a piece.
- Colour: `CliIo` gains `stdout_is_terminal`; the existing colour policy decides for stdout as it does for stderr (`--color`, `--no-color`, `NO_COLOR`). Colours, `terminal-output.md` palette: header magenta bold, file path cyan bold, line range and scope dim, piece name bold, rule id magenta, summary numbers bold and the rest dim.
- Errors of the three gateways map to `RunFailure` with an `error:` and a `hint:` line, exit 2, as every failed run.

### Test levels

Levels per `testing-pyramid.md`, `AGENTS.md` § Gherkin. Fixtures hold invented code and names only.

| Level | Where | Real | Mocked or faked |
|---|---|---|---|
| Unit | sibling `foo_test.rs` | the type under test (`UnifiedDiff` parser, the deletion rule, piece picking, filters, listing order and counts) | ports (mockall) |
| Adapter integration | `diff-reader/tests/git_command_integration_test.rs`, `patch_file_integration_test.rs`; `code-cutter/tests/tree_sitter_integration_test.rs`; `command-line/tests/{diff,cut,select}_gateway_integration_test.rs` | `git` over a temp repository per mode; tree-sitter over one fixture per language; the real gateways | nothing |
| Slice | `diff-reader/tests/features/slice/code_pieces.feature`, `rule-selector/tests/features/slice/code_pieces.feature`, `command-line/tests/features/slice/code_pieces.feature` | gateway → core | diff-reader: `DiffSource` and `TextSource` fakes; command-line: the `cli_slice` binary with fake settings and fake gateways |
| Component | `code-cutter/tests/features/component/code_pieces.feature` | gateway → core → tree-sitter | nothing (text in memory) |
| E2E | `smartsa/e2e/tests/features/code_pieces.feature` | the built binary in a temp git repository made by the steps (`git init`, invented files, commits) | nothing |

Scenario levels (U unit, S slice, C component, E E2E):

| Scenario | Levels |
|---|---|
| The branch is checked against its base | E |
| Two refs are checked | E |
| Uncommitted changes are checked | E |
| Staged changes are checked alone | E |
| Unstaged changes are checked alone | E |
| The last commit is checked | E |
| A ready diff file is checked | E |
| A diff from standard input is checked | E |
| Every file is checked | E |
| A removed line marks its method | U, E |
| An excluded file is dropped | S (diff-reader), E |
| A file of another language is dropped | C, E |
| A deleted file is dropped | S (diff-reader), E |
| A changed method is cut whole in each language | C, E |
| A changed class and file are pieces | C, E |
| Adjacent changed lines make one diff piece | C |
| A nested function belongs to its method | C |
| An annotation starts the piece | C |
| A skip regex sees the annotation | E |
| Every-file mode makes no diff pieces | C, E |
| A disabled rule is not paired | S (rule-selector) |
| A rule of another language set is not paired | S (rule-selector) |
| A rule outside its paths is not paired | S (rule-selector) |
| A piece outside the size limit is not paired | S (rule-selector) |
| The name regex picks the method | S (rule-selector), E |
| The body regex picks the method | S (rule-selector) |
| Only the named rule runs | S (rule-selector), E |
| A skipped rule does not run | S (rule-selector) |
| The pairs and the call count are listed | S (command-line), E |
| Nothing changed | S (command-line), E |
| Piped dry run output has no colour | S (command-line), E |
| Dry run colour can be forced | S (command-line), E |
| Outside a git repository the dry run fails | E |
| A diff file needs no git repository | E |
| An unknown base fails | E |
| A bad regex fails | S (rule-selector), E |
| lint-cli: Help lists the options | S, C, E — unchanged |
| lint-cli: Version is printed | S, E — the expected version is read from `[workspace.package] version` of `smartsa/smartsa/Cargo.toml` (slice: `CARGO_PKG_VERSION`; E2E: the file), so a bump no longer edits tests |

- Every mode also has a plain adapter integration test of `GitDiffSource` over a temp repository, so the git calls are proven below E2E.
- At slice and component levels "the output lists" means the gateway result holds that piece or pair; the text layout is asserted where it is printed (command-line slice, E2E).
- Tags: `@code_pieces` and the level tag; one `Rule:` per requirement.

### Versions and docs

- Target 0.2.0 (MINOR). `text-report` runs beside this change with the same target; the one merged second takes 0.3.0 and fixes its proposal and `Cargo.toml` before its merge.
- `docs/modules/{diff-reader,code-cutter,rule-selector}/overview.page.yaml` and the L3 link "reads file text" of `docs/architecture/smartsa-cli.page.yaml` follow the code: the diff reader reads the text, the code cutter has no `SourceReader`.

## Interface mock

[Dry run output mock](mock/dry-run.page.yaml) — the `--dry-run` listing, the empty case, the error and the colours; agreed by the owner on 2026-11-28.

## Risks / Trade-offs

- [Grammar crates lag the tree-sitter core] → pin a core version every grammar builds with; the build check is the first task of the cutter group.
- [Every-file mode reads every tracked file's text, also of other languages] → fine for a PoC; a later change can skip unknown extensions before reading.
- [Node kinds differ between grammar versions] → the adapter integration test parses one fixture per language with every unit kind of the table.
- [`git` missing from PATH] → the first git call fails with "git not found" and a hint to install it.
