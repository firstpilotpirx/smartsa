# Design

## Context

See proposal.md § Why. Today the run flows diff-reader → code-cutter → rule-selector → rule-checker, wired by command-line. diff-reader gives each changed file its checked text and changed lines; it never reads the old text and never reads a commit message. code-cutter makes four scopes; `diff` is a run of adjacent changed lines. The shared prompt template is a settings key with a built-in default (`rules/prompt_template.txt`). Every rule file must hold every rule field (`settings` spec, Rule file format).

`piece-context` (now on main) numbers `{code}` with file lines, adds the piece facts placeholders and makes the answer's `line` a file line. The change template uses the same facts, and `{before}` is written by the same function as `{code}`, with the old file's line numbers. `config-file-rules` (now on main) added the built-in rules K06, K09, K14; they get `needs_message: false` too.

## Goals / Non-Goals

**Goals:**
- A `change` piece per changed method with an old version, carrying the old method text and the commit messages.
- One way to get the old text for every mode that has one, a ready diff included.

**Non-Goals:**
- Whole-commit rules (one piece per commit), class or file change pieces, quoting the old code, rename detection of methods.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Scope for diff rules | new scope `change`; `diff` stays | no break for existing `diff` rules; the catalog's X rules need a whole method | change what `diff` means (breaks rules and specs) |
| Unit of before and after | the whole outermost method | the model needs the full meaning of both versions | changed lines with some context |
| Old text, git modes | `git show <rev>:<old path>`: merge base (branch), `from` (range), `HEAD^` (last commit; none for a root commit), `HEAD` (uncommitted, staged), the index (unstaged) | the same text source as today, one more revision | `git diff -U<big>` and parse both sides |
| Old text, ready diff | rebuilt: in the checked text, each hunk's new-side lines are replaced by its old-side lines (context and `-` lines) | the diff holds exactly the old lines; works without git | no change pieces for a ready diff |
| Old path of a renamed file | the `---` path of the diff | a rename keeps the method; `-M` already names both paths | the new path (old text not found) |
| Matching a method | by name, then by order among methods of that name | covers overloads; needs no AST diff | by line overlap (breaks when lines move) |
| No match (new, renamed method, new or untracked file) | no change piece | nothing to compare; the rule does not run | a piece with empty before |
| Commit messages | `git log --reverse --format=%B%x00 <from>..<to> -- <path>`: merge base..HEAD (branch), from..to (range), the one last commit; full messages joined by a blank line, trimmed | all commits that touch the method's file, oldest first | one message per commit; only the subject line |
| Message in working-tree modes and a ready diff | none | there is no commit | the last commit's message (misleading) |
| Rules that need a message | new required rule field `needs_message`; the selector skips a pair when it is true and the piece has no message | X01 is pointless with no message; every field stays required, as the Rule file format says | an optional field with a default (breaks the format rule); asking the model anyway (wasted calls) |
| Change prompt | settings key `change_prompt_template`, built-in default `rules/change_prompt_template.txt`; placeholders `{before}`, `{after}`, `{message}` plus the shared ones; `{code}` = `{after}` | same override path as `prompt_template`; one template per prompt layout | one template with optional sections |
| Writing `{before}` | the same function that writes `{code}`, with the old method's first line | one look for both sides; follows `piece-context` | a raw text block |
| Quote and line | checked against the code after the change (the piece's text), as for any piece | the finding must point at a line in the checked version | a quote from either side |
| Result cache | no change: the key is the full prompt, which holds the old code and the message | a new message or old code asks again on its own | a new key part |
| Piece order in a file | first line, then scope `diff`, `method`, `change`, `class`, `file` | a change piece sits right after its method piece | — |
| Start rule | X01 from group X, severity warning, `votes: 1`, `quote_required: true`, `needs_message: true`, one language set for all five languages | the acceptance bar names it; it works on one method | X08, X10 (later changes) |
| E2E samples | `smartsa/e2e/tests/fixtures/diff-rules/<lang>/`: a file before and after, with two methods; the stub reports a violation for the planted method by a marker in its code | one fixture form for five languages | one repository per scenario written inline |
| Version | 0.12.0 | peers hold 0.9.0, 0.10.0, 0.11.0 | 0.9.0 (taken by two-file-rules) |

### Data flow

```
diff-reader                       code-cutter                     rule-selector        rule-checker
ChangedFile {                     method piece  ----------+       skip if               change template
  text, changed_lines,      -->   change piece {          |  -->  needs_message   -->   {before} {after}
  before: Option<Before {           text (after),         |       and no message        {message}
    path, text }>,                  before (old method),  |
  message: Option<String> }         message }  <----------+
```

- diff-reader: `SourceDiff` gains `before: Option<Revision>` and the mode's commit range; `ChangedFile`/`ChangedFileView` gain `before_text: Option<String>` and `message: Option<String>`. `FileDiff` keeps the old path and, for a ready diff, the hunks' old-side lines.
- code-cutter: `ChangedFile` gains the same two fields; `Scope::Change`; `Piece` gains `before: Option<BeforeCode { text, first_line }>` and `message: Option<String>`.
- config-loader: `Rule.needs_message`; `Config.change_prompt_template`; built-in `X01.yaml` and `change_prompt_template.txt`; `print` lists the new key.
- rule-selector: `RuleSpec.needs_message`; the piece view carries `has_message`.
- rule-checker: `CheckRequest.change_template`; `PieceInput` gains `before`, `before_first_line`, `message`, `is_change`.
- command-line: maps the new fields and the `change` scope word.

## Test levels

| Spec scenario | Level |
|---|---|
| code-pieces: A changed method is a change piece in each language | component (code-cutter) |
| code-pieces: A new method is not a change piece | component (code-cutter) |
| code-pieces: A new file has no change piece | E2E |
| code-pieces: Every-file mode makes no change pieces | component (code-cutter) |
| code-pieces: The last commit is compared with its parent | E2E |
| code-pieces: Unstaged changes are compared with the staged text | E2E |
| code-pieces: A ready diff gives the code before it | slice (diff-reader) |
| code-pieces: The branch gives every message that touches the file | E2E |
| code-pieces: Uncommitted changes have no message | E2E |
| code-pieces: A rule that needs a message is not paired without one | slice (rule-selector) |
| code-pieces: A changed method is cut whole in each language | component (code-cutter) and E2E, unchanged |
| code-pieces: A changed class and file are pieces | component (code-cutter) and E2E, unchanged |
| code-pieces: Adjacent changed lines make one diff piece | component (code-cutter), unchanged |
| code-pieces: A nested function belongs to its method | component (code-cutter), unchanged |
| rule-check: Placeholders are filled | unit (prompt builder), unchanged |
| rule-check: Other braces stay | unit (prompt builder), unchanged |
| code-pieces: A disabled rule is not paired | E2E, unchanged |
| code-pieces: A rule of another language set is not paired | slice (rule-selector), unchanged |
| code-pieces: A rule outside its paths is not paired | slice (rule-selector), unchanged |
| code-pieces: A piece outside the size limit is not paired | slice (rule-selector), unchanged |
| code-pieces: The name regex picks the method | slice (rule-selector) and E2E, unchanged |
| code-pieces: The body regex picks the method | slice (rule-selector), unchanged |
| rule-check: The change placeholders are filled | component (rule-checker) |
| rule-check: Other pieces keep the shared template | component (rule-checker) |
| rule-check: A quote from the old code is dropped | component (rule-checker) |
| settings: A rule file with no needs-message field fails | component (config-loader) |
| settings: The settings file replaces the change prompt template | component (config-loader) |
| settings: An unknown key fails | slice and component (config-loader), unchanged |
| settings: A bad value fails | slice and component (config-loader), unchanged |
| settings: Rules inside the settings file fail | slice and component (config-loader), unchanged |
| settings: The example file passes the check | E2E, unchanged; it now also loads X01 |
| settings: A missing rule field fails | slice and component (config-loader), unchanged |
| settings: A bad rule value fails | slice and component (config-loader), unchanged |
| settings: A language in two sets fails | slice and component (config-loader), unchanged |
| settings: The built-in prompt template is used | slice and component (config-loader), unchanged |
| settings: The settings file replaces the prompt template | slice and component (config-loader), unchanged |
| start-rules: A contradicting message is reported in each language | E2E |
| start-rules: X01 does not run with no commit message | E2E |
| start-rules: Each language's samples are reported | E2E, unchanged |
| start-rules: A start rule runs with no rule path | E2E, unchanged |
| start-rules: A config start rule runs with no rule path | E2E, unchanged |

The git adapter's new reads (old revision per mode, messages, root commit with no parent) get adapter integration tests in `components/diff-reader/tests/`; the hunk reversal and method matching get unit tests.

## Interface mock

[mock/diff-rules.page.yaml](mock/diff-rules.page.yaml) — the X01 rule file, the change template, the dry run with `change` pieces and a report with an X01 finding.

## Risks / Trade-offs

- [Every rule file needs the new field; peers `two-file-rules` and `config-file-rules` add rule files] → note in the shared notes folder and a message to those sessions; the field is one line `needs_message: false`.
- [`two-file-rules` also changes the prompt builder] → keep the change template a separate path in `PromptBuilder`; whoever lands second rebases.
- [A method renamed in the change gets no change piece] → stated in the spec; rename detection is a later change.
- [A small model may not tell before from after] → the template labels both blocks and says the quote is from the code after.
- [Long branches give long message lists] → messages only of commits that touch the piece's file.
