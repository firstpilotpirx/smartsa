# SmartSA rule catalog

## How to read the catalog

The catalog has 282 rules in 18 groups: 14 general groups, 3 language groups and one group for configs. The Go and Rust sections have no rules yet. Each rule is one question to the model. The answer is "yes" or "no", with a quote from the code.

A rule is in the catalog when three conditions hold:

- It cannot be written as a deterministic algorithm, or doing so is very costly, because it is about the meaning of words and the author's intent.
- It can be checked on one piece of code, or on a piece and its pair (a test and the method it tests), with a small context.
- A person decides it in 10–30 seconds by looking at that piece.

The "Context" column shows what to give the model and how much you can trust the rule.

| Code | What to give the model |
| --- | --- |
| M | One method or function |
| M+S | The method, plus the signatures and docs of what it calls |
| M+M | A method and its pair method: a test and the method it tests, found by code |
| C | The whole class |
| F | The whole file |
| D | A diff, with the commit message when needed |
| +G | A project reference is also needed: a glossary, a description of the layers, invariants |

| Reliability | What it means |
| --- | --- |
| A | A local reasoning model of about 30B parameters (3B active) handles it with confidence; it can block a commit |
| B | It works, but it is noisy: it needs examples in the prompt and a vote over 2–3 runs |
| C | Only as a hint; a larger model is better |

Each rule in the linter should have six fields: id, question, context level, pre-filter, "violation / not a violation" examples, and severity. A pre-filter is a cheap deterministic check that decides whether to run the rule at all. For example, the logging rules run only for methods that call a logger. The pre-filter cuts the number of model calls by several times.

## N. Names and behavior

A name is a promise, and the method body keeps it or not; an algorithm cannot compare the two, but a model can.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| N01 | A query method has a side effect | `getUser()` writes to the database or sends an event | M · A |
| N02 | The name promises a check, but the method also changes data | `validate()` normalizes the input | M · A |
| N03 | A boolean name with non-boolean behavior | `isValid()` throws an exception instead of returning `false` | M · A |
| N04 | The name does not mention the main effect | `save()` also sends an email | M · A |
| N05 | The name promises more than the method does | `processAll()` takes the first element; `deleteUser()` only sets a flag | M · B |
| N06 | The name states one type or quantity, but the value is another | `userList` is a `Map`; `count` holds a sum | M · A |
| N07 | A negation or double negation in the name | `isNotDisabled`, `disableNoCache` | M · A |
| N08 | A boolean flag works the opposite way | `enabled = true` turns the feature off | M · A |
| N09 | Antonyms do not form a pair | `open`/`destroy`, `begin`/`finish` in one class | C · A |
| N10 | Names of the same form behave differently | one `find*` returns `null`, its neighbor throws | C · B |
| N11 | A filler name where a specific meaning exists | `data`, `info`, `tmp`, `handle()`, `process()` | M · B |
| N12 | A variable is reused for a different meaning | `result` is first a response, then a counter | M · A |
| N13 | The class name does not match its role | `*Service` only holds data; `*Factory` creates nothing | C · B |
| N14 | A name with And/Or and two independent jobs inside | `validateAndSave()` | M · A |
| N15 | The name hides the cost of the operation | `getTotal()` makes a network request | M+S · B |
| N16 | A parameter is used differently from its name | `id` is used as an index, `name` as an email | M · A |
| N17 | A constant's name disagrees with its value | `TIMEOUT_SECONDS = 5000`; `MAX_RETRIES = 0` as "infinite" | M · A |
| N18 | The name promises async or sync behavior, but the behavior is the opposite | `fetchAsync()` blocks the thread | M · B |

## D. Comments and documentation

A linter sees whether a comment exists; only a model can judge whether it is true and needed.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| D01 | The doc contradicts the code | "returns null if not found", but the code throws an exception | M · A |
| D02 | A parameter's description does not match its use | `@param limit` is described as "page number" | M · A |
| D03 | The comment restates the code | `// increment i` | M · A |
| D04 | The comment is out of date | it mentions a variable or step that no longer exists | M · A |
| D05 | Non-obvious code without an explanation of "why" | `sleep(300)`, a strange call order, a workaround | M · B |
| D06 | Code is commented out instead of explained | a dead block under `//` | F · A |
| D07 | A TODO or FIXME without content | "TODO fix" with no "what", no "why" and no ticket | F · A |
| D08 | The doc is silent about important behavior | a side effect, an exception or a mutated argument is not mentioned | M · B |
| D09 | An example in the doc does not match the signature | the example has two arguments, the method has three | M · A |
| D10 | A comment without information | "do not touch, magic" | F · A |
| D11 | The doc of a public API says nothing | "Gets the user." on `getUser` | M · A |
| D12 | Units or ranges in the doc disagree with the code | "in seconds", but the value is passed on as milliseconds | M · A |
| D13 | A comment on a branch does not match the condition | `// admin only` above `if (user != null)` | M · A |
| D14 | The module description promises what the file does not have | the header says "CSV parser", inside is an HTTP client | F · B |
| D15 | The comment language is not the one the project uses | a mix of two human languages | F+G · A |
| D16 | A reference to knowledge that is not in the code | "as discussed", "see the email" | F · A |

## L. Messages, logs, exceptions

The message text and the code around it must say the same thing. Pre-filter: the method has a logger, a `throw` or a string literal.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| L01 | The message contradicts the condition | `if (x > 0) throw "x must be positive"` | M · A |
| L02 | A success log is in the error branch or before the action | "saved" before the call to `save()` | M · A |
| L03 | The log level does not fit the meaning | data loss at debug, a normal case at error | M · A |
| L04 | A message without context | "Error", "Failed" with no id and no value | M · A |
| L05 | The message names the wrong entity or operation | "Failed to load order" in `loadUser` | M · A |
| L06 | The exception type does not fit the meaning | `IllegalArgumentException` when a record is missing from the database | M · B |
| L07 | Text for the user reveals internals | SQL, a stack trace, a file path in an API response | M · A |
| L08 | An error for the user does not say what to do | "Invalid input" without naming the field | M · B |
| L09 | The template and its arguments do not match in meaning | `"user {} order {}"` with `(orderId, userId)` | M · A |
| L10 | A noisy log in a loop or a hot path | info for every element of a collection | M · B |
| L11 | The message style in a class is inconsistent | different tense, case, language | C · A |
| L12 | The log hides the cause of the error | `log("oops")` without the exception and data | M · A |
| L13 | The HTTP code or error code does not fit the meaning | 200 with an error body, 500 for a validation error | M · A |
| L14 | Typos and grammar errors in strings for the user | "Succesfully" | M · A |
| L15 | A metric or event is named after something other than what it counts | `requests_failed` grows on success | M · A |

## C. Calls and arguments

The types match and the compiler is silent; the error shows only in the names.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| C01 | Arguments of the same type are swapped | `copy(dst, src)` is called as `copy(src, dst)`; `width`/`height` | M+S · A |
| C02 | The name of the passed variable contradicts the parameter | `endDate` is passed to `startDate` | M+S · A |
| C03 | Literal arguments without a clear meaning | `process(true, false, 3)` | M · A |
| C04 | An important call result is ignored | `s.trim();` with no assignment; an error status is dropped | M+S · B |
| C05 | A method with a similar name, but the wrong one, is called | `min` instead of `max` by context; `remove` instead of `removeAll` | M · B |
| C06 | Copy-paste with an incomplete replacement | an `x` is left in the block for `y` | M · A |
| C07 | A placeholder argument where a real value is needed | `null`, `""`, `0` in a parameter that is required by meaning | M+S · B |
| C08 | The protocol order is broken | use before `init`, after `close`; `commit` without `begin` | M+S · B |
| C09 | The same data is fetched twice | two identical repository calls in one method | M · B |
| C10 | Paired operations do not match | `lock` on one object, `unlock` on another; different encodings for encode and decode | M · A |
| C11 | Things that cannot be compared by meaning are compared | `userId == orderId` | M · A |
| C12 | One variable is checked, another is used | `if (a != null) b.use()` | M · A |
| C13 | Bounds disagree with the names | `i <= size`; `endExclusive` is included in the range | M · B |
| C14 | The default value has a different meaning | `getOrDefault(key, 0)`, where `0` is a valid value | M · B |
| C15 | An API is used against its description | a method documented "for tests only" in production code | M+S · A |

## A. Contracts and API

These rules check that the public surface is predictable for its caller.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| A01 | Neighbor methods express a missing value in different ways | one method returns `null`, another `Optional`, a third an empty list | C · A |
| A02 | A method unexpectedly mutates an argument | it sorts the list passed in | M · A |
| A03 | Internal mutable state is handed out | a getter returns the internal list, and the caller changes it | C · B |
| A04 | A flag parameter switches between two different behaviors | `render(boolean forPdf)` | M · A |
| A05 | Parameters that always go together are not grouped | `(lat, lon)`, `(amount, currency)`, `(from, to)` | M · B |
| A06 | A primitive instead of a domain type | `String email`, `int status`, `String date` | M · B |
| A07 | Neighbor API methods are inconsistent | different parameter order, different names for the same thing | C · A |
| A08 | The return value carries too many meanings | `-1` as an error; `null` means both "not found" and "failure" | M · A |
| A09 | A hidden call order is required | `init()` must be called before `use()`, and nothing expresses this | C · B |
| A10 | REST: the method or path does not fit the meaning | `GET` changes state; `POST /getUsers` | M · A |
| A11 | The response returns too much | the whole database entity instead of a DTO | M · B |
| A12 | A public method does not check input that can be invalid by meaning | a negative amount, an empty string | M · B |
| A13 | A repeatable operation is not idempotent | a message handler creates a duplicate on retry | M · B |
| A14 | Contract field names are inconsistent | `createdAt` and `creation_date` in one response | C · A |
| A15 | No limit where the collection is unbounded | "return all records" without pagination | M · B |

## E. Error handling

A linter finds an empty `catch`; a model decides whether the reaction to the error fits.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| E01 | An error is swallowed without a reason | an empty `catch` with no comment on why it is safe | M · A |
| E02 | The catch is wider than the meaning needs | `catch (Exception)` around a single parse | M · B |
| E03 | An error is turned into a normal value | `catch` returns `null`, `false` or an empty list | M · A |
| E04 | The cause is lost | a new exception without the original one and without context | M · A |
| E05 | The reaction does not fit the error | retry on a validation error; a write error is ignored | M · B |
| E06 | Partial success is not handled | half of the elements are processed, a failure occurs, the state is not rolled back | M · B |
| E07 | Cleanup only on the happy path | a temporary file is deleted only on success | M · B |
| E08 | A fallback masks the problem | when reading the config fails, a default is silently used | M · A |
| E09 | An error is handled twice | log and rethrow at every level | M · A |
| E10 | Retry without a limit, without a pause, or for a non-idempotent operation | an endless retry of a payment | M · B |
| E11 | Exceptions as control flow | leaving a loop with `throw` | M · A |
| E12 | A result is used before it is checked | a field is accessed, then checked for `null` | M · A |
| E13 | An unknown case is silently ignored | a `switch` on status with no `default`, or an empty one | M · A |
| E14 | "Cannot happen" without protection | `// never happens` and an empty branch | M · A |
| E15 | An external call without a timeout | an HTTP request with the default wait | M+S · B |

## U. Quantities, units, domain model

For the compiler an `int` is just an `int`; only the names tell whether it is seconds, money or a page number.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| U01 | Units are not visible in the name | `timeout = 30`, `delay`, `size` | M · A |
| U02 | Different units are mixed | seconds are added to milliseconds; bytes and kilobytes | M · A |
| U03 | Money in a float or without a currency | `double price`; an amount without a currency | M · A |
| U04 | Percents and fractions are mixed up | `0.15` versus `15`; dividing by 100 twice | M · B |
| U05 | Time without a zone where it is the moment of an event | `LocalDateTime.now()` for an event timestamp | M · B |
| U06 | Interval bounds are inconsistent | end of day as `23:59:59`; inclusive versus exclusive | M · B |
| U07 | Rounding does not fit the meaning | money is rounded in the middle of a calculation; integer division | M · B |
| U08 | A term that is not in the glossary | `Client` instead of `Customer` | F+G · A |
| U09 | One term for different concepts | `account` means both a bank account and a user account | C · B |
| U10 | A number with domain meaning has no name | `age > 18`, `status == 3`, `* 1.2` | M · A |
| U11 | A domain rule is duplicated in different forms | the same threshold in two methods | C · B |
| U12 | An impossible state can be created | `endDate` before `startDate`, a negative quantity | C · B |
| U13 | A status is compared with a literal | `"ACTIVE".equals(...)`, the typo `"actve"` | M · A |
| U14 | Numbering from 0 and from 1 is mixed up | pages, months, days of the week | M · B |
| U15 | The locale is not taken into account, or is taken into account by mistake | case and number format for machine data depend on the locale | M · B |
| U16 | An invariant from the reference is broken | an order in status `PAID` is changed | M+G · B |
| U17 | A business constant is hard-coded | a tax rate, a limit, a promotion date in the code | M · A |

## R. Responsibility and layers

ArchUnit checks who imports whom; these rules check that the code does what its layer should do.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| R01 | A method mixes levels of abstraction | a business rule, SQL and response formatting together | M · A |
| R02 | Business logic in a controller, handler or UI | a discount calculation in a controller | M · A |
| R03 | The domain builds the presentation | an entity builds HTML or text for the user | C · A |
| R04 | The domain knows about infrastructure | HTTP codes, headers, table names in a domain class | C · A |
| R05 | A class does several unrelated jobs | its responsibility cannot be described in one phrase without "and" | C · B |
| R06 | A method does several jobs | sections with comments "step 1", "step 2" | M · A |
| R07 | A method works mostly with another object's data | chains of another object's getters and calculations on them | M · B |
| R08 | A utility class has become a dumping ground | dates, strings and HTTP in one `Utils` | C · A |
| R09 | The code knows details of another module | parsing another module's string format, relying on field order | M · B |
| R10 | Duplication by meaning | two methods do the same thing with different code | C · B |
| R11 | Premature abstraction | a factory for one type; a parameter with a single value | C · B |
| R12 | Logic where nobody expects it | a database write in a getter; network calls in `toString` or `equals` | M · A |
| R13 | A constructor does work | IO, network, starting threads | M · A |
| R14 | Branching on type is repeated | chains of `if (type == ...)` in several places | C · B |
| R15 | A layer rule written in words is broken | "a handler only parses the request and calls the use case" | M+G · A |
| R16 | A hidden dependency in the logic | global state, system time, `random` inside a calculation | M · A |
| R17 | The transaction boundary does not fit the meaning | an HTTP call inside a database transaction; several writes without a transaction | M · B |

## S. Security and privacy

SAST looks for known patterns; a model catches what depends on the meaning of the data and the operation.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| S01 | Sensitive data goes into a log | a whole `user` or `request` object, a token, a card number | M · A |
| S02 | Sensitive data in the text of an exception or response | a password in an error message | M · A |
| S03 | No owner or permission check | a resource is changed by an id from the request without checking ownership | M · B |
| S04 | The permission check comes after the action | first delete, then check the role | M · B |
| S05 | A secret under a neutral name | a string that looks like a key in a variable `value` | M · A |
| S06 | User input goes to a dangerous place | a file path, a redirect URL, a shell command, an SQL string | M · B |
| S07 | Home-made cryptography or comparison | a custom password hash; tokens compared with `==`; ordinary `random` for a token | M · A |
| S08 | Protection is turned off "for now" | certificate checks are off; CORS `*`; auth bypass behind a flag | M · A |
| S09 | The response returns too much data | a password hash, internal ids, fields of other users | M · B |
| S10 | Messages allow account enumeration | "user not found" versus "wrong password" | M · A |
| S11 | Mass assignment | an input DTO is copied into an entity together with `role` or `isAdmin` | M · B |
| S12 | No limit on size or count | file size, list length, depth taken from user input | M · B |
| S13 | Personal data is collected without need | the whole profile is put in a cache just for the name | M · C |
| S14 | A new option is unsafe by default | the default gives access to everyone | M · B |
| S15 | A comment admits a hole | "TODO: add a permission check" | F · A |
| S16 | A test backdoor in production code | `if (user.equals("test"))` skips the check | M · A |

## T. Tests

Coverage counts lines; only a reader sees whether a test checks anything meaningful.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| T01 | The test name does not match what it checks | `shouldRejectEmptyName` checks a successful creation | M · A |
| T02 | No meaningful assertions | the only assert is `notNull`; the test just "did not fail" | M · A |
| T03 | The test checks the mock | an assert on a value the test itself set in the mock | M · A |
| T04 | The test repeats the implementation | the expected value is computed with the same formula | M · B |
| T05 | Several scenarios in one test | create, change and delete in a row | M · A |
| T06 | Expected and actual are swapped | `assertEquals(actual, expected)` | M · A |
| T07 | The setup is not related to the check | most of the arrange part does not affect the assert | M · B |
| T08 | The test depends on time, order, network or randomness | `sleep`, `now()`, `HashMap` order | M · A |
| T09 | Only the happy path is tested | the method has error branches, but there are no negative tests | C · B |
| T10 | Test data does not reflect the scenario | `"foo"` and `123` where a boundary matters | M · B |
| T11 | An assert may never run | an assert inside an `if` or a loop over an empty collection | M · A |
| T12 | The expected exception is too wide | the test expects `Exception` and passes on any failure | M · A |
| T13 | A test is disabled without a reason | `@Disabled` with no explanation and no ticket | M · A |
| T14 | Too much mocking | the object under test itself, or everything around it, is mocked | M · B |
| T15 | Implementation details are checked | call order, the exact log text, a private field | M · B |
| T16 | An expected value of unclear origin | `assertEquals(42.37, result)` without an explanation | M · A |
| T17 | The test does not check its method's result | the test calls `inv.Total()` and never checks the sum it returns | M+M · A |

## P. State, resources, concurrency

This is the noisiest group: almost all rules are level B, because the model judges by names and does not see the real execution flow.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| P01 | Check and action are separated | `if (!exists) create`; the balance check is separate from the debit | M · B |
| P02 | Shared mutable state without protection | a counter field or a cache in a singleton | C · B |
| P03 | A query in a loop | a repository or HTTP call for each element | M+S · A |
| P04 | Heavy work in the wrong place | IO under a lock or in the UI thread | M · B |
| P05 | Unbounded growth | a cache without eviction; all results in memory | C · B |
| P06 | The second half of a paired operation is forgotten | `subscribe` without `unsubscribe`; `start` without `stop` | C · B |
| P07 | A shared object is changed after it was handed over | a list is given to another component and then cleared | M · B |
| P08 | The order of state updates is wrong | the "done" flag is set before the work ends; the event is sent before saving | M · A |
| P09 | A field is valid only after another call | `result` is filled only after `run()` | C · B |
| P10 | A cache without invalidation | a write changes the data, but the cache is not cleared | C · B |
| P11 | Waiting instead of synchronization | `sleep` or busy-wait so that something "has time to update" | M · A |
| P12 | Quadratic search by meaning | a nested search over a list instead of a map | M · B |
| P13 | Extra work | loading all records just to count them; a loop invariant is computed inside the loop | M · B |
| P14 | An async task is abandoned | nobody reads the result and errors of a background task | M · A |
| P15 | A dual write without consistency | the database and a queue are updated separately, without an outbox or compensation | M · B |

## G. Configuration, flags, data

General rules about settings and SQL in code; rules for specific config formats are in section K.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| G01 | A value that depends on the environment is hard-coded | a URL, host, path or bucket name in the code | M · A |
| G02 | The setting name does not match its use | `maxConnections` is used as a timeout | M · A |
| G03 | The default of a setting is dangerous or meaningless | a timeout of 0, endless retries | M · B |
| G04 | A feature flag is inverted or not named after its effect | `newCheckoutEnabled` turns on the old branch | M · A |
| G05 | Logic branches on the environment name | `if (env.equals("prod"))` in business code | M · A |
| G06 | A migration is dangerous by meaning | drop column; a type change with data loss; `NOT NULL` without a default | F · B |
| G07 | The SQL does not match the method name | `findActiveUsers` has no condition on status | M · A |
| G08 | The SQL lacks a condition the meaning needs | no filter by tenant or owner; `UPDATE` without `WHERE` | M · B |
| G09 | A contract field is renamed without compatibility | the names in the code and in the schema disagree in meaning | C · B |
| G10 | Temporary code without a deadline | "temporary", "hack", "remove after release" | F · A |
| G11 | A comment in a config disagrees with the value | "5 minutes" with the value `5000` | F · A |
| G12 | A script does not do what its name promises | the `test` script runs a deploy | F · A |
| G13 | UI text is in the code or glued from pieces | a string instead of a resource; an i18n key does not match the text | M · A |
| G14 | A regex does not match its stated meaning | an email regex rejects valid addresses | M · B |

## I. Readability and intent

These rules answer the question "will the next reader understand what was meant".

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| I01 | A complex condition without a name | a long boolean expression that has a domain name | M · A |
| I02 | A condition is redundant in context | a check of what the line above already guarantees | M · B |
| I03 | Deep nesting instead of an early return | the main logic is at the fourth level of `if` | M · A |
| I04 | Clever code without need | bit tricks, nested ternaries | M · A |
| I05 | The standard library is reinvented | a hand-written join, max, date parsing | M · A |
| I06 | Code that is dead by meaning | a parameter does not affect the result; a branch is impossible in the domain | M · B |
| I07 | The code order gets in the way of reading | a declaration far from its use; steps out of order | M · B |
| I08 | The same thing is done in different ways in one file | three ways to check for an empty string | F · A |
| I09 | Debug traces are left | `print`, a test value, an experiment under a comment | F · A |
| I10 | The implementation is not finished | a stub returns a constant; "not implemented" on a working path | M · A |
| I11 | The code contradicts itself | a `null` check, and below an access without it | M · B |
| I12 | Symmetry is broken | a field is in `serialize` but not in `deserialize`; create and update work with different fields | C · A |
| I13 | Code is copied without adaptation | foreign names, irrelevant comments | F · B |
| I14 | An implicit assumption | relying on order, non-emptiness or uniqueness without a check or an explanation | M · B |
| I15 | The list of cases is incomplete by meaning | weekdays are handled, weekends are forgotten | M · B |

## X. Rules for a diff and a commit

These rules compare "before" and "after"; the input is a diff and the commit message.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| X01 | The commit message does not match the changes | "fix typo", but the calculation logic changed | D · A· start rule |
| X02 | Unrelated changes in one commit | a feature, a refactoring and a config edit together | D · A |
| X03 | Behavior changed, tests did not | a new branch without a test | D · B |
| X04 | Behavior changed, the nearby comment or doc did not | Javadoc describes the old behavior | D · A |
| X05 | The meaning of a method changed without a name change | the method returns something else with the same signature | D · B |
| X06 | One side of a pair is changed | `serialize` without `deserialize`; a migration without the model | D · B |
| X07 | Only one of several identical fragments is fixed | a bug is fixed in one of two copies | D · B |
| X08 | A check is removed without an explanation | a null check, validation or permission check is removed | D · A |
| X09 | A test is weakened | an assert is removed, a tolerance is widened, a skip is added | D · A |
| X10 | A "refactoring" changes behavior | the commit says "refactor", but a condition is inverted | D · B |
| X11 | A new public surface without need | a method is made public for a test | D · C |
| X12 | A workaround is added instead of a fix | a new TODO, a try/catch around the failing place | D · A |
| X13 | A dependency is added for a trifle | a library for one function | D · B |
| X14 | A threshold or constant is changed without an explanation | a timeout of 30 became 300 with no word in the commit | D · A |

## J. Java, Spring, JPA, Lombok

Language rules add to the general ones: this section has only what is specific to the Java stack and is not caught by Checkstyle, PMD, Sonar or ArchUnit.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| J01 | `Optional` is used as a null check | `orElse(null)` and an immediate dereference; `isPresent()` plus `get()` instead of `map` | M · A |
| J02 | Side effects in a `Stream` | mutating an outside collection in `map`, `filter`, `peek` | M · A |
| J03 | An entity's `equals`/`hashCode` does not fit the meaning | comparison by all fields or by the generated id | C · B |
| J04 | `@Transactional` does not match the method's work | `readOnly = true` on a method that writes; a call through `this` | C · B |
| J05 | A lazy collection is read outside a transaction | `order.getItems()` is accessed in a controller or a mapper | M · B |
| J06 | A JPA entity serves as a DTO | an entity in `@RequestBody` or in a controller response | M · A |
| J07 | Lombok is used against the meaning | `@Data` on an entity; `@SneakyThrows` hides the contract | C · A |
| J08 | A record or DTO is not a plain value | a record with a mutable `List`; a DTO with business logic | C · B |
| J09 | A dependency is obtained around DI, or a bean holds request state | `new RestClient()` in a service; a `currentUser` field in a singleton | C · A |
| J10 | A checked exception is wrapped without context | `throw new RuntimeException(e)`; `throws Exception` in the signature | M · A |
| J11 | Validation annotations do not match the meaning of the field | an email without `@Email`; a nested object without `@Valid` | C · B |
| J12 | A repository method name and its `@Query` disagree | `findActiveByEmail` with a query that has no status condition | M · A |
| J13 | A controller mapping does not match the action | `@GetMapping` on the method `deleteUser` | M · A |
| J14 | `@Scheduled` or `@Async` without protection | a job can overlap with itself; an `@Async void` loses errors | M · B |
| J15 | Synchronization does not protect what it should | a lock on a string literal; the write is protected, but the read is not | C · B |
| J16 | `@Value` hides a missing setting | `${payment.url:http://localhost}` for a required address | M · A |
| J17 | A logger or `toString` misleads | the logger of another class after copy-paste; an entity with lazy fields in a log | C · A |
| J18 | A class is public, but by its role it is an implementation detail | `public class OrderMapperHelper` inside a feature package | C · B |

## W. TypeScript and React

Types in TypeScript are the author's claims, and the model checks whether they lie about the data.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| W01 | A type cast hides an incompatibility | `as unknown as User`; `any` at the API boundary | M · A |
| W02 | `!` where the value can be missing | `users.find(...)!.name` | M · B |
| W03 | The type does not match the data | a field is declared required, but the code checks it for `undefined` | C · B |
| W04 | A promise without `await` and without handling | `async` inside `forEach`; a forgotten `await save()` | M · A |
| W05 | Strings instead of a union for a closed set | `status: string` compared with `"active"` | M · A |
| W06 | A set of boolean flags instead of one state | `isLoading`, `isError` and `data` allow impossible combinations | C · B |
| W07 | A truthy check drops a valid value | `if (count)`; `value \|\| fallback` | M · A |
| W08 | A React effect or state does not fit the meaning | a computed value in `useState`; an effect only to sync two states | M · B |
| W09 | A component combines fetching, logic and markup | `fetch`, a discount calculation and JSX in one component | C · B |
| W10 | Props, state or an argument are mutated | `props.items.push(...)`; `state.list.sort()` | M · A |
| W11 | The type name does not reflect its role | `IData`, `Props2`; the type `Response` describes a request | C · A |
| W12 | Interdependent fields are declared as independently optional | `error?` and `errorCode?`, which always come together | C · B |

## Y. Python

In Python nobody executes annotations and docstrings, so they disagree with the code more often than in Java.

| ID | Violation when… | Example | Context |
| --- | --- | --- | --- |
| Y01 | A type annotation disagrees with the behavior | `-> str`, but one branch returns `None` | M · A |
| Y02 | A docstring disagrees with the code | `Raises` lists an exception that is never raised | M · A |
| Y03 | A wide `except` hides errors | `except Exception: pass` around a large block | M · A |
| Y04 | A dict instead of a structure | a `dict` with fixed string keys all over the module | M · B |
| Y05 | Branches return different types | a tuple, then a value, then `None` | M · A |
| Y06 | Side effects on import | network calls or file reads at module level | F · A |
| Y07 | A construct hides the intent | `range(len(xs))`, a manual flag instead of `any`/`all` | M · A |
| Y08 | Pandas or NumPy used against their purpose | a row-by-row loop instead of a vectorized operation; a long chain without named steps | M · B |
| Y09 | A function changes global state | `global cache` inside a calculation | M · A |
| Y10 | A naming convention is broken by meaning | `_private` is used from outside; `get_report` prints but does not return | F · A |

## Go

Rules to be written during research, in the same form as the other language sections.

## Rust

Rules to be written during research, in the same form as the other language sections.

## K. Configs and infrastructure files

A config is checked as a whole file (context F). Tools such as hadolint, kubeconform and actionlint validate the schema and syntax; the model checks that the values make sense. Formats of the target stack are covered, including `Cargo.toml`, `go.mod`, `pyproject.toml` and `package.json`.

| ID | Format | Violation when… | Reliability |
| --- | --- | --- | --- |
| K01 | Spring `application.yml` | The value does not match the key name or its units: `timeout-seconds: 30000` | A |
| K02 | Spring profiles | The prod profile has debug settings: `show-sql`, DEBUG logs, all actuator endpoints open | A |
| K03 | Any config | A secret is stored in plain text instead of a reference to a variable or a vault | A |
| K04 | Profiles and environments | A key is in dev, is needed by meaning in prod, and is missing there | B |
| K05 | Maven, Gradle | A dependency is in the wrong scope; two libraries serve the same purpose | B |
| K06 | Any build file: `Cargo.toml`, `pyproject.toml`, `package.json`, Maven, Gradle, `go.mod` | SNAPSHOT, a version range, `*` or `latest` leaves a dependency version open; a comment on a dependency is out of date | A · start rule |
| K07 | `package.json` | A dependency is in the wrong section; a script does not do what its name promises | A |
| K08 | tsconfig, ESLint | A check is turned off without an explanation: `strict: false`, a rule set to `off` | A |
| K09 | Dockerfile | The layer order breaks the cache; it runs as root; the `latest` tag; a secret in `ENV` or `ARG` | A · start rule, without the layer-order sign |
| K10 | Dockerfile | `EXPOSE`, `HEALTHCHECK` or `CMD` do not match the application | B |
| K11 | docker-compose | The database is published to the outside; default passwords; data without a volume | A |
| K12 | Kubernetes | No limits and probes; a probe hits the wrong path; one replica for a critical service | B |
| K13 | Kubernetes | A secret in a ConfigMap; names, labels and selectors disagree in meaning | A |
| K14 | CI pipeline | The step name does not match the command; a deploy without a branch condition; tests with `continue-on-error` | A · start rule |
| K15 | CI pipeline | A secret goes into a log; the token has wider permissions than needed; foreign code runs with secrets | B |
| K16 | SQL migrations | The file name does not match the content; schema and data in one migration; no rollback plan | A |
| K17 | SQL schema | The column type does not fit the meaning: `is_active varchar`, `price float`, time without a zone | B |
| K18 | OpenAPI, JSON Schema, proto | A field description disagrees with its type or example; field names are inconsistent | A |
| K19 | Nginx, proxies | Timeouts and limits contradict each other or the comment | B |
| K20 | Logback, Log4j | The root level is DEBUG in prod; the pattern has no trace id | A |
| K21 | `.env.example`, README | A variable is not described; the example holds a real secret | A |
| K22 | Terraform, IaC | A resource is open to the whole world without an explanation; the resource name does not match its purpose | A |
| K23 | CMake, Makefile | A target does not do what its name promises; paths are hard-coded | A |

## Project rules and where to start

The most valuable rules are your own: team agreements that now live in people's heads and in code reviews. Write each one with the template "in such code you must not / must do X, because…" and two examples:

- Money is passed only through the `Money` type.
- A controller returns only DTOs, never an entity.
- Every event handler is idempotent.
- Every database query filters by tenant.
- Logs are written in English; texts for the user go through i18n.
- Decisions from ADRs: "for X we do not use Y".

Start with ten level-A rules on a single method, where a violation almost always means a bug: N01, D01, L01, L05, L09, C01, C06, C12, S01, T02. For tests, start with the two-file rule T17: smartsa gives the model the test and the method it tests. For config files, start with the three level-A file rules K06, K09 and K14. For a commit, start with X01; smartsa builds it in as a change rule (`scope: change`) that sees the method before and after the change and the commit messages, and does not run with no message. smartsa builds in 15 start rules: N01, D01, L01, L05, C01, C06, U02, S01, S03, T02, T17, K06, K09, K14 and X01. The built-in K09 leaves out the layer-order sign; it checks the `latest` tag, running as root and a secret in `ENV` or `ARG`.

1. Run these rules on your repository and label 50–100 hits by hand.
2. Keep the rules with precision above 70%; for the rest, rewrite the examples or the pre-filter.
3. Add groups one at a time, and repeat the measurement each time; turn on level-B rules as warnings.

Target languages: Java, Go, Rust, Python and TypeScript.
