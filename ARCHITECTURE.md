# Jacinto Architecture

Jacinto is a Spanish-only, Neovim-only fork of Harper. The engine is Rust; the
editor integration is Lua and the standard LSP protocol.

## Crates

- `jacinto-core` — the checker engine: tokenization, documents, spans, edits,
  dictionaries, spelling, and lint rules.
- `jacinto-ls` — the language server. Speaks stdio LSP and publishes diagnostics
  and code actions.
- `jacinto-cli` — a developer tool for inspecting tokens, dictionaries, and lints.
- `jacinto-dictionary-wordlist` — loads and saves user/workspace dictionaries.
- `jacinto-typst`, `jacinto-tex` — parsers for prose filetypes.
- `jacinto-pos-utils` — POS/chunking traits and legacy English models.
- `esmorph` (crates.io) — Spanish morphological analyzer and POS tagger used by
  `jacinto-core/src/pos.rs`; English Brill/Burn models are no longer used at
  runtime.

## Neovim integration

`editors/nvim` contains the `jacinto.nvim` plugin:

- `lsp/jacinto.lua` — Neovim 0.11+ LSP config, auto-discovered.
- `lua/jacinto/init.lua` — `setup()` and user commands.
- `lua/jacinto/health.lua` — `:checkhealth jacinto`.
- `tests/` — headless Neovim smoke test.

The server is started over stdio. It sends `textDocument/publishDiagnostics` and
serves `textDocument/codeAction` quick fixes plus dictionary/ignore commands.
There is no completion, hover, or formatting support.

## Dictionary pipeline

`tools/build_spanish_dictionary.py` downloads the public-domain `olea/lemarios`
lemma list and a Spanish frequency list, keeps every lemma plus the most frequent
surface forms, adds `tools/spanish_supplement.txt`, normalizes, deduplicates, and
writes `jacinto-core/dictionary.es.dict`. The frequency list is used at build time
only and is not shipped.

Spelling uses the curated dictionary plus a conservative Spanish plural fallback
(`-s`, `-es`, `-ces` → `-z`) so plurals of known lemmas are accepted without
expanding every form into the word list.

## Accentuation

`jacinto-core/src/syllables.rs` implements orthographic syllabification, stress
assignment, and written-accent placement for Spanish. It is validated against
`jacinto-core/tests/syllables/vectors.json` (570 vectors covering hiatus,
diphthongs, triphthongs, `h`, `ü`, prefixes, and disputed forms).

`jacinto-core/data/spanish_accent_lexicon.tsv` maps common unaccented forms to
their standard accented spellings. It is generated from the shipped dictionary
and the build-time frequency list by
`tools/build_spanish_accent_lexicon.py`; the generator filters out valid
unaccented lemmas so pairs such as `papa`/`papá` and `sabana`/`sábana` are not
confused. The lexicon feeds `SpanishCommonAccents` and also catches accents on
the wrong vowel (`cáido` → `caído`).

The context rules on top of the engine are:

- `SpanishStressAccent` — removes written accents the stress rules do not
  require.
- `SpanishDeTilde` — `dé` (verb) vs `de` (preposition).
- `SpanishSiTilde` — `sí` (pronoun/adverb/answer) vs `si` (conditional).
- `SpanishMasTilde` — `más` (comparative) vs `mas` (literary “but”).
- `SpanishPorQueFamily` — `por qué`, `porque`, `porqué`, and `por que`.

## Agreement

`jacinto-core/src/linting/spanish/agreement.rs` holds the shared clause helpers:
subject discovery (before and after the verb), coordinated and relative
subjects, prepositional-complement skipping, gender/number inflection, and a
conservative third-person verb number change.

A named-entity layer lives in `jacinto-core/src/names/`. It groups capitalized
sequences, acronyms, URL-like tokens and multiword names such as
`Real Academia Española` or `Estados Unidos`, and exposes reliable name spans
for `SpellCheck`, `SpanishDemonymCase`, `SpanishTitleCase` and
`SpanishMisplacedSpaces`. `SpellCheck` treats an unknown capitalized word as a
proper name and does not report it; capitalized typos are the accepted cost of
not flagging the open class of Spanish names.

A document-zone layer lives in `jacinto-core/src/zones/`. It classifies
sentences as prose, heading, table, reference, URL or foreign text, recognizes
common abbreviations and symbolic/IPA tokens, and lets rules skip material that
is not Spanish prose. It also detects quoted or parenthetical material,
deliberately starred reconstructions, hyphen chains and domain fragments.

A lexical-plausibility layer lives in `jacinto-core/src/lexicon/`. Spanish has
productive inflection, derivation and clitics, so absence from the dictionary
is not evidence of a misspelling. The layer accepts gender/number inflection,
`-mente`, `-ción`, `-ísimo`, diminutives, agent and quality suffixes, productive
prefixes, compounds, gerunds and clitic forms. It also recognizes
Latin/Italian/French/German/English orthographic signatures. `SpellCheck` only
reports a lowercase word when a correction one edit away exists; otherwise the
word is treated as a loanword, regionalism or technical term. This keeps the
checker high-precision and leaves unknown vocabulary to future lexicon growth.

The lexer also guards plural-digit forms (`1990s`) so that a word beginning with
a letter and `s` before an accented vowel (`así`, `isótopo`) is not split into
two tokens.

A shallow syntax layer lives in `jacinto-core/src/syntax/`. It builds noun,
preposition and adjective phrases, finds their heads, segments clauses, groups
coordinations and exposes `subject_of`, `modifier_target` and
`appositive_head` for agreement rules. It is deliberately shallow and abstains
when the structure is ambiguous. `jacinto-cli syntax` prints the analysis for
debugging.

The agreement rules are:

- `SpanishSubjectVerbAgreement` — explicit pronouns, noun phrases, inverted
  subjects, coordinated subjects, object relatives, long-distance subjects,
  collectives, and metonymic singular subjects.
- `SpanishPredicateAdjectiveAgreement` — predicate adjectives after `ser`,
  `estar`, `parecer`, `resultar`, including relative clauses and coordinated
  predicates.
- `SpanishParticipleAgreement` — passive and `estar` participles, while leaving
  `haber` compound tenses invariant.
- `SpanishImpersonalSeAgreement` — passive-reflexive `se` with plural/singular
  noun phrases.
- `SpanishAppositiveAgreement` — comma-set adjective appositives.
- `SpanishApocope` — `cualquier`, `gran`, `veintiún`, `cien`, `primer`,
  `algún`, `ningún`, plus feminine forms.
- `SpanishGenderSuffix` — productive gender endings such as `-ción`, `-dad`,
  `-tad`, `-umbre`, `-ie`, `-sis`, `-itis`, `-osis`, `-triz`, and Greek `-ma`.

## Verb system

`tools/build_spanish_verb_maps.py` generates compact maps from the Wiktionary
verb morphology:

- `spanish_subjunctive_map.tsv` — present indicative → present subjunctive.
- `spanish_conditional_subjunctive.tsv` — conditional → imperfect subjunctive.
- `spanish_gerund_map.tsv` — infinitive → gerund.
- `spanish_ser_estar.tsv` — `ser` form → `estar` form for the same features.
- `spanish_periphrasis.tsv` — finite auxiliary form → lemma.

The verb rules are:

- `SpanishSubjunctiveMood` — triggers such as `quiero que`, `ojalá`, `para que`,
  `antes de que`, `no creo que`, and impersonal expressions.
- `SpanishConditionalProtasis` — `Si tendría` → `Si tuviera`.
- `SpanishVerbPeriphrasis` — `voy comer` → `voy a comer`, `acabo comer` →
  `acabo de comer`, `estoy comer` → `estoy comiendo`.
- `SpanishGerundMisuse` — `es estudiando` → `está estudiando`.
- `SpanishSerEstar` — state adjectives with `ser`, professions with `estar`,
  and evaluative adverbs.
- `SpanishCliticPlacement` — `Quiero lo ver` → `Lo quiero ver`.
- `SpanishCliticDuplication` — `A mí gusta` → `A mí me gusta`.
- `SpanishImperativeClitics` — `da me lo` → `dámelo`.
- `SpanishPreteriteEndings` and `SpanishIrregularForms` — nonstandard paradigms.
- `SpanishHaberImpersonal` — `haber que` → `hay que`; existing rules cover
  `han habido`, `habían`, `hubieron`, `habemos`, and `a`/`ha` before participles.

## Prepositions, homophones and punctuation

- `SpanishPrepositionRegime` and `SpanishNominalRegime` cover verb and
  adjective/noun régime (`depende de`, `insiste en`, `capaz de`, `fiel a`).
- `SpanishPorPara`, `SpanishPlacePrepositions`, and
  `SpanishPrepositionalLocutions` cover fixed `por/para` expressions, place
  prepositions, and locutions such as `antes de que` and `en caso de que`.
- Homophone rules cover `haya/halla/allá`, `vaya/valla/baya`, `tubo/tuvo`,
  `abría/habría`, `conque/con que`, and `ahí/hay`.
- Punctuation rules cover vocative commas, enumeration commas, decimal commas,
  ordinal marks (`1.º`, `2.ª`), and ellipsis spacing.

## Capitalization and orthography

- `SpanishDemonymCase`, `SpanishSeasonCase`, and `SpanishTitleCase` lowercase
  demonyms, seasons, and common titles in the middle of a sentence.
- `SpanishAcronymCase` lowercases lexicalized acronyms such as `sida` and `ovni`
  while leaving uppercase initialisms like `ONU` alone.
- `SpanishAbbreviation` adds the missing period in `Sr`, `Ud`, and `etc`.
- `SpanishAbbreviationSpacing` fixes compound abbreviations such as `EE.UU.`
  and `nº`.
- `SpanishUnitSpacing` separates numbers from units and percent signs.
- `SpanishPrefixHyphen` removes an unnecessary hyphen after productive prefixes
  while preserving uppercase acronyms (`pro-UE`).
- `SpanishCompoundWords` separates fixed expressions such as `através` and
  `osea`.
- Accented `-mente` adverbs are covered by the generated accent lexicon and the
  common-accent rule.

## Punctuation style

- `SpanishQuoteHierarchy` switches nested quotes to the next typographic level:
  `«… “…” …»` and `“…” → ‘…’`.
- `SpanishAngleQuoteSpacing` removes spaces just inside `«»`.
- `SpanishEllipsisQuoteSpacing` removes spaces between an ellipsis and a
  quotation or citation bracket.
- `SpanishDialogueDash` normalizes `--` and spaced hyphens used as dashes to an
  em dash.
- `SpanishComplexListSemicolon` separates coordinated groups in long lists with
  a semicolon.
- `SpanishQuoteStyle` is a disabled-by-default, dialect-aware rule that suggests
  `«»` in Spain and `“”` elsewhere. It never touches source text that already
  uses smart or angle quotes, which keeps Typst and similar smart-quote parsers
  safe.
- The lexer treats ASCII quotes, smart quotes, and `«»` as quotation tokens, and
  quote matching supports nesting.

## Style and dialect

- `SpanishAnglicisms`, `SpanishWordiness`, `SpanishLightVerb`,
  `SpanishMenteStacking`, and `SpanishLongNounChain` cover style, anglicism,
  wordiness, light-verb, `-mente` stacking, and long-noun-chain issues.
- `SpanishMuletillas` flags common filler expressions such as `de hecho`,
  `en plan`, `es que` at the start of a sentence, and `pues`.
- `SpanishMisplacedSpaces` catches a character that crossed a word boundary,
  such as `Quieroh acer` → `Quiero hacer` and `N opuede serc ierto` →
  `No puede ser cierto`. It only fires when the corrected words are known and
  the joined pair is not a single known word.
- `SpanishInclusiveStyle` is an optional, disabled-by-default style-policy rule.
- `SpanishVoseo` and `SpanishLeismo` are dialect-aware: voseo is flagged only in
  the Spain profile, and leísmo only outside Spain. `SpanishLaismoLoismo` flags
  laísmo/loísmo in all variants.
- Accepted variants such as `guion/guión` and `periodo/período` are left alone.

## Regression corpus

- `jacinto-core/tests/corpus/gold/` is the zero-lint false-positive gate with a
  minimum of 10,000 words.
- `jacinto-core/tests/corpus/error/cases.tsv` drives the error corpus. Each case
  must be detected by the named rule, the correction must match exactly, and the
  corrected sentence must produce zero lints.
- `just test-corpus` runs both gates.

## Performance

- The curated dictionary is generated into `jacinto-core/data/spanish_words.bin`
  and `spanish_fst.bin` by the examples invoked from `just dictionary-es`. The
  LSP and CLI load these precompiled blobs instead of parsing and expanding the
  text dictionary at startup.
- `FstDictionary` stores a lowercase-word FST plus an indexed word/metadata
  vector. Exact lookups use the FST; fuzzy lookups use the same map with a
  Levenshtein automaton.
- `jacinto-ls` defers dictionary and linter construction until a document is
  opened. On subsequent changes it reuses the document's dictionary, ignored
  lints, and linter, and only reparses/lints the buffer.
- The release profile uses fat LTO, one codegen unit, and symbol stripping.
- `jacinto-core/examples/bench_startup.rs` is a small profiling aid for
  dictionary/LintGroup startup costs.

## Design constraints

- Spanish only; the English rule set and data have been removed.
- Neovim is the only supported surface.
- No telemetry and no network access at runtime.
- Diagnostics are configurable in the client, not forced by the server.
