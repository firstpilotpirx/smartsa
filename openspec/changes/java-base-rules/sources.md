# Sources of the Java base samples

The samples under `smartsa/e2e/tests/fixtures/base-rules/` are based on real bug fixes of popular open-source Java and Spring Boot projects where a quick search found one, and invented otherwise.

- The search had a small budget: about 17 GitHub commit searches (`gh search commits`) in spring-boot, spring-framework, spring-petclinic, commons-lang and keycloak, one or two per rule group. No project was read in full; only commit titles were used.
- A case found shapes the kind of bug of a violation sample; its near miss is the same code after the fix.
- Every sample is rewritten: fake class, method and variable names, fake values. No third-party code is copied.
- A comment `// source: <link>` or `// source: invented` stands above each sample.

## Cases per rule

| Rule | Case found | Shapes | Bug and fix shape |
|---|---|---|---|
| N01 | invented | all | — |
| N03 | invented | all | — |
| N04 | [spring-boot 288aa96](https://github.com/spring-projects/spring-boot/commit/288aa962c4c182ada49cd4a3a88fed8397a56c43) "Rename method to clarify which connector is being created" | violation 1, near miss 1 | a method name hides which object it creates; the fix names it |
| N06 | invented | all | — |
| N12 | invented | all | — |
| N14 | [spring-boot 638b4b8](https://github.com/spring-projects/spring-boot/commit/638b4b8186c012c3c6ec7babd4d0004b7a832bc8) "Rename methods to make copying behaviour more clear" | violation 1, near miss 1 | a name does not say that the method copies; the fix names every part |
| N13 | invented | all | — |
| N09 | invented | all | — |
| N19 | invented | all | — |
| D01 | [spring-framework ece7eb1](https://github.com/spring-projects/spring-framework/commit/ece7eb14ffc44b848cf3bc670c9646e177001871) "Fix copy/paste error in Javadoc"; [spring-framework 13a43e7](https://github.com/spring-projects/spring-framework/commit/13a43e76cb35dd805616d53db33b2e512dc954be) "Fix Javadoc error in RetryPolicy" | violations 1–2, near misses 1–2 | Javadoc copied from a sibling method describes the other method; the fix describes this one |
| L05 | [spring-boot 4647093](https://github.com/spring-projects/spring-boot/commit/46470934d7a9eafe57b5de83da8e9bfd29d68cad) "Fix log message"; [spring-framework 201827c](https://github.com/spring-projects/spring-framework/commit/201827cb0ba3a853e34b824845ddfe0b7f41d0c7) "Fix exception message in getMergedBeanDefinition" | violations 1–2, near misses 1–2 | a log or exception text names another entity or operation; the fix names the right one |
| L06 | [spring-framework e4fcad9](https://github.com/spring-projects/spring-framework/commit/e4fcad9f936ba492f28ec5f0421eea4b3f76f8aa) "Fix exception message about producible media types" | violation 1, near miss 1 | the error reports another cause than the real one; the fix reports the real cause |
| C06 | [spring-framework 8a71911](https://github.com/spring-projects/spring-framework/commit/8a719117e308b5fe5928a91b2bc63b7ed3681e62) "Fix copy-paste error from recent change"; [spring-framework 1b98d09](https://github.com/spring-projects/spring-framework/commit/1b98d09855477df1d05a498e2749546fe0c1908d) "Fix copy+paste error"; [spring-boot aa09c85](https://github.com/spring-projects/spring-boot/commit/aa09c8583d6909470f2484fda7d6028945752912) "Fix wrong variable name" | violations 1–3, near misses 1–3 | a copied line keeps the old variable; the fix uses the right one |
| C01 | invented | all | — |
| E03 | invented | all | — |
| U02 | invented | all | — |
| U03 | [spring-framework afc046f](https://github.com/spring-projects/spring-framework/commit/afc046f2a912314fc97be869814e442d5f3e84f0) "Avoid precision loss for floating-point numbers to BigInteger" | violation 1, near miss 1 | a floating-point value loses precision; the fix keeps an exact type (`BigDecimal`) |
| S01 | invented | all | — |
| S03 | invented | all | — |
| S10 | [keycloak a46b945](https://github.com/keycloak/keycloak/commit/a46b9453ecfed096c5e979aa9682f90e025195bb) "Keycloak user enumeration via identity-first login"; [keycloak b03b390](https://github.com/keycloak/keycloak/commit/b03b390dd2475979d97f34891b96839a68cd7097) "Prevent user enumeration in FIPS mode" | violations 1–2, near misses 1–2 | sign-in answers differently for an unknown user and a wrong password; the fix gives one answer |
| P08 | invented | all | — |
| P03 | invented | all | — |
| J12 | invented | all | — |
| J13 | invented | all | — |
| J16 | invented | all | — |
| T17 | invented | all | — |
| T01 | invented | all | — |
| X01 | invented | all | — |
| X05 | [spring-boot 94e891e](https://github.com/spring-projects/spring-boot/commit/94e891e924c2ac15255c314dde4e726118241eb1) "Rename method count() -> countGroups()" | violation 1, near miss 1 | a method came to count something else and kept its old name; the fix renames it |
| X08 | invented | all | — |
| K14 | invented | all | — |
| K01 | invented | all | — |
| DD04 | invented | all | — |
| DD01 | invented | all | — |
| DD03 | [spring-petclinic 3c7ab98](https://github.com/spring-projects/spring-petclinic/commit/3c7ab98ae7ebb433fad746ea891fd97f5103671b) "Prevent HTTP 500 when owner city/address exceed column length" | violation 1, near miss 1 | an owner field limit is checked only outside the entity; the fix moves the check into the entity |
