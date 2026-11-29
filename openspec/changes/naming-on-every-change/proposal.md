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

- A new package piece: the package name and the names and signatures of its classes, made when any file of the package is added, deleted, moved or changed.
- A before/after change piece for a class, in addition to the one for a method.
- A large class is still checked for naming. Ways to reach it, chosen at design: a higher line limit for naming rules, a larger model context, and a short form of a class over the limit (class name, package, field and method signatures only).
- A class whose file only changed its `package` line, as in a move, still gives a class piece.
- A rule can keep a finding on an unchanged line, such as the name, even when `settings.only_changed_lines` is true, for example through a per-rule field.
- A rule can target a method (a function inside a type) or a free function apart, since a naming rule reads each differently: a method's name is judged with its class, a function's with its module or package.
- Two kinds of naming rules use these pieces: narrow rules by name pattern (`get`, `find`, `is`, `validate` must not change data) and general rules with no pattern ("is this name logical for what the code does") per entity, one rule each: method, function, class, package or module, variable, plus before/after (the meaning changed, the name did not).

Current stage: PoC. Target stage: PoC.
Scope: the pieces and the rule-check behavior that naming rules need at the method, class, file and package levels.
Acceptance bar: on a Java sample, a changed method body, a changed class, a moved class, a large class and a changed package each give a piece a naming rule runs on, and a naming finding on an unchanged name line is reported with `only_changed_lines: true`.
Out of scope: the built-in naming rule set itself (its texts and examples, Java first), which is a separate change; other languages beyond what the piece parser already supports.
Interface: CLI/TUI (the dry run output shows the new pieces).

## Capabilities

### Modified Capabilities

- `code-pieces`: package pieces, class change pieces, the short class form, and a class piece for a moved class.
- `rule-check`: a per-rule exception to the changed-line check.
- `settings`: the rule file field for that exception, and the rule filter for a method or a function.

## Impact

- `smartsa/smartsa/components/` piece cutting, rule check and config loader crates.
- The dry run output and the e2e features of `smartsa/e2e/`.

## Open points

- What a package is per language: the Java package is clear; Go, Rust, Python and TypeScript need a choice (proposed: the package fact pieces already carry).
- How big a package piece may get, and what happens past the limit (proposed: the same line limit, with the short class form for each class).
- How a large class gets checked: a higher line limit for naming rules, a larger model context (the local model is loaded with at least 16384 tokens), the short class form, or a mix (proposed: the short form for any class over the limit, plus a higher limit where the context allows).
- Whether the short class form is a new scope or a fallback of the class scope (proposed: a fallback, so existing class rules keep working).
- The name of the per-rule field that keeps findings on unchanged lines (proposed: `report_unchanged_lines: true`).
- Whether a file rename alone (no content change) counts as a change to the package (proposed: yes).

## Release

SemVer: MINOR — new piece kinds and a new rule field, nothing removed.
Target version: 0.15.0 (proposed; check the current version at apply).
