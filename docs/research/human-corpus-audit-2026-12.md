# Human corpus audit — December 2026

## Goal

Measure Jacinto's diagnostics against prose that people actually wrote, not
against constructed test sentences, and fix the most misleading rule.

## Sources

A one-off sample of 1,004 sentences (18,440 words) was collected from:

- Spanish Stack Overflow questions (`api.stackexchange.com`, `site=es.stackoverflow`)
- BBC Mundo RSS descriptions
- Hipertextual RSS article bodies

Reddit's public JSON endpoint returned HTTP 403 without authentication, so it was
not used. Sentences were split from paragraphs, code blocks and markup were
removed, and each sentence was linted in its own document so that one sentence
could not influence the next.

The raw sample is intentionally **not** committed: it is third-party text and
would make the clean-prose corpus non-reproducible. This note records the
aggregate findings and the regression cases that were kept.

## Findings before the change

Of 1,671 diagnostics:

| Rule | Count |
| --- | ---: |
| `SpellCheck` | 998 |
| `Spaces` | 128 |
| `SpanishSubjectVerbAgreement` | 116 |
| `SpanishStressAccent` | 102 |
| `SpanishMisplacedSpaces` | 50 |
| `SpanishCommonAccents` | 39 |
| `SpanishAdjectiveAgreement` | 34 |
| `SpanishDeterminerAgreement` | 24 |

`SpellCheck` mostly flagged technical terms, product names, and English
identifiers. That is expected for Stack Overflow text and is not evidence of a
grammar bug.

`SpanishSubjectVerbAgreement` was the clear outlier. Manual review found that
almost all 116 hits were false positives. Recurring causes:

- A distant or prepositional noun was chosen instead of the real subject
  (`La cirugía ... en pacientes ... están`).
- Proper names and acronyms were guessed to be plural because they end in `-s`
  (`Santos`, `Studios`, `Awards`) or singular for the same reason.
- Object relative clauses were read as subject relatives
  (`revelaciones que realizó ...`).
- Adverbial and fronted phrases were read as subjects
  (`En solo dos semanas llegará ...`).
- Coordinated appositions were forced to plural
  (`La escritora y activista ... cree`).
- First/third-person syncretic forms were treated as person errors
  (`Yo esperaría ...`).

## Change

`SpanishSubjectVerbAgreement` now parses only a local noun phrase before the
verb instead of scanning backwards up to 14 words. It:

- stops at punctuation, finite verbs, non-`de` prepositions, and conjunctions;
- treats `de` complements as part of the noun phrase and resets determiner
  agreement at each `de` boundary;
- reads number from the nearest head determiner, falling back to dictionary
  number;
- treats proper names as singular unless the dictionary gives another number;
- accepts `y` coordination only when both sides are nominal, and keeps a single
  determiner plus coordinated nouns singular (apposition);
- crosses `que` only for linking verbs, and only when the verb has no explicit
  postverbal subject;
- does not treat `ser`, `estar`, `parecer`, or `resultar` as inverted-subject
  verbs, because their postverbal noun is usually a predicate;
- skips person mismatches for `-ía` forms, where first and third person
  singular are identical.

`SpanishGustarAgreement` now also covers `sorprender`, including the original
report (`Cada día me sorprende más los límites`), and shares its verb table with
the subject-verb rule.

## Findings after the change

On the same sample, `SpanishSubjectVerbAgreement` fell from 116 diagnostics to
4. Two were true positives:

- `¿Qué consideraciones debería tener en cuenta?` → `deberían`
- `Acá importan un archivo.` → `importa`

Two remained false positives:

- `¿Cuál de las siguientes comparaciones es ...?` (interrogative pronoun subject)
- `... solo algunos salen ...` (tokenization/English-token artefact)

Further precision work should focus on interrogative pronouns and on the
adjective/determiner rules, which also showed false positives around English
tokens and technical names. False positives are worse than missed lints here, so
the rule was deliberately narrowed rather than extended.

## Regression cases

The false-positive categories above are covered in
`jacinto-core/src/linting/spanish/subject_verb_agreement.rs`.


## FineWeb-2 spot check

A second, smaller spot check used three FineWeb-2 `spa_Latn` shards
(`000_00000`, `002_00007`, `004_00008`) and a balanced 3,000-sentence sample
(1,000 per shard). The full Spanish subset is roughly 638 GB; downloading all of
it is unnecessary for rule iteration.

Before the spot-check fixes, the grammar-relevant counts were:

| Rule | Count |
| --- | ---: |
| `SpanishAdjectiveAgreement` | 107 |
| `SpanishDeterminerAgreement` | 80 |
| `SpanishSubjectVerbAgreement` | 76 |

The fixes from this pass were deliberately conservative:

- adjective agreement now ignores past participles, hyphenated compounds, and
  adjectives that agree with the noun on their other side
  (`la campaña Pequeños cambios`);
- ambiguous borrowings such as `app`, `web`, `demo`, `review`, and `sauna` are
  skipped;
- determiner agreement skips capitalized nouns, foreign borrowings, and
  ambiguous day names;
- subject-verb agreement stops at the determiner that opens the subject noun
  phrase, skips coordinated nouns with a single determiner when the reading is
  ambiguous, and stops at non-`de` prepositions.

On the same 3,000 sentences:

| Rule | Before | After |
| --- | ---: | ---: |
| `SpanishAdjectiveAgreement` | 107 | 77 |
| `SpanishDeterminerAgreement` | 80 | 58 |
| `SpanishSubjectVerbAgreement` | 76 | 75 |
| Total diagnostics | 3,990 | 3,937 |

The remaining volume is dominated by `SpellCheck` on names, technical terms and
English identifiers, which is expected for web text. The next iteration should
sample by rule rather than by corpus size: take the remaining adjective,
determiner, appositive and participle clusters, label 50–100 examples per rule,
and fix only the categories with a clear false-positive mechanism.

## Spell-check precision pass (10-article Wikipedia sample)

`SpellCheck` was the largest false-positive cluster: 638 reports on the same
10 Spanish Wikipedia articles, dominated by proper names, Latin/Italian titles,
English loanwords, Nahuatl and Mexican regionalisms, taxonomic epithets and
phonetic notation.

The pass added four layers rather than word-by-word exceptions:

- unknown capitalized words are treated as proper names;
- quoted, parenthetical, hyphenated, starred and domain-fragment contexts are
  skipped;
- a lexical-plausibility layer accepts productive Spanish inflection,
  derivation, compounds, gerunds and clitic forms;
- a report requires a correction one edit away; otherwise the token is treated
  as unknown vocabulary, not a demonstrable misspelling.

The pass also fixed a lexer bug: `lex_plural_digit` matched any word whose second
character was `s` followed by a non-ASCII letter, splitting `así`, `usó`,
`esófago` and `isótopo` into two tokens.

Result on the 10 articles:

| Metric | Before | After |
| --- | ---: | ---: |
| `SpellCheck` reports | 638 | 5 |
| Total reports | 1,291 | 668 |

All five remaining `SpellCheck` reports are genuine errors in the source text:
`difunfir` → `difundir`, `concumir` → `consumir`, `musíca` → `música`,
`méxicana` → `mexicana`, and `cósidos` → `cosidos`. The false-positive count for
this rule on this sample is zero.

## Fresh corpus from the Wikipedia dump (December 2026)

The first 10-article sample was retired to avoid tuning against the same texts.
The replacement corpus comes from `eswiki-latest-pages-articles6.xml-p8794873p10294872.bz2`
(733 MB, from the public Spanish Wikipedia dump), converted with pandoc and
cleaned of templates, tables, references and image captions. The 10 articles are
listed in `/tmp/opencode/wikipedia-jacinto/manifest.json`.

| Metric | Value |
| --- | ---: |
| Articles | 10 |
| Characters | ~165,000 |
| Total diagnostics | 192 |
| `SpellCheck` | 0 |

This pass also fixed two false-positive mechanisms found on the new texts:

- `SpellCheck` was flagging accented finite verb forms (`archivó`, `recaudó`,
  `anticipaba`, `especializó`, `tituló`) and agent nouns (`impulsora`,
  `agregador`). The lexical layer now recognizes these compositionally.
- `SpanishMisplacedSpaces` was flagging valid pairs such as `colocarlos en`
  because shifting the final `s` produced `colocarlo sen`. The rule now checks
  whether both fragments are already plausible Spanish forms, including clitics
  and inflections.

The remaining diagnostics are dominated by style/typography policy
(`LongSentences` 35, `NumericRangeEnDash` 28, `SpanishPrefixHyphen` 8,
`SpanishUnitSpacing` 8, `SpanishDecimalComma` 6), foreign titles and proper
names (`SpanishCommonAccents` 17), and residual POS/attachment ambiguity
(`SpanishAdjectiveAgreement` 16, `SpanishSubjectVerbAgreement` 7,
`SpanishDeterminerAgreement` 7). The syntax cluster is mostly false positives
on common-gender nouns, predicate adjectives, postverbal subjects and copula +
infinitive predicates.
