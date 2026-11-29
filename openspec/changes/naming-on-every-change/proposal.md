## Why

Names that stop matching the code are a very common bug, and no rule-based linter can see it. A method was called `getUser` and only read data; later someone added a write and kept the name. Or a method with any name changed its meaning and kept its old name. The user calls naming super important: this change is high priority. The user wants smartsa to check, on every change to a method, class, file or package, that the names at every level still fit what the code does.

Today this works only for methods:

- A method rule with no `name_regex` runs on every changed method, even when only one line of its body changed.
- A change piece gives the model the method's code before and after the change, as the start rule X01 uses.
- Class and file pieces are made for any change inside them.

What is missing, found in the discussion (board: `docs/discussions/2026-11-29-java-base-rules`, local only):

- There is no package piece, so a package's name is never checked against its classes.
- Only methods get a before/after change piece; a class does not.
- A class over the rule's line limit is skipped, so its name is never checked.
- A moved class changes only its `package` line, which lies outside the class, so no class piece is made.
- With `settings.only_changed_lines: true`, a naming finding on the name line is dropped when only the body changed.

## What Changes

- A new package piece (scope `package`): one per folder of one code language that holds a changed, added, renamed or deleted code file. Its text lists, per code file of that folder in the working tree, the file name and the declaration line of each outermost class and function. Its name is the package: the Java package, the Go package clause, else the module path of the folder.
- A class change piece (scope `class_change`): a changed outermost class with its code before the change, matched by name like a method change piece, built from the change prompt template. Change rules keep their method pieces only.
- A short form of a class: when a class or class change piece is over a rule's size limit, the rule gets the class's declaration line and the first line of each direct member, with their own file line numbers, when that form fits the limit. The dry run marks such a pair.
- A changed package declaration line, as in a move, counts every outermost class of the file as changed, so a moved class gives a class piece and a class change piece. A rename with no content change still gives the package pieces of its old and new folder.
- A new required rule field `report_unchanged_lines: true|false`: true keeps a finding on an unchanged line, such as the name line, when `settings.only_changed_lines` is true. Every built-in rule file gets `false`.
- These pieces let two kinds of naming rules run: narrow rules by name pattern (`get`, `find`, `is`, `validate` must not change data) and general rules with no pattern ("is this name logical for what the code does") per level, plus before/after (the meaning changed, the name did not).

Current stage: PoC. Target stage: PoC.
Scope: the pieces and the rule-check behavior that naming rules need at the method, class, file and package levels.
Acceptance bar: on a Java sample, a changed method body, a changed class, a moved class, a large class and a changed package each give a piece a naming rule runs on, and a naming finding on an unchanged name line is reported with `only_changed_lines: true`.
Out of scope: the built-in naming rule set itself (its texts and examples, Java first), which is a separate change; other languages beyond what the piece parser already supports; field-level pieces.
Interface: CLI (the dry run lists package and class change pieces and marks a short-form pair).

## Capabilities

### Modified Capabilities

- `code-pieces`: package pieces, class change pieces, the short class form, a class piece for a moved class, the dry run mark.
- `rule-check`: the per-rule exception to the changed-line check, numbered lines of a short form and a package piece, the change prompt for a class change piece.
- `settings`: the rule file field `report_unchanged_lines` and the two new scopes.

## Impact

- `smartsa/smartsa/components/`: code-cutter (package, class change, short form, package line), diff-reader (deleted files and old paths reach the run), rule-selector (new scopes, short-form fallback), config-loader (new field, scopes, built-in rule files), rule-checker (line map, changed-line exception, change template for `class_change`), command-line (package pieces from the working tree, dry run mark).
- `docs/smartsa-spec.md` (scope and rule field tables), the E2E features of `smartsa/e2e/`.

## Decisions on the open points

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| What a package is per language | the folder of the code files of one language; its name the Java package or Go package clause, else the folder's module path (Rust `billing`, Python `acme.billing`, TypeScript `src/billing`) | in Rust, Python and TypeScript the package fact is the file, which the file piece already covers | the package fact of each file |
| A big package piece | the rule's size limit, as for any piece; past it, no pair | the piece already holds only declaration lines | cutting it in parts |
| Short class form | a fallback of the `class` and `class_change` scopes, picked per rule when the full piece is over its limit | existing class rules keep working and gain large classes | a new scope |
| The per-rule field | `report_unchanged_lines`, required like every rule field | the rule file format names every field | an optional field |
| A rename alone | gives the package pieces of the old and new folder | a move changes what the package holds | ignoring it |

## Release

SemVer: MINOR — new piece kinds and a new rule field, nothing removed.
Target version: 0.15.0.
