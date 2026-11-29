# Design

## Context

smartsa builds 15 start rules into the binary (`components/config-loader/rules/*.yaml`, listed in `built_in_rule_files.rs`). Each rule has a question, violation and not-violation lists, per-language sets with three regex detectors (`name_regex` on the piece name, `body_regex` and `skip_if_regex` on the piece text, all Rust `regex` syntax) and few-shot examples. The E2E feature `start_rules.feature` checks them with a stub model on one planted violation and one near miss per rule and language.

The rule set of this change was agreed on the discussion board [Базовый набор правил](../../../docs/discussions/2026-11-29-java-base-rules/board.yaml): 39 rules in 13 groups, each compared with SonarQube, PMD, SpotBugs, Error Prone and Checkstyle. 35 of them are built now; NP2, N04F, DD2 and DD5 wait (proposal § Out of scope).

The peer change naming-on-every-change adds a package piece, a class change piece and a per-rule field that keeps findings on unchanged name lines. This change uses none of them; the naming rules here are written so they gain those pieces later with no text change.

## Goals / Non-Goals

**Goals:** 35 built-in Java rules of high quality; 3 planted violations and 3 near misses per rule, based on real open-source cases where a quick search finds one; a stub test that proves reach and report; one real-model measurement with a tuning round.

**Non-Goals:** running smartsa on open-source projects; new non-Java language sets; new piece kinds or rule fields.

## Decisions

| Question | Chosen | Why | Rejected |
|---|---|---|---|
| Rule set | the 35 rules of the board with status open | agreed on the board | the 4 waiting rules: need pieces of naming-on-every-change (NP2), not Java (N04F), deferred (DD2, DD5) |
| Start rule decisions | the board replaces decision 9 of `docs/smartsa-spec.md` ("Start with the 15 built-in rules") and the "15 start rules" of decision 3; `smartsa-spec.md` is updated where it names the start set, the built-in id groups (now N, D, L, C, E, U, S, P, J, T, X, K and DD) and K06 and K09 | the user agreed the set on the board | keeping decision 9 |
| Removed start rules | L01, T02, K06, K09 deleted from `rules/` and the built-in list | L01 merged into L05, T02 into T17; K06 is Maven Enforcer and cargo-deny work, K09 is hadolint and Sonar work | keeping them off by default: a built-in rule nobody should turn on is noise |
| Kept start rules in other languages | the question text is rewritten to the narrowed meaning; Go, Rust, Python and TypeScript sets stay with their examples | the user asked for Java only, not for removing other languages | dropping non-Java sets |
| Severity | warning: N04, N13, C01, P03, X05, S03, DD01, DD03, DD04; error: every other rule except X01 (stays warning) | board level B or a hint rule: broad question or code alone cannot settle it | all errors: noisy rules would fail every run |
| Rule ids | the board ids, made valid where the board id breaks the rule id form (capital letters and two or more digits): N13P → N19, DD1 → DD01, DD3 → DD03, DD4 → DD04 | the board, the catalog and the user already use them; the settings spec rejects other ids | renumbering all; changing the id form |
| Model | `qwen3-30b-a3b-thinking-2507-mlx` in LM Studio is the chosen model; `docs/smartsa.example.yaml` names it with the LM Studio URL, `docs/smartsa-spec.md` records the decision | the user chose it: slow, about 68 s a call, but it finds the most | the 14B coder and 7B models: weaker; kept for comparison only |
| Test samples | one Java sample project `smartsa/e2e/tests/fixtures/base-rules/java/` with one source file per rule group; `expected.tsv` lists 6 rows per rule (`planted` with line and quote, `near`) | reuses the `start-rules` fixture format and steps | one project per rule: 35 repositories make the E2E run slow |
| Change samples (X01, X05, X08) | a second sample project `base-rules/java-change/` with a base commit and a last commit that changes 18 methods; one commit message covers all of them | change rules need a commit; X08 needs the message to explain or not explain a removed guard | one commit per method: 18 runs |
| Sample source | a violation is based on a real bug fixed in a popular open-source Java or Spring Boot project; the near miss first of all on the same code after its fix; names and values are rewritten; a comment above each sample names `source: <project> <commit, issue or PR link>` or `source: invented` | the user asked for real cases, and a fixed pair differs only by the bug; rewriting keeps no third-party code in the repository | copying code as is: license and privacy rule of the repository |
| Search budget | a few web and code searches per rule group (GitHub search on commits and issues of Spring Boot, Spring Framework, Spring Petclinic, Apache Commons, Keycloak and similar); no full reading of a project; nothing found quickly → an invented sample | the user's token budget is small | a full search per rule |
| Stub test | new E2E feature `base_rules.feature` under `@start_rules`: reach scenarios ask the stub about each of the 6 pieces; report scenarios make the stub flag only `planted` rows and compare the report with them | stub tests are fast and repeatable; real-model quality is a measurement, not a test | a real model in CI: slow and not repeatable |
| Real-model measurement | one run of the 210 base pieces against LM Studio with the chosen model, in the background; table per rule: found, missed, false finding; rules with any miss or false finding get one prompt or example fix and one more run of that rule; the result goes to `measurement.md` in the change folder | the user asked for 3 found and 3 not found; only a real model shows it | several tuning rounds: model time |
| Examples in a rule file | one violation and one ok example per Java set, short, taken from the rule's best sample | few-shot shapes the answer; more examples make every prompt longer | 3 + 3 examples in the prompt |
| Version | MINOR, 0.16.0 | new rules and a changed built-in set | — |

## Java rules

Scope `M` method, `C` class (outermost type), `F` file, `X` change. Severity `E` error, `W` warning. Regexes are Rust `regex` syntax, matched against the piece name (`name`) or the piece text (`body`, `skip`).

| Id | Scope | Sev | Java detectors | Question in short |
|---|---|---|---|---|
| N01 | M | E | name `^(get\|find\|is\|has\|count\|validate\|check\|verify)[A-Z]\|^(toString\|equals\|hashCode)$`; skip `@Cacheable\|@Lazy` | the name promises only a read or a check, but the method writes, deletes, sends or calls the network |
| N03 | M | E | name `^(is\|has\|can\|should)[A-Z]`; body `\bthrow\s+new\b` | a boolean-named method throws where by meaning it should return false |
| N04 | M | W | none | the method name does not say what it does: something important is hidden or something promised is not done |
| N06 | M | E | body `\b[A-Za-z]*(Count\|Ids?\|Names?\|List\|Map\|Set\|Ms\|Millis\|Seconds\|Minutes\|Bytes\|Kb\|Mb\|Percent\|Ratio)\b\s*=` | a variable, parameter or constant name states a type, quantity or unit its value or use contradicts |
| N12 | M | E | body `(?s)\b(\w+)\s*=[^=].*\n.*\b\1\s*=[^=]` | one local variable gets a second value with another meaning |
| N14 | M | E | name `[a-z](And\|Or\|To)[A-Z]`; skip `\binterface\b.*Repository` | a compound name promises several parts and the method does not do every part as named; Spring Data derived queries are not promises |
| N13 | C | W | none | the class name does not match the role its code plays |
| N09 | C | E | body `\b(open\|begin\|start\|lock\|acquire\|add\|create\|push\|attach\|connect\|enable\|show\|load)[A-Z]?\w*\s*\(` | the class pairs an operation with a non-matching opposite (open with destroy, begin with finish) |
| N19 | C | E | none | the class role does not fit its package name |
| D01 | M | E | body `/\*\*\|//` | Javadoc or a comment says something the code does not do; only the meaning of the text |
| L05 | M | E | body `\bthrow\s+new\s+\w+\s*\(\s*"\|\blog(ger)?\.(trace\|debug\|info\|warn\|error)\s*\(` | the text of an error or log names another entity or operation, contradicts its condition, or its template arguments are in the wrong places |
| L06 | M | E | body `\bthrow\s+new\b\|ResponseEntity\|HttpStatus` | the exception type or HTTP status names another cause than the real one |
| C06 | M | E | none | a wrong variable is used: an incomplete copy-paste replacement, or one variable is checked and another used |
| C01 | M | W | body `\w+\s*\([^()]*,[^()]*\)` | an argument is passed to a parameter whose meaning it does not fit, where the names do not look alike |
| E03 | M | E | body `\bcatch\s*\(` | a catch returns null, false or empty and hides a real failure instead of a lawful fallback |
| U02 | M | E | body `(?i)(bytes\|kb\|mb\|gb\|meters?\|km\|cents\|percent\|ratio)\b` | values in different units are added or compared, apart from time units Error Prone already sees |
| U03 | C | E | body `\b(double\|float\|Double\|Float)\s+\w*(?i:price\|amount\|sum\|cost\|total\|balance\|fee)\w*` | money is stored in double or float, or as an amount with no currency |
| S01 | M | E | body `\blog(ger)?\.\w+\s*\(\|\bthrow\s+new\b\|ResponseEntity\|return\s+\w+;` | a whole request, user or a secret field goes to a log, an exception text or a response |
| S03 | M | W | body `(?s)@(Delete\|Put\|Patch\|Post\|Request)Mapping.*\.(delete\w*\|update\w*\|save\w*)\s*\(` | a resource is changed by an id from the request without checking who owns it |
| S10 | M | E | name `(?i)login\|signin\|auth\|password\|reset\|credential` | own sign-in or reset code answers differently for an unknown user and a wrong password |
| P08 | M | E | body `(?s)(\.(publish\w*\|send\w*\|emit\w*)\s*\(.*\.(save\w*\|persist)\s*\(\|\.(save\w*\|persist)\s*\(.*\.(publish\w*\|send\w*\|emit\w*)\s*\()` | an event is sent before the save, or a done flag is set before the work ends |
| P03 | M | W | body `(?s)\b(for\|while)\s*\(.*\b\w*(Repository\|Repo\|Client\|Template)\b\.\w+\(\|\.forEach\(` | a Spring Data repository, a lazy JPA relation or an HTTP client is called inside a loop |
| J12 | M | E | body `@Query\s*\(` | the repository method name promises a condition its query does not hold |
| J13 | M | E | body `@(Get\|Post\|Put\|Patch\|Delete)Mapping\|@Transactional` | an HTTP mapping or `@Transactional` says something the method does not do |
| J16 | C | E | body `@Value\s*\(\s*"\$\{[^}:]+:[^}]*\}"` | a `@Value` default hides a required setting |
| T17 | M | E | body `@Test`; body `assert\|verify\(`; skip `@Disabled\|@Ignore`; pair `tested_code` | the test asserts, but not the tested method's result: only not-null, or a value the test itself put into a mock |
| T01 | M | E | body `@(Test\|ParameterizedTest)`; skip `@Disabled\|@Ignore` | the test name says one behavior and the test checks another |
| X01 | X | W | needs message | the commit message does not describe the change of this method |
| X05 | X | W | none | the method now does something else and its name stayed the same |
| X08 | X | E | needs message | the change removed a guard (null check, validation, permission, assert) or widened a tolerance, and the message does not explain it |
| K14 | F | E | paths `.github/workflows/**`, `**/.gitlab-ci.yml`, `.gitlab-ci.yml` | a CI step does not do what its name says |
| K01 | F | E | paths `**/application*.yml`, `**/application*.yaml` | a value in Spring config does not match its key by unit or meaning |
| DD04 | M | W | body `\.set[A-Z]\w*\s*\(\s*(\w+\.)?[A-Z_]{2,}\b\|\.set([A-Z]\w*)\s*\([^;]*\.get\2\s*\(` | entity state is changed by public setters instead of a domain method |
| DD01 | M | W | body `(?s)(\b(\w+)\.(get\|set\|is)[A-Z]\w*\(.*){4,}`; paths `**/*Service.java`, `**/*Handler.java`, `**/*Facade.java` | a service method takes many fields of one entity, computes and writes back: the logic belongs in the entity |
| DD03 | M | W | body `(?s)\bif\s*\([^)]*\.(get\|is)[A-Z]\w*\(.*\.set[A-Z]\w*\(` | an entity invariant is checked outside the entity, and the entity allows an invalid state |

Each language set holds one `body_regex`; a rule that needs two facts writes them as one regex. The applier keeps a detector only when it selects all 6 samples of its rule; a regex that cannot is loosened, never the sample bent to the regex. A detector of the table that the regex crate refuses (back-references in N12 and DD04 are not supported) is replaced by a supported form of the same meaning, such as a looser body regex, and the reach test is the proof.

## Test levels

| Spec scenario | Level | Where |
|---|---|---|
| The Java base samples are reported | E2E | `smartsa/e2e/tests/features/base_rules.feature` |
| The Java base change samples are reported | E2E | `base_rules.feature` |
| The Java base samples reach the model with their rules | E2E | `base_rules.feature` |
| The Java base change samples reach the model with their rules | E2E | `base_rules.feature` |
| A warning base rule does not fail the run | E2E | `base_rules.feature` |
| Each language's samples are reported | E2E | `start_rules.feature`, fixtures without L01 and T02 rows |
| Each language's samples reach the model with their rules | E2E | `start_rules.feature` |
| A start rule runs with no rule path; a config start rule runs with no rule path (K14) | E2E | `start_rules.feature` |
| A removed start rule is unknown | E2E | `start_rules.feature` |
| The config samples are reported | E2E | `start_rules.feature`, config fixtures with K14 and K01, Dockerfiles and the Cargo manifest removed |
| The config samples reach the model with their rules | E2E | `start_rules.feature` |
| A config rule does not reach code | E2E | `start_rules.feature` |

The rule files themselves are checked by the existing built-in rule unit test (`built_in_rule_files_test.rs`), which now expects 35 files.

## Risks / Trade-offs

- [Broad rules N04, N13, N19, C06, X05 have no detector and run on every piece] → they are warnings or narrow by question; the measurement shows their noise.
- [Real cases are few for some rules] → invented samples are allowed and marked `source: invented`.
- [The measurement takes about 4 hours of model time] → it runs in the background; only rules that failed run again.
- [A regex too loose sends many pieces to the model on a real project] → the run stats show the pre-filter reach; tightening is follow-up work after the real project run.
- [naming-on-every-change also edits naming rules or the built-in list] → whichever lands second rebases; the built-in list is the only shared file.
