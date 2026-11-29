# Proposal

## Why

smartsa has 15 built-in start rules. Some of them repeat what deterministic linters (SonarQube, PMD, SpotBugs, Error Prone, Checkstyle) already catch, and many frequent semantic bugs that no linter sees have no rule at all. Before smartsa is measured on a real Java project, it needs one base rule set that holds only what linters miss: names that lie, text that contradicts code, wrong order of updates, Spring annotations that say one thing while the method does another, domain logic outside the entity.

The set was agreed on the discussion board [Базовый набор правил](../../../docs/discussions/2026-11-29-java-base-rules/board.yaml): 39 rules in 13 groups. Each rule was compared with SonarQube, PMD, SpotBugs, Error Prone and Checkstyle; rules fully covered by a linter were deleted, rules partly covered were narrowed to the part the linters miss.

Today the start rules are tested only on invented samples with a stub model: one planted violation and one near miss per rule. That proves a rule reaches its code, not that it finds real bugs and stays quiet on good code.

## What Changes

- Build into smartsa 35 rules of the board for Java, each with a careful question, violation and not-violation lists, a regex pre-filter and a violation and an ok example:
  - names: N01, N03, N04, N06, N12, N14, N13, N09, N19;
  - docs: D01; messages: L05, L06; calls: C06, C01; errors: E03; units: U02, U03;
  - security: S01, S03, S10; order: P08, P03; Spring and JPA: J12, J13, J16;
  - tests: T17, T01; change: X01, X05, X08; config: K14, K01; DDD: DD04, DD01, DD03.
- Rewrite the kept start rules (N01, D01, L05, C01, C06, U02, S01, S03, T17, K14, X01) to the board's narrowed meaning; their sets for Go, Rust, Python and TypeScript stay.
- Remove the built-in rules L01 (merged into L05), T02 (merged into T17), K06 and K09 (covered by Maven Enforcer, hadolint and Sonar).
- Make the noisy rules (board level B) warnings, so they do not fail a run: N04, N13, C01, P03, X05, S03, DD01, DD03, DD04.
- The example settings file turns on the 35 rules.
- Each of the 35 rules gets Java sample code with 3 planted violations and 3 near misses (clean code that looks like a violation). Both the violations and the near misses are based on real code where possible: a violation on a bug fixed in a popular open-source Java or Spring Boot project (its commit, issue or pull request), a near miss on correct code of such a project that looks like the violation — first of all the same code after its fix, so the pair differs only by the bug. Each is rewritten with fake names and values and names its source. Where no real case is found, the sample is invented and says so. With a stub model, a test proves that each rule reaches all 6 pieces and that the report lists exactly the 3 planted ones.
- Measure every rule once on its 210 sample pieces with the real model `qwen3-30b-a3b-thinking-2507-mlx` (LM Studio), the chosen model for smartsa now. Each answer is marked found, missed or false finding; rules with misses or false findings are tuned once and measured again. smartsa is never run on the open-source projects themselves.
- Record `qwen3-30b-a3b-thinking-2507-mlx` as the chosen model in the example settings file and in the project's decisions.

Current stage: PoC. Target stage: PoC.
Scope: the 35 built-in Java rules, the removal of 4 start rules, their sample tests based on real open-source cases, and the real-model measurement on the samples.
Acceptance bar: every rule reaches its 6 sample pieces and the stub report lists exactly its 3 planted pieces; the measurement table names, per rule, the found, missed and false findings on the samples with the real model.
Out of scope: running smartsa on open-source projects; NP2 (needs the package piece of naming-on-every-change), N04F (not for Java), DD2 and DD5 (deferred on the board); the class move case of N19 (needs naming-on-every-change); new rules for other languages.
Interface: none.

## Capabilities

### Modified Capabilities

- `start-rules`: the built-in set becomes the 35 Java base rules plus the kept non-Java sets; L01, T02, K06 and K09 go; each Java rule is tested on 3 planted violations and 3 near misses.

## Impact

- `smartsa/smartsa/components/config-loader/rules/*.yaml` and the built-in rule list in `built_in_rule_files.rs`.
- `docs/smartsa.example.yaml`, `docs/smartsa-spec.md`: the chosen model, and the start rule set that replaces decision 9 ("Start with the 15 built-in rules") and the "15 start rules" of decision 3.
- E2E: `smartsa/e2e/tests/features/start_rules.feature`, its steps and the fixtures under `smartsa/e2e/tests/fixtures/start-rules/`.
- A source list of the real cases and a measurement report in the change folder; no open-source code is copied as is.

## Open points

- Where real cases come from: proposed popular open-source Java and Spring Boot projects (Spring Boot, Spring Framework, Spring Petclinic, Apache Commons, Keycloak and similar), searched in their bug-fix commits, issues and pull requests. The search has a small budget: a few searches per rule group, no full reading of projects; when a quick search finds nothing, the sample is invented.
- How long the measurement may take: proposed about 4 hours of model time on the 210 samples, in the background.
- Release order with naming-on-every-change, which also targets a MINOR bump: whichever lands second takes the next minor version.

## Release

SemVer: MINOR — new built-in rules and a changed start rule set.
Target version: 0.16.0.
