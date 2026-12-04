# Jacinto Spanish Rule Catalogue

**Research report — 2026-12-04**

**Scope:** a prioritized taxonomy of Spanish grammar, style, spelling and
orthography rules for Jacinto, the Spanish-only, Neovim-first fork of Harper.
The target is Harper-level breadth without importing English rules or copying
proprietary rule text.

**Method:** the report is based on the current `jacinto-core` rule engine and
dictionary metadata, the 32 tracked Spanish rules in
`jacinto-core/src/linting/spanish/`, the nominal morphology pipeline
(`tools/spanish_nominals.tsv`), the clean-corpus gate in
`jacinto-core/tests/corpus.rs`, and public reference works from the RAE/ASALE
and FundéuRAE. All examples and descriptions below are original.

---

## 1. Executive summary

The brief describes 19 Spanish rules. At commit `6da9bfae` the tree has
**32 tracked Spanish rules**, and the count is still moving. The 19-rule figure
is far behind; this catalogue uses the 32-rule snapshot as the baseline so it
does not propose work that already exists.

The catalogue contains **173 rules**: **57 P0**, **57 P1** and
**59 P2**. Of these, **145 are net-new**, **22 extend an existing
rule**, and **6 already exist and are listed only for completeness**.
That is enough net-new coverage to take Jacinto from 32 rules to
Harper-scale breadth while keeping the Spanish-only scope.

The highest-leverage sequence is:

1. **Ship the deterministic, lexicon-backed rules first.** Tilde diacrítica,
   homophones, punctuation, capitalization, apocope and irregular verb forms
   give visible coverage quickly and are safe to test.
2. **The nominal morphology base is now broad; the next bottleneck is verbs
   and syntax.** The dictionary has 10,243 flagged entries, built from the hand-curated
   seed plus 11,342 nominal surfaces in `tools/spanish_nominals.tsv` (6,765
   noun surfaces from 3,371 lemmas; 4,577 adjective surfaces from 1,359 lemmas;
   conflicts dropped).
   Agreement can now target real vocabulary, but verb paradigms, predicate
   agreement and Spanish POS tagging are still missing.
3. **Do not trust the current POS tagger for Spanish.** `Document::parse`
   applies the English Brill tagger to Spanish tokens. Rules that need POS must
   wait for a Spanish tagger or use closed-class word lists and local syntax.
4. **Treat style and regional rules as suggestions, not errors.** Anglicisms,
   lexical regionalisms and "en base a" are register choices; flagging them as
   grammar errors will generate false positives and erode trust.

### 1.1 Priority definitions

| Tier | Meaning | Default state |
|---|---|---|
| **P0** | Everyday errors; high frequency; low or medium false-positive risk; high visibility. | On by default. |
| **P1** | Common errors; need some context, metadata or a closed lexical list. | On by default after tests. |
| **P2** | Style, long-tail, regional or high-ambiguity rules. | Off by default or suggestion-only; opt-in per project. |

### 1.2 Category codes

`ACC` accentuation · `AGR` agreement · `VER` verbs · `PRE` prepositions ·
`HOM` homophones · `PUN` punctuation · `CAP` capitalization · `STY` style ·
`REG` regional · `ORT` orthography · `ANG` anglicism (style).

---

## 2. Where Jacinto stands today

### 2.1 Existing Spanish rules

Snapshot: commit `6da9bfae`. The working tree is already adding Spanish verb
morphology, so the counts below will move.

| # | Rule | Current coverage | Main gap |
|---|---|---|---|
| 1 | SpanishAdjectiveAgreement | Adjacent and prenominal noun + adjective agreement using dictionary gender/number. | 1,359 adjective lemmas are available; the rule still only sees adjacent/prenominal pairs, so predicate adjectives and invariable adjectives remain gaps. |
| 2 | SpanishAunNo | `aun no` + 48 common verbs → `aún no`. | Only the `aun no` frame; other `aun`/`aún` contexts are uncovered. |
| 3 | SpanishCliticOrder | `lo me` → `me lo` and the other object + indirect orders. | Does not cover `le lo` → `se lo`, enclitic orders, or `me se` (separate rule). |
| 4 | SpanishClosingMarks | Closes `¿...` with `?` and `¡...` with `!`. | No mixed marks (`¿¡...!?`) and no quoted-question handling. |
| 5 | SpanishContractions | `a el` → `al`, `de el` → `del`. | Complete for the two Spanish contractions. |
| 6 | SpanishDequeismo | 20 cognition/speech verbs (120 forms) + `de que` → `que`. | No copular (`parece de que`, `es posible de que`) or subject-clause cases; no `a medida de que` family. |
| 7 | SpanishDeterminerAgreement | Articles + noun agreement using dictionary metadata. | 3,371 noun lemmas are available; the rule only covers articles, so demonstratives and quantifiers remain gaps. |
| 8 | SpanishEchoHecho | `un/el/... echo` → `hecho`; `de echo` → `hecho`. | No `estar echo`, no `echo` vs `hecho` outside the determiner frames. |
| 9 | SpanishElAgua | `la/una` + 19 feminine a-tónica nouns → `el/un`. | No plural (`las aguas`), no `arte/artes`, no adjective agreement. |
| 10 | SpanishFeminineExceptions | Feminine `-o` nouns that take `la`. | Small curated list (7 nouns); no productive suffix rules. |
| 11 | SpanishHabemos | `habemos` → `hemos`. | Only first-person plural; does not complete the impersonal paradigm. |
| 12 | SpanishHaberSi | `haber si/ver` → `a ver si/ver`. | One direction only; no `a ver` vs `haber` in other frames. |
| 13 | SpanishHabianImpersonal | `habían` + quantifier → `había`. | Imperfect only; no `han habido`; `hubieron` is separate. |
| 14 | SpanishHaParticiple | `a` + past participle → `ha` + participle. | Does not cover `a`/`ha` outside the participle list or the reverse direction. |
| 15 | SpanishHayAhi | `hay` + locative verb → `ahí` + verb. | No `ahí muchos` → `hay muchos`; no `ay` interjection. |
| 16 | SpanishHubieron | `hubieron` → `hubo`. | Preterite only; no compound `han habido`. |
| 17 | SpanishInterrogativeAccents | Accents interrogatives immediately after `¿`/`¡`. | No indirect questions (`No sé que hacer`). |
| 18 | SpanishLanguageCase | Lowercases 17 language names mid-sentence. | No demonyms/nationalities; fixed list. |
| 19 | SpanishMasculineExceptions | Masculine `-a` nouns that take `el`. | Small curated list (28 nouns); no productive Greek `-ma` rule. |
| 20 | SpanishMiAccent | `mí` after selected prepositions. | Only selected followers; no general pronoun/preposition model. |
| 21 | SpanishMonthDayCase | Lowercases months and weekdays mid-sentence. | Complete for months/days; no seasons. |
| 22 | SpanishOpeningMarks | Adds `¿`/`¡` when a sentence has a closing mark and no opening mark. | No mixed marks, no quoted questions. |
| 23 | SpanishPorqueQuestion | `¿Porque...?` → `¿Por qué...?`. | Direct questions only; no `porqué` noun or `por que` relative. |
| 24 | SpanishPrepositionRegime | 12 high-confidence verb + wrong preposition pairs. | Small list; no `insistir que`, `confiar que`, `fijarse que`, `tratar que`. |
| 25 | SpanishPronounOrder | `me se` → `se me` and variants. | Only `me/te/nos/os + se`; no `le/les + lo/la` → `se lo`. |
| 26 | SpanishQueismo | 11 phrase groups (51 surface forms) + `que` → `de que`. | No regimen verbs, no `a pesar que`/`antes que` family. |
| 27 | SpanishRedundancy | 18 redundant phrases: `subir arriba`, `más mejor`, `muy óptimo`, etc. | Closed list; no productive pleonasm detector; more style cases remain. |
| 28 | SpanishSeQue | `se que` / `no se que` → `sé que`. | Sentence-initial frames only; no general `sé`/`se`. |
| 29 | SpanishSiMismo | `si mismo` and `entre si` → `sí`. | No `por sí`, `para sí`, `de por sí`, `consigo`. |
| 30 | SpanishSinoSiNo | `sino` + verb → `si no` + verb. | Limited context; no `sino` vs `si no` in other frames. |
| 31 | SpanishTeTilde | `un/el/este/... te` and `tomar/beber te` → `té`. | Fixed frames only; no general `té`/`te`. |
| 32 | SpanishTuAccent | `tu` + 49 second-person verbs → `tú`. | Fixed verb list; no general pronoun/preposition model. |

**Immediate observations**

- The existing set is strongest on **closed paradigm** errors: `habemos`,
  `habían`, `hubieron`, `a el`/`de el`, `me se`, `si mismo`, `sino` + verb.
- It is weakest on **syntax and verb morphology**: nominal metadata is now
  broad (10,243 flagged entries), but adjective/determiner agreement only sees
  adjacent/prenominal pairs, and there is no Spanish verb paradigm or reliable
  POS tagger.
- It covers **direct** interrogative accents but not **indirect** ones.
- It covers one slice of `aun no` but not the wider `aun`/`aún` contrast.
- It covers one direction of `a ver`/`haber` but not the reverse or the wider
  homophone family.
- The newest rules cover closing marks, `echo`/`hecho`, `hay`/`ahí`,
  redundancy and `ha` + participle. They are marked `Extend` or `Exists` in the
  catalogue; do not re-implement them.
- `SpanishOpeningMarks`, `SpanishClosingMarks`, `SpanishMonthDayCase` and
  `SpanishLanguageCase` already cover several of the most visible
  capitalization/punctuation rules. The catalogue marks these `Extend` or
  `Exists` and focuses on their gaps.

### 2.2 Engine capabilities

- **Weir** (`jacinto-core/src/weir/`) supports word, sequence, alternation,
  filter, negation, punctuation and UPOS nodes, plus `becomes`, `strategy`,
  `kind`, `scope`, `description`, `message`, `test` and `allows`. It has no
  capture groups, morphology or agreement. `MapPhraseLinter` already compiles
  Weir expressions through `weir_expr_to_expr`.
- **`ExprLinter`** supports chunk- or sentence-scoped rules and
  `match_to_lint_with_context` for the surrounding tokens (the full before/after
  slices within the chunk).
- **`LintGroup`** registers Spanish rules only when the dialect language is
  Spanish, and `default_config.json` controls per-rule enablement.
- **`LintKind`** already has the right vocabulary: `Agreement`, `Capitalization`,
  `Grammar`, `Punctuation`, `Redundancy`, `Regionalism`, `Style`, `Spelling`,
  `Typo`, `Usage`, `WordChoice`, `WordOrder`.
- **No Spanish syllabification** exists in the tree. Accentuation rules must
  start from a curated lexicon; a syllabifier is a later generalization.
- **No Spanish POS tagger** is wired. The `pos_tag` field is populated by the
  English Brill model and is not reliable for Spanish. Do not build rules on it
  until it is replaced or supplemented.

### 2.3 Data constraints

Figures are the `6da9bfae` snapshot; the working tree is adding verb data.

| Asset | Current state | Consequence |
|---|---|---|
| Dictionary | 123,630 entries | Good spelling coverage; nominal morphology is now broad. |
| Gender/number metadata | 10,243 flagged entries from the hand-curated seed + 11,342 nominal surfaces: 6,765 noun surfaces (3,371 lemmas) + 4,577 adjective surfaces (1,359 lemmas) from kaikki; conflicts dropped | Agreement can target real vocabulary; predicate and quantifier rules still need syntax. |
| Verb metadata | `VerbData` has linking/auxiliary flags, no Spanish person/tense/mood paradigm | Conjugation rules need a new Spanish verb table. |
| POS tagger | English Brill model applied to Spanish | `pos_tag` is unusable for Spanish agreement/subjunctive rules. |
| Syllabification | None | Accentuation needs a lexicon or a new syllabifier. |
| Clean corpus | 4 gold files, 329 words, zero-lint gate | Small; grow it by dialect and register before adding a rule set this large. |
| Dialects | `Spain`, `Mexico`, `Argentina` | Regional rules can be gated; do not flag variants as errors. |

---

## 3. Taxonomy at a glance

| Category | P0 | P1 | P2 | Total |
|---|---:|---:|---:|---:|
| Accentuation | 19 | 6 | 3 | 28 |
| Agreement | 9 | 8 | 4 | 21 |
| Verbs | 9 | 13 | 8 | 30 |
| Prepositions | 6 | 8 | 4 | 18 |
| Homophones | 6 | 6 | 4 | 16 |
| Punctuation | 5 | 6 | 4 | 15 |
| Capitalization | 3 | 4 | 5 | 12 |
| Style | 0 | 3 | 7 | 10 |
| Regional | 0 | 3 | 5 | 8 |
| Orthography | 0 | 0 | 5 | 5 |
| Style (anglicism) | 0 | 0 | 10 | 10 |
| **Total** | **57** | **57** | **59** | **173** |

**Reading the counts:** P0 is deliberately front-loaded with accentuation and
agreement because those errors are the most visible. P2 carries most of the
style, regional and anglicism long tail, where a checker should suggest rather
than correct.

---

## 4. Catalogue

**Legend for `Needs`:** `—` none; `Morfología` gender/number/verb metadata;
`POS` part-of-speech or closed-class tagging; `Silabificación` syllable
structure; combinations mean both are required.

**Legend for `Impl.`:** `Weir` = fixed phrase/word patterns expressible in the
current Weir AST; `Expr` = `SequenceExpr`/`ExprMap`/word sets without full
syntax; `Ctx` = custom `Linter` or `match_to_lint_with_context`, a Spanish
tagger, or a syntactic/agreement model. `+léxico` means a curated word list is
part of the implementation.

**Legend for `Status`:** `New` = net-new; `Extend` = build on an existing rule;
`Exists` = already implemented, listed for completeness.

**Frequency labels:** `Alta`/`Media`/`Baja` are qualitative triage labels, not
corpus counts. Validate them against CORPES or a project corpus before setting
defaults.

**Rule IDs:** `P{tier}-{category}-{nn}` are catalogue identifiers for tracking
and test names, not necessarily the final `default_config.json` keys.

### 4.1 P0 — Everyday errors

#### Accentuation

> **Status (2026-12):** P0-ACC-01 through P0-ACC-19 and P1-ACC-01 through
> P1-ACC-06 are implemented. The general engine lives in
> `jacinto-core/src/syllables.rs`; lexical accents come from the generated
> `jacinto-core/data/spanish_accent_lexicon.tsv`. `guion`/`guión` is treated as
> an accepted variant rather than an error.

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P0-ACC-01` | ACC | él vs el (pronombre vs artículo) | Él libro es nuevo. → El libro es nuevo. | Alta. Un acento de más o de menos en un monosílabo es muy visible. | Bajo: exige un sustantivo tras el artículo o un verbo tras el pronombre. | — | Expr | New |
| `P0-ACC-02` | ACC | tú vs tu (pronombre vs posesivo) | Tu eres mi amigo. → Tú eres mi amigo. | Alta. Error típico de mensajes y redes. | Bajo: el verbo en segunda persona desambigua. | Morfología/POS | Expr | New |
| `P0-ACC-03` | ACC | mí vs mi (pronombre vs posesivo) | A mi me gusta el café. → A mí me gusta el café. | Alta. Contexto preposicional muy estable. | Bajo: preposición antes del pronombre. | — | Weir/Expr | New |
| `P0-ACC-04` | ACC | sé vs se (verbo saber vs pronombre) | Yo se la respuesta. → Yo sé la respuesta. | Alta. Muy visible y frecuente. | Medio: «se» tiene varios usos gramaticales. | POS | Expr | Extend |
| `P0-ACC-05` | ACC | dé vs de (subjuntivo vs preposición) | Espero que me de el libro. → Espero que me dé el libro. | Alta. Frecuente en peticiones y subjuntivo. | Medio: hace falta un disparador de subjuntivo. | Morfología/POS | Ctx | New |
| `P0-ACC-06` | ACC | té vs te (bebida vs pronombre) | Quiero un te. → Quiero un té. | Media. Contexto fijo y fácil. | Bajo: determinante + sustantivo. | — | Weir/Expr | New |
| `P0-ACC-07` | ACC | sí vs si (afirmación/reflexivo vs condicional) | Dijo que si. → Dijo que sí. | Alta. Respuesta/reflexivo frente a condicional. | Medio: «si» condicional es muy común. | POS | Expr | New |
| `P0-ACC-08` | ACC | más vs mas (comparativo vs conjunción) | Quiero mas café. → Quiero más café. | Alta. «mas» literario es raro. | Bajo/Medio: «mas» conjunción literaria. | — | Expr | New |
| `P0-ACC-09` | ACC | aún vs aun (todavía vs incluso) | Aun no ha llegado. → Aún no ha llegado. | Alta. Cambia el significado. | Medio: «aun» = incluso/siquiera. | POS/contexto | Ctx | Extend |
| `P0-ACC-10` | ACC | qué vs que en pregunta indirecta | No sé que hacer. → No sé qué hacer. | Muy alta. Acento interrogativo en pregunta indirecta. | Bajo: verbo de duda/pregunta antes de «que». | POS | Expr | New |
| `P0-ACC-11` | ACC | cómo vs como en pregunta indirecta | No importa como lo hagas. → No importa cómo lo hagas. | Alta. «como» también es comparativo/causal. | Medio: varias funciones de «como». | POS | Ctx | New |
| `P0-ACC-12` | ACC | dónde vs donde en pregunta indirecta | Le pregunté donde vivía. → Le pregunté dónde vivía. | Alta. Contexto de verbo interrogativo. | Bajo. | POS | Expr | New |
| `P0-ACC-13` | ACC | cuándo vs cuando en pregunta indirecta | Dime cuando vienes. → Dime cuándo vienes. | Alta. «cuando» también es temporal. | Medio: «cuando» temporal. | POS | Ctx | New |
| `P0-ACC-14` | ACC | cuál, quién y cuánto en pregunta indirecta | No sé cual elegir. Pregúntale quien es. Mira cuanto ha crecido. → No sé cuál elegir. Pregúntale quién es. Mira cuánto ha crecido. | Alta. Misma familia de interrogativos. | Bajo/Medio: usos relativos. | POS | Expr/Ctx | New |
| `P0-ACC-15` | ACC | por qué, porque, porqué y por que | ¿Porque no vienes? No sé el porque. El motivo porqué. → ¿Por qué no vienes? No sé el porqué. El motivo por que. | Muy alta. Cuatro formas confundidas a diario. | Medio: cuatro formas y contexto. | POS | Ctx | Extend |
| `P0-ACC-16` | ACC | agudas sin tilde (léxico) | tambien, despues, ademas, quizas, cancion, pais → también, después, además, quizás, canción, país | Alta. La tilde es el error ortográfico más visible. | Bajo con lista curada; alto con reglas ingenuas. | Silabificación/léxico | Expr+léxico | New |
| `P0-ACC-17` | ACC | llanas sin tilde (léxico) | arbol, lapiz, facil, movil, util → árbol, lápiz, fácil, móvil, útil | Alta. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | New |
| `P0-ACC-18` | ACC | esdrújulas sin tilde (léxico) | medico, telefono, musica, pagina → médico, teléfono, música, página | Alta. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | New |
| `P0-ACC-19` | ACC | hiatos sin tilde (léxico) | baul, oido, caida, leido, reir, sonreir → baúl, oído, caída, leído, reír, sonreír | Alta. El hablante tiende a diptongar. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | New |

#### Agreement

> **Status (2026-12):** implemented in the agreement block:
> `SpanishSubjectVerbAgreement`, `SpanishPredicateAdjectiveAgreement`,
> `SpanishParticipleAgreement`, `SpanishImpersonalSeAgreement`,
> `SpanishAppositiveAgreement`, `SpanishApocope`, and
> `SpanishGenderSuffix`. The catalogue entries below remain as the detailed
> specification.

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P0-AGR-01` | AGR | concordancia sujeto-verbo | Los niños juega en el parque. → Los niños juegan en el parque. | Muy alta. Núcleo de la gramática. | Medio: sujetos coordinados, colectivos e inversión. | Morfología/POS | Ctx | New |
| `P0-AGR-02` | AGR | la gente + verbo singular | La gente piensan que es fácil. → La gente piensa que es fácil. | Alta. «gente» es singular. | Bajo. | Morfología | Expr | New |
| `P0-AGR-03` | AGR | colectivo + verbo | El equipo ganaron el partido. → El equipo ganó el partido. | Alta en noticias y deportes. | Medio: algunos colectivos admiten plural; dialecto. | Morfología/POS | Ctx | New |
| `P0-AGR-04` | AGR | se impersonal + sustantivo plural | Se vende casas. → Se venden casas. | Alta. Muy común en anuncios. | Medio: «se» pasivo/impersonal. | POS | Ctx | New |
| `P0-AGR-05` | AGR | han habido → ha habido | Han habido muchos problemas. → Ha habido muchos problemas. | Alta. «haber» impersonal va siempre en singular. | Bajo. | — | Weir/Expr | New |
| `P0-AGR-06` | AGR | pronombre + verbo incoherentes | Yo son médico. Tú soy amable. Ustedes es bienvenido. → Yo soy médico. Tú eres amable. Ustedes son bienvenidos. | Alta en escritura de aprendizaje. | Bajo: pronombre y verbo adyacentes. | Morfología | Expr | New |
| `P0-AGR-07` | AGR | concordancia de cuantificadores | Mucho gente vino. Poco personas. → Mucha gente vino. Pocas personas. | Alta. El cuantificador concuerda con el sustantivo. | Medio: «mucho» puede ser adverbio. | Morfología/POS | Expr | New |
| `P0-AGR-08` | AGR | apócope (cualquier, gran, veintiún, cien, primer, tercer, algún, ningún) | Cualquiera persona. Grande hombre. Veintiuno libros. Ciento libros. Primero día. Tercero año. Alguno problema. Ninguno problema. → Cualquier persona. Gran hombre. Veintiún libros. Cien libros. Primer día. Tercer año. Algún problema. Ningún problema. | Alta. La apócope es un patrón central. | Bajo/Medio: «grande» predicativo; «cien» vs «ciento». | Morfología/POS | Expr | New |
| `P0-AGR-09` | AGR | concordancia de gustar y verbos de afección | Me gusta las manzanas. Le encanta los libros. Nos duele las piernas. → Me gustan las manzanas. Le encantan los libros. Nos duelen las piernas. | Alta. Error muy frecuente con gustar, encantar, doler, interesar y faltar. | Medio: el sujeto va pospuesto y puede ser singular o infinitivo. | Morfología/POS | Ctx | New |

#### Verbs

> **Status (2026-12):** implemented in the verb block:
> `SpanishSubjunctiveMood`, `SpanishConditionalProtasis`,
> `SpanishVerbPeriphrasis`, `SpanishGerundMisuse`, `SpanishSerEstar`,
> `SpanishCliticPlacement`, `SpanishCliticDuplication`,
> `SpanishImperativeClitics`, `SpanishPreteriteEndings`,
> `SpanishIrregularForms`, and `SpanishHaberImpersonal`. The catalogue entries
> remain as the detailed specification and long-tail backlog.

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P0-VER-01` | VER | presente irregular (sabo, cabo, haiga) | Yo sabo. Yo cabo. Yo haiga terminado. → Yo sé. Yo quepo. Yo haya terminado. | Media. Común en habla infantil/informal. | Bajo: formas exactas. | Morfología | Weir | New |
| `P0-VER-02` | VER | pretérito irregular (andé, tení, hacé, dijé, vini, poní, quisi, conducí, satisfací, satisfació) | Ayer andé. Yo tení. Yo hacé. Yo dijé. Yo vini. Yo poní. Yo quisi. Yo conducí. Yo satisfací. Él satisfació. → Ayer anduve. Yo tuve. Yo hice. Yo dije. Yo vine. Yo puse. Yo quise. Yo conduje. Yo satisfice. Él satisfizo. | Media. Los pretéritos fuertes son un hueco de paradigma. | Bajo: formas exactas. | Morfología | Weir | New |
| `P0-VER-03` | VER | participios irregulares (rompido, escribido, abrido, ponido, hacido, dicido, morido, volvido) | He rompido. He escribido. He abrido. He ponido. He hacido. He dicido. Ha morido. He volvido. → He roto. He escrito. He abierto. He puesto. He hecho. He dicho. Ha muerto. He vuelto. | Media. Muy visible en escritura infantil/informal. | Bajo: formas exactas. | Morfología | Weir | New |
| `P0-VER-04` | VER | segunda persona -stes (dijistes, vinistes, cantastes, comistes, fuistes, hicistes, hablastes, hubistes) | Tú dijistes. Tú vinistes. Tú cantastes. Tú comistes. Tú fuistes. Tú hicistes. Tú hablastes. Tú hubistes. → Tú dijiste. Tú viniste. Tú cantaste. Tú comiste. Tú fuiste. Tú hiciste. Tú hablaste. Tú hubiste. | Alta en escritura informal; estigmatizado. | Bajo: formas exactas. | Morfología | Weir | New |
| `P0-VER-05` | VER | tercera persona -ieron (dijieron, trajieron) | Ellos dijieron. Ellos trajieron. → Ellos dijeron. Ellos trajeron. | Media. Error analógico. | Bajo. | Morfología | Weir | New |
| `P0-VER-06` | VER | imperativos homófonos (has/haz, ves/ve) | Has la tarea. Ves al mercado. → Haz la tarea. Ve al mercado. | Alta. «has» y «ves» son verbos frecuentes. | Medio: «has» auxiliar; «ves» de ver. | POS | Expr | New |
| `P0-VER-07` | VER | tilde en imperativos con enclíticos (dámelo, cómpralo) | Damelo. Compralo. → Dámelo. Cómpralo. | Media. Imperativos con enclíticos. | Bajo. | Morfología | Weir | New |
| `P0-VER-08` | VER | perífrasis con «a» (voy hacer, empezar hacer, aprender hacer) | Voy hacer la cena. Empecé hacer ejercicio. Aprendí hacer pan. → Voy a hacer la cena. Empecé a hacer ejercicio. Aprendí a hacer pan. | Alta. Omisión muy común. | Bajo: auxiliar + infinitivo. | POS | Expr | New |
| `P0-VER-09` | VER | condicional en la prótasis (si tendría, si habría) | Si tendría dinero, viajaría. Si habría sabido, habría venido. → Si tuviera dinero, viajaría. Si hubiera sabido, habría venido. | Alta. Estigmatizado en registro cuidado. | Bajo: «si» + condicional. | POS | Ctx | New |

#### Prepositions

> **Status (2026-12):** implemented: verb and nominal régime, core `por/para`
> and place prepositions, prepositional locutions (including inverse
> dequeísmo), and regime queísmo (`insiste que` → `insiste en que`).

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P0-PRE-01` | PRE | dequeísmo (parece de que, es posible de que, me alegra de que) | Parece de que va a llover. Es posible de que venga. Me alegra de que estés bien. → Parece que va a llover. Es posible que venga. Me alegra que estés bien. | Alta. Muy estigmatizado en registro culto. | Bajo/Medio: algunos verbos sí rigen «de». | POS | Ctx | Extend |
| `P0-PRE-02` | PRE | queísmo (me alegro que, me acuerdo que, me olvidé que) | Me alegro que hayas venido. Me acuerdo que era martes. Me olvidé que tenía que llamar. → Me alegro de que hayas venido. Me acuerdo de que era martes. Me olvidé de que tenía que llamar. | Alta. Frecuente y menos estigmatizado que el dequeísmo. | Bajo: verbo pronominal + «de». | POS | Expr/Ctx | Extend |
| `P0-PRE-03` | PRE | queísmo con verbos de régimen (insistir que, confiar que, fijarse que, tratar que) | Insistió que fuéramos. Confío que salga bien. Se fijó que faltaba algo. Trato que estés cómodo. → Insistió en que fuéramos. Confío en que salga bien. Se fijó en que faltaba algo. Trato de que estés cómodo. | Alta. Se omite la preposición de régimen. | Bajo/Medio: algunos verbos admiten ambas construcciones. | POS | Ctx | Extend |
| `P0-PRE-04` | PRE | a pesar que, antes que, después que, en caso que | A pesar que llovía, salimos. Antes que llegues, avísame. Después que cenes, llámame. En caso que vengas, avisa. → A pesar de que llovía, salimos. Antes de que llegues, avísame. Después de que cenes, llámame. En caso de que vengas, avisa. | Alta. Locución conjuntiva + «de» fija. | Bajo: patrones exactos. | POS | Weir/Expr | New |
| `P0-PRE-05` | PRE | dequeísmo inverso en locuciones (a menos de que, a no ser de que, una vez de que, a medida de que, de manera de que, así es de que) | A menos de que llueva. A no ser de que vengas. Una vez de que termine. A medida de que crece. De manera de que funcione. Así es de que vamos. → A menos que llueva. A no ser que vengas. Una vez que termine. A medida que crece. De manera que funcione. Así es que vamos. | Media. Expresiones fijas con un «de» de más. | Bajo: patrones exactos. | — | Weir | New |
| `P0-PRE-06` | PRE | en base a, de acuerdo a, en relación a | En base a lo dicho. De acuerdo a la ley. En relación a tu pregunta. → Con base en lo dicho. De acuerdo con la ley. En relación con tu pregunta. | Alta en prosa administrativa y de negocios. | Medio: «de acuerdo a» es común en América; registro. | POS | Weir/Expr | New |

#### Homophones

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P0-HOM-01` | HOM | a ver vs haber | Vamos haber qué pasa. Debe a ver llegado. → Vamos a ver qué pasa. Debe haber llegado. | Muy alta. Pareja clásica de homófonos. | Bajo: contextos fijos. | POS | Expr | Extend |
| `P0-HOM-02` | HOM | ahí vs hay vs ay | Hay está el libro. Ahí muchos problemas. Hay, qué dolor. → Ahí está el libro. Hay muchos problemas. Ay, qué dolor. | Muy alta. Tres formas frecuentes. | Bajo: la sintaxis las distingue. | POS | Expr | Extend |
| `P0-HOM-03` | HOM | haya vs halla vs allá | Halla venido. Haya el tesoro. Allá está; haya lejos. → Haya venido. Halla el tesoro. Allá está; allá lejos. | Muy alta. | Medio: tres formas y contexto. | POS | Ctx | New |
| `P0-HOM-04` | HOM | vaya vs valla vs baya | Valla a casa. La vaya del jardín. La valla es un fruto. → Vaya a casa. La valla del jardín. La baya es un fruto. | Alta. | Medio: tres formas. | POS | Ctx | New |
| `P0-HOM-05` | HOM | echo vs hecho | Echo de menos. Está echo. → Echo de menos. Está hecho. | Alta. | Bajo: «echo» de echar frente a «hecho» de hacer. | POS | Expr | Extend |
| `P0-HOM-06` | HOM | tubo vs tuvo | El tuvo de agua. Él tubo razón. → El tubo de agua. Él tuvo razón. | Alta. | Bajo: sustantivo frente a verbo. | POS | Expr | New |

#### Punctuation

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P0-PUN-01` | PUN | faltan ¿ o ¡ de apertura | Qué hora es? Cómo estás! → ¿Qué hora es? ¡Cómo estás! | Muy alta en escritura informal. El español exige signos pares. | Bajo: límite de oración. | — | Expr | Extend |
| `P0-PUN-02` | PUN | coma vocativa | Hola Juan. Buenos días señor. → Hola, Juan. Buenos días, señor. | Alta. Muy visible. | Medio: hay que reconocer nombres y tratamientos. | POS | Ctx | New |
| `P0-PUN-03` | PUN | coma en enumeraciones | Compré manzanas naranjas y peras. → Compré manzanas, naranjas y peras. | Alta. Puntuación de listas. | Medio: la «y» puede unir pares. | POS | Ctx | New |
| `P0-PUN-04` | PUN | coma decimal | El valor es 3.14. → El valor es 3,14. | Alta en textos técnicos y administrativos. | Medio: México usa punto; dialecto. | — | Expr | New |
| `P0-PUN-05` | PUN | cierres de ¿? y ¡! | ¿Qué es esto. ¡Qué alegría. → ¿Qué es esto? ¡Qué alegría! | Alta. Los signos de apertura deben cerrarse con el signo correspondiente. | Bajo: límite de oración. | — | Expr | Exists |

#### Capitalization

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P0-CAP-01` | CAP | meses en minúscula | En Enero hace frío. → En enero hace frío. | Alta. Muy común. | Bajo: nombres de meses. | — | Weir | Exists |
| `P0-CAP-02` | CAP | días en minúscula | El Lunes voy. → El lunes voy. | Alta. | Bajo: nombres de días. | — | Weir | Exists |
| `P0-CAP-03` | CAP | idiomas y gentilicios en minúscula | Hablo Español. Soy Madrileño. → Hablo español. Soy madrileño. | Alta. En español son nombres comunes. | Bajo/Medio: nombres propios en títulos. | POS | Expr | Exists |


### 4.2 P1 — Common errors

#### Accentuation

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P1-ACC-01` | ACC | solo adverbial sin tilde | Sólo quiero ayuda. → Solo quiero ayuda. | Media. La RAE prefiere «solo» sin tilde; «sólo» sigue apareciendo. | Alto: ambigüedad real y preferencia de estilo. | POS | Weir/Expr | New |
| `P1-ACC-02` | ACC | demostrativos sin tilde (este, ese, aquel) | Éste es mi libro. Aquélla casa. → Este es mi libro. Aquella casa. | Media. La RAE no acentúa los demostrativos. | Alto: «éste» todavía se enseña en algunos manuales. | POS | Weir/Expr | New |
| `P1-ACC-03` | ACC | guion sin tilde | El guión es útil. → El guion es útil. | Media. La RAE prefiere «guion»; «guión» está extendido. | Alto: variante aceptada por muchos hablantes. | — | Weir | New |
| `P1-ACC-04` | ACC | fue, fui, dio y vio sin tilde | Yo fuí. Él dió. Él vió. → Yo fui. Él dio. Él vio. | Media. Hipercorrección en monosílabos. | Bajo: formas exactas. | — | Weir | New |
| `P1-ACC-05` | ACC | hiatos verbales (reír, sonreír, freír, oír) | Quiero reir. Voy a sonreir. No te oi. → Quiero reír. Voy a sonreír. No te oí. | Media. La tilde rompe el diptongo. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | New |
| `P1-ACC-06` | ACC | porqué sustantivo con tilde | No sé el porque. Los porques. → No sé el porqué. Los porqués. | Media. Se confunde con «porque». | Bajo: determinante + sustantivo. | POS | Expr | Extend |

#### Agreement

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P1-AGR-01` | AGR | concordancia de adjetivo predicativo | Las casas son grande. Los libros están roto. → Las casas son grandes. Los libros están rotos. | Alta. La regla actual solo ve pares adyacentes. | Medio: adjetivos invariables y falsos positivos. | Morfología/POS | Ctx | Extend |
| `P1-AGR-02` | AGR | concordancia de determinantes (este, mucho, poco) | Este casa es grande. Mucho gente. Poco personas. → Esta casa es grande. Mucha gente. Pocas personas. | Alta. La regla actual solo cubre artículos. | Medio: cuantificadores adverbiales. | Morfología | Expr | Extend |
| `P1-AGR-03` | AGR | plural de femeninos con a- tónica | Los aguas. Los águilas. Los aulas. → Las aguas. Las águilas. Las aulas. | Alta. Error típico tras aprender «el agua». | Bajo. | Morfología | Expr | Extend |
| `P1-AGR-04` | AGR | artículo de femeninos por sufijo (-ción, -dad, -tad, -umbre, -ie, -sis) | El canción. El universidad. El libertad. El costumbre. → La canción. La universidad. La libertad. La costumbre. | Alta. Pista de género muy productiva. | Medio: excepciones y palabras ambiguas. | Morfología | Expr | Extend |
| `P1-AGR-05` | AGR | el arte, las artes; el hacha, las hachas; el alma, las almas | Los artes. Los hachas. Los almas. → Las artes. Las hachas. Las almas. | Media. Género irregular que invita a hipercorregir. | Bajo. | Morfología | Expr | Extend |
| `P1-AGR-06` | AGR | cada + singular | Cada personas. Cada libros. → Cada persona. Cada libro. | Media. Error frecuente. | Bajo. | POS | Expr | New |
| `P1-AGR-07` | AGR | sendos/sendas | Sendos casas. Sendas libros. → Sendas casas. Sendos libros. | Baja. Registro formal. | Bajo. | Morfología | Expr | New |
| `P1-AGR-08` | AGR | ambos/ambas | Ambas libros. Ambos casas. → Ambos libros. Ambas casas. | Media. | Bajo. | Morfología | Expr | New |

#### Verbs

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P1-VER-01` | VER | ser/estar con profesión, nacionalidad, origen y ubicación | Está médico. Estoy español. Juan es en casa. → Es médico. Soy español. Juan está en casa. | Alta en aprendices; media en nativos. | Medio: la ubicación de eventos usa «ser»; la de personas y cosas usa «estar». | POS | Ctx | New |
| `P1-VER-02` | VER | ser/estar con estados transitorios | Es enfermo. Es casado. Es contento. → Está enfermo. Está casado. Está contento. | Media. | Medio: algunos adjetivos admiten ambos. | POS | Ctx | New |
| `P1-VER-03` | VER | ser para ubicación de eventos | La fiesta está en casa. El concierto está en Madrid. → La fiesta es en casa. El concierto es en Madrid. | Media. Los eventos se ubican con «ser»; las personas y cosas con «estar». | Medio: la distinción depende del sujeto (evento frente a persona o cosa). | POS | Ctx | New |
| `P1-VER-04` | VER | colocaciones con haber/tener (tener frío, tener 20 años) | Soy 20 años. Estoy 20 años. → Tengo 20 años. Tengo 20 años. | Alta. Colocaciones muy frecuentes. | Bajo/Medio: «hace frío» frente a «tengo frío». | POS | Ctx | New |
| `P1-VER-05` | VER | desde hace + tiempo | Vivo aquí desde dos años. → Vivo aquí desde hace dos años. | Media. | Medio: «desde» + punto temporal es correcto. | POS | Ctx | New |
| `P1-VER-06` | VER | llevar + tiempo + gerundio | Llevo dos años trabajo aquí. → Llevo dos años trabajando aquí. | Media. | Medio: «llevar» + sustantivo es correcto. | POS | Ctx | New |
| `P1-VER-07` | VER | gerundio de posterioridad | Estudió mucho, aprobando el examen. → Estudió mucho y aprobó el examen. | Media en prensa y prosa descuidada. | Alto: el gerundio simultáneo/causal es correcto. | POS | Ctx | New |
| `P1-VER-08` | VER | gerundio especificativo | Un libro conteniendo recetas. → Un libro que contiene recetas. | Media. Calco del inglés y estilo administrativo. | Alto: el gerundio modificador puede ser válido. | POS | Ctx | New |
| `P1-VER-09` | VER | progresivo con verbos de estado | Estoy sabiendo la verdad. Estoy teniendo problemas. → Sé la verdad. Tengo problemas. | Media en aprendices. | Alto: «estoy teniendo» puede ser enfático. | POS | Ctx | New |
| `P1-VER-10` | VER | deber vs deber de | Debo de estudiar para el examen. → Debo estudiar para el examen. | Alta. «deber de» expresa probabilidad. | Alto: la distinción se neutraliza en muchas variedades. | POS | Ctx | New |
| `P1-VER-11` | VER | subjuntivo tras emoción/evaluación | Me alegra que vienes. Es bueno que vienes. → Me alegra que vengas. Es bueno que vengas. | Alta. Gramática central. | Medio: algunas matrices admiten indicativo. | POS | Ctx | New |
| `P1-VER-12` | VER | subjuntivo tras negación | No es verdad que viene. No parece que viene. → No es verdad que venga. No parece que venga. | Alta. | Medio: «no es verdad que» puede citar una creencia. | POS | Ctx | New |
| `P1-VER-13` | VER | hacer impersonal del clima | Hacen frío. Hacen calor. → Hace frío. Hace calor. | Media. Error típico de aprendices. | Bajo: «hacer» climático es impersonal. | POS | Expr | New |

#### Prepositions

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P1-PRE-01` | PRE | por/para básico | Gracias para venir. Trabajo por una empresa. Estudio para médico. → Gracias por venir. Trabajo para una empresa. Estudio para ser médico. | Alta en aprendices. | Alto: muchos contextos admiten ambos. | POS | Ctx | New |
| `P1-PRE-02` | PRE | por/para destino | Voy para Madrid. → Voy a Madrid. | Media. «Salgo para Madrid» sí es correcto. | Alto: «para» indica dirección futura. | POS | Ctx | New |
| `P1-PRE-03` | PRE | por/para intercambio | Cambié el libro para dinero. → Cambié el libro por dinero. | Media. | Medio: «para» puede indicar finalidad. | POS | Ctx | New |
| `P1-PRE-04` | PRE | pensar en (no pensar de) | Pienso de ti. → Pienso en ti. | Media. | Bajo. | POS | Expr | New |
| `P1-PRE-05` | PRE | depender de (no depender en) | Depende en el clima. → Depende del clima. | Media. | Bajo. | POS | Expr | Exists |
| `P1-PRE-06` | PRE | consistir en (no consistir de) | Consiste de tres partes. → Consiste en tres partes. | Media. | Bajo. | POS | Expr | Exists |
| `P1-PRE-07` | PRE | soñar con (no soñar en) | Soñé en ti. → Soñé contigo. | Media. | Bajo. | POS | Expr | Extend |
| `P1-PRE-08` | PRE | contar con (no contar en) | Cuento en ti. → Cuento contigo. | Media. | Bajo. | POS | Expr | New |

#### Homophones

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P1-HOM-01` | HOM | sabia vs sabía | Ella sabia la respuesta. → Ella sabía la respuesta. | Media. El acento cambia el tiempo. | Bajo: contexto verbal. | POS | Expr | New |
| `P1-HOM-02` | HOM | tenia vs tenía | Él tenia razón. → Él tenía razón. | Media. | Bajo: contexto verbal. | POS | Expr | New |
| `P1-HOM-03` | HOM | hacia vs hacía | Él hacia la tarea. → Él hacía la tarea. | Alta. | Medio: «hacia» preposición. | POS | Expr | New |
| `P1-HOM-04` | HOM | ves vs vez | Una ves más. → Una vez más. | Alta. | Bajo: «vez» sustantivo. | POS | Expr | New |
| `P1-HOM-05` | HOM | a vs ha | A llegado tarde. → Ha llegado tarde. | Alta. | Medio: «a» preposición. | POS | Expr | Extend |
| `P1-HOM-06` | HOM | ablando vs hablando | Estoy ablando contigo. → Estoy hablando contigo. | Media. | Bajo: «ablandar» es raro. | POS | Expr | New |

#### Punctuation

> **Status (2026-12):** nested quote hierarchy, angle-quote spacing, dialogue dashes, complex-list semicolons, and dialect-aware quote style are implemented. The quote-style rule is disabled by default and leaves smart quotes untouched.

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P1-PUN-01` | PUN | coma tras adverbio oracional | Sin embargo llegó tarde. Además no vino. → Sin embargo, llegó tarde. Además, no vino. | Alta. | Medio: adverbios cortos y énfasis. | POS | Weir/Expr | New |
| `P1-PUN-02` | PUN | coma ante pero, sino, aunque | Llegó pero no entró. No es azul sino verde. → Llegó, pero no entró. No es azul, sino verde. | Alta. | Medio: «pero» breve puede ir sin coma. | POS | Weir/Expr | New |
| `P1-PUN-03` | PUN | coma con es decir, por ejemplo, o sea | Es decir no vino. Por ejemplo Juan. → Es decir, no vino. Por ejemplo, Juan. | Alta. | Bajo: marcadores fijos. | — | Weir | New |
| `P1-PUN-04` | PUN | separador de miles | 1,000 personas. → 1.000 personas. | Media en España; variable en América. | Alto: México y otros usan coma; dialecto. | — | Expr/Ctx | New |
| `P1-PUN-05` | PUN | espacio antes de % | 50 % de la población. → 50% de la población. | Media. | Bajo. | — | Expr | New |
| `P1-PUN-06` | PUN | puntos de abreviaturas (Sr., etc., EE. UU., a. C., n.º, Ud.) | Sr Garcia. etc. EE.UU. a.C. nº 5 Ud → Sr. García. etc. EE. UU. a. C. n.º 5 Ud. | Media. | Medio: abreviaturas variables. | — | Expr | Exists |

#### Capitalization

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P1-CAP-01` | CAP | estaciones en minúscula | En Verano hace calor. → En verano hace calor. | Media. | Bajo. | — | Weir | Exists |
| `P1-CAP-02` | CAP | religiones en minúscula | Es Católico. → Es católico. | Media. | Bajo. | POS | Weir | New |
| `P1-CAP-03` | CAP | títulos y cargos en minúscula | El Presidente llegó. → El presidente llegó. | Media. | Medio: mayúscula en títulos oficiales. | POS | Ctx | Exists |
| `P1-CAP-04` | CAP | grados académicos en minúscula | Es Doctor en Filosofía. → Es doctor en filosofía. | Baja. | Medio: uso protocolario. | POS | Ctx | New |

#### Style

> **Status (2026-12):** style, anglicism, wordiness, light-verb, `-mente` stacking, and long-noun-chain rules are implemented. Inclusive-language suggestions are available but disabled by default.

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P1-STY-01` | STY | intensificar adjetivos absolutos (muy óptimo, muy perfecto, muy único) | Muy óptimo. Muy perfecto. Muy único. Muy excelente. → Óptimo. Perfecto. Único. Excelente. | Alta. Redundancia muy común. | Medio: «muy» puede ser enfático en algunos contextos. | POS | Expr | Extend |
| `P1-STY-02` | STY | más mejor / muy mejor | Es más mejor. Es muy mejor. → Es mejor. Es mucho mejor. | Alta. | Bajo. | POS | Expr | Extend |
| `P1-STY-03` | STY | subir arriba / bajar abajo | Sube arriba. Baja abajo. → Sube. Baja. | Alta. | Bajo. | POS | Expr | Exists |

#### Regional

> **Status (2026-12):** voseo and leísmo are dialect-aware; laísmo/loísmo are flagged in all variants. Regional vocabulary acceptance still needs corpus expansion.

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P1-REG-01` | REG | leísmo con cosa o femenino | Le vi el libro. Le consideran estúpida. → Lo vi. La consideran estúpida. | Media. El leísmo de persona masculina es aceptado; el de cosa/femenino no. | Alto: el leísmo de persona masculino es normativo en amplias zonas. | POS | Ctx | New |
| `P1-REG-02` | REG | laísmo | La dije la verdad. La gusta el café. → Le dije la verdad. Le gusta el café. | Media. Fenómeno castellano; no estándar. | Medio: el uso varía por dialecto. | POS | Ctx | New |
| `P1-REG-03` | REG | loísmo | Lo pegó a Juan. Lo dije a ella. → Le pegó a Juan. Le dije a ella. | Baja/Media. Fenómeno regional. | Medio: el uso varía por dialecto. | POS | Ctx | New |


### 4.3 P2 — Style, regional and long-tail

#### Accentuation

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-ACC-01` | ACC | ordinales compuestos con tilde | decimoseptimo, vigesimo, trigesimo primero → decimoséptimo, vigésimo, trigésimo primero | Baja. Registro formal. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | New |
| `P2-ACC-02` | ACC | adverbios en -mente conservan la tilde del adjetivo | facilmente, rapidamente, ultimamente → fácilmente, rápidamente, últimamente | Media. Error frecuente. | Bajo con léxico. | Morfología/léxico | Expr+léxico | New |
| `P2-ACC-03` | ACC | compuestos con guion conservan la tilde de cada elemento | fisico-quimico, teorico-practico → físico-químico, teórico-práctico | Baja. Registro técnico. | Bajo con léxico. | Silabificación/léxico | Expr+léxico | New |

#### Agreement

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-AGR-01` | AGR | género y concordancia de sartén, mar y azúcar | La sartén está sucio. El mar está tranquila. El azúcar está refinada. → La sartén está sucia. El mar está tranquilo. El azúcar está refinado. | Media. Hay variación dialectal y de registro. | Alto: las tres palabras admiten ambos géneros en algún registro. | Morfología | Ctx | New |
| `P2-AGR-02` | AGR | género de profesiones y cargos | La médico llegó. La juez llegó. → La médica llegó. La jueza llegó. | Media. Cambio social y variación regional. | Alto: el masculino genérico es correcto; la feminización varía. | Morfología/POS | Ctx | New |
| `P2-AGR-03` | AGR | concordancia en sujetos coordinados | Los niños y las niñas están cansado. El equipo y la afición está contento. → Los niños y las niñas están cansados. El equipo y la afición están contentos. | Media. | Medio: la concordancia de proximidad es posible. | Morfología/POS | Ctx | New |
| `P2-AGR-04` | AGR | pluralia tantum (tijeras, pantalones, gafas) | Las tijera. Los pantalón. Las gafa. → Las tijeras. Los pantalones. Las gafas. | Media. | Bajo. | Morfología | Expr | New |

#### Verbs

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-VER-01` | VER | puede ser que + subjuntivo | Puede ser que es verdad. → Puede ser que sea verdad. | Media. | Medio: «puede ser que» a veces se usa con indicativo en habla. | POS | Ctx | New |
| `P2-VER-02` | VER | gerundio de causa anterior | Llegando tarde, no pudo entrar. → Habiendo llegado tarde, no pudo entrar. | Baja. | Alto: el gerundio causal simple es aceptable. | POS | Ctx | New |
| `P2-VER-03` | VER | participio invariable con haber | Han llegadas las niñas. → Han llegado las niñas. | Baja. | Bajo. | Morfología | Ctx | New |
| `P2-VER-04` | VER | concordancia del participio con ser | Las cartas fueron escrito. → Las cartas fueron escritas. | Baja. | Bajo. | Morfología | Ctx | New |
| `P2-VER-05` | VER | saber vs conocer | Sé a Juan. Conozco la respuesta. → Conozco a Juan. Sé la respuesta. | Media. Confusión clásica de aprendices. | Medio: «saber» + infinitivo y «conocer» + lugar/persona. | POS | Ctx | New |
| `P2-VER-06` | VER | pedir vs preguntar | Le pedí qué hora era. Le pregunté un favor. → Le pregunté qué hora era. Le pedí un favor. | Media. Confusión de régimen y significado. | Medio: «pedir» pide algo; «preguntar» pide información. | POS | Ctx | New |
| `P2-VER-07` | VER | escuchar vs oír | Escucho un ruido. Oigo música. → Oigo un ruido. Escucho música. | Media. Confusión de percepción frente a atención. | Medio: la distinción varía por dialecto y registro. | POS | Ctx | New |
| `P2-VER-08` | VER | como si + imperfecto de subjuntivo | Como si es verdad. Como si tiene dinero. → Como si fuera verdad. Como si tuviera dinero. | Media. Estructura fija con subjuntivo. | Bajo: «como si» exige imperfecto de subjuntivo. | POS | Ctx | New |

#### Prepositions

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-PRE-01` | PRE | casarse con / enamorarse de | Se casó de ella. Se enamoró con ella. → Se casó con ella. Se enamoró de ella. | Media. | Bajo. | POS | Expr | Extend |
| `P2-PRE-02` | PRE | referirse a / aludir a | Se refirió que era tarde. Aludió que había un problema. → Se refirió a que era tarde. Aludió a que había un problema. | Media. | Medio: «referirse» y «aludir» admiten otros regímenes. | POS | Ctx | New |
| `P2-PRE-03` | PRE | a por vs por (regional) | Voy a por el pan. → Voy por el pan. | Media en América; «a por» es normal en España. | Alto: variación dialectal y de registro. | POS | Ctx | New |
| `P2-PRE-04` | PRE | locuciones prepositivas mal formadas (debido de, gracias que, a causa que, a través el) | Debido de la lluvia. Gracias que viniste. A causa que llovió. A través el túnel. → Debido a la lluvia. Gracias a que viniste. A causa de que llovió. A través del túnel. | Media. | Bajo: patrones fijos. | — | Expr | New |

#### Homophones

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-HOM-01` | HOM | grabar vs gravar | Grabar impuestos. Gravar un vídeo. → Gravar impuestos. Grabar un vídeo. | Baja/Media. | Medio: ambos verbos existen. | POS | Expr | New |
| `P2-HOM-02` | HOM | ojear vs hojear | Ojear un libro. Hojear el campo. → Hojear un libro. Ojear el campo. | Baja. | Medio: ambos verbos existen. | POS | Expr | New |
| `P2-HOM-03` | HOM | cocer vs coser | Coser la carne. Cocer un botón. → Cocer la carne. Coser un botón. | Baja. | Medio: ambos verbos existen. | POS | Expr | New |
| `P2-HOM-04` | HOM | concejo vs consejo | El consejo municipal. El concejo de administración. → El concejo municipal. El consejo de administración. | Baja. | Medio: ambos sustantivos existen. | POS | Expr | New |

#### Punctuation

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-PUN-01` | PUN | coma en aposición | Madrid capital de España es grande. → Madrid, capital de España, es grande. | Media. | Alto: la aposición puede ser restrictiva. | POS | Ctx | New |
| `P2-PUN-02` | PUN | espaciado de la raya de diálogo | — Hola —dijo—. → —Hola —dijo—. | Media. | Medio: estilo editorial variable. | — | Expr | New |
| `P2-PUN-03` | PUN | mayúscula tras dos puntos | Dijo: Hola. → Dijo: hola. | Baja/Media. | Alto: mayúscula obligatoria tras cita o nombre propio. | POS | Ctx | New |
| `P2-PUN-04` | PUN | comillas españolas y emparejadas | «Hola”. “Hola». → «Hola». | Media. | Medio: las comillas inglesas son aceptables en muchos contextos. | — | Expr | New |

#### Capitalization

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-CAP-01` | CAP | estado vs Estado | El estado español es grande. → El Estado español es grande. | Baja. | Alto: depende de si se habla de la institución. | POS | Ctx | New |
| `P2-CAP-02` | CAP | gobierno vs Gobierno | El gobierno de España. → El Gobierno de España. | Baja. | Alto: depende del sentido institucional. | POS | Ctx | New |
| `P2-CAP-03` | CAP | iglesia vs Iglesia | La iglesia católica. → La Iglesia católica. | Baja. | Alto: depende del sentido institucional. | POS | Ctx | New |
| `P2-CAP-04` | CAP | tierra vs Tierra | La tierra es un planeta. → La Tierra es un planeta. | Baja. | Alto: depende del sentido astronómico. | POS | Ctx | New |
| `P2-CAP-05` | CAP | internet y web en minúscula | Uso Internet a diario. La Web es amplia. → Uso internet a diario. La web es amplia. | Baja/Media. | Medio: «Internet» mayúscula sigue siendo frecuente. | — | Weir | New |

#### Style

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-STY-01` | STY | pero sin embargo | Pero sin embargo, no vino. → Pero no vino. Sin embargo, no vino. | Media. | Bajo. | — | Expr | New |
| `P2-STY-02` | STY | en mi opinión personal | En mi opinión personal, es mejor. → En mi opinión, es mejor. | Media. | Bajo. | — | Expr | New |
| `P2-STY-03` | STY | a nivel de | A nivel de empresa, falta personal. → En la empresa, falta personal. | Alta en prosa administrativa. | Alto: «a nivel de» puede ser legítimo. | POS | Ctx | New |
| `P2-STY-04` | STY | breve resumen | Un breve resumen de lo ocurrido. → Un resumen de lo ocurrido. | Media. | Medio: «breve» puede ser intencional. | — | Expr | New |
| `P2-STY-05` | STY | a día de hoy / hoy en día | A día de hoy, sigue igual. Hoy en día, sigue igual. → Hoy, sigue igual. | Media. | Medio: fórmulas periodísticas. | — | Expr | New |
| `P2-STY-06` | STY | sin duda alguna | Sin duda alguna, es cierto. → Sin duda, es cierto. | Baja. | Bajo. | — | Expr | New |
| `P2-STY-07` | STY | llevar a cabo, hacer uso de, poner de manifiesto, dar a conocer | Llevar a cabo una investigación. Hacer uso de la herramienta. Poner de manifiesto el problema. Dar a conocer la noticia. → Investigar. Usar la herramienta. Mostrar el problema. Anunciar la noticia. | Alta en prosa burocrática. | Medio: el verbo simple no siempre es equivalente. | POS | Ctx | New |

#### Regional

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-REG-01` | REG | coger vs tomar (regional) | Coge el autobús. → Toma el autobús. (si el texto es americano) | Media en América; «coger» es normal en España. | Alto: variación dialectal y tabú. | POS | Ctx | New |
| `P2-REG-02` | REG | ordenador vs computadora | El ordenador es nuevo. → La computadora es nueva. (si el texto es americano) | Media. No es error; es preferencia regional. | Alto: ambas formas son correctas. | — | Ctx | New |
| `P2-REG-03` | REG | móvil vs celular | El móvil suena. → El celular suena. (si el texto es americano) | Media. No es error; es preferencia regional. | Alto: ambas formas son correctas. | — | Ctx | New |
| `P2-REG-04` | REG | coche vs carro vs auto | El coche es rápido. → El carro es rápido. (si el texto es americano) | Media. No es error; es preferencia regional. | Alto: ambas formas son correctas. | — | Ctx | New |
| `P2-REG-05` | REG | conducir vs manejar | Conduzco el coche. → Manejo el carro. (si el texto es americano) | Media. No es error; es preferencia regional. | Alto: ambas formas son correctas. | — | Ctx | New |

#### Orthography

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-ORT-01` | ORT | b/v en formas verbales y palabras frecuentes | Estubo. Andubo. Tube. Bibir. → Estuvo. Anduvo. Tuve. Vivir. | Media. | Bajo: formas exactas. | — | Expr | New |
| `P2-ORT-02` | ORT | m antes de b/p | Tanbién. Tanpoco. Siempe. Honbre. Nonbre. → También. Tampoco. Siempre. Hombre. Nombre. | Media. | Bajo: formas exactas. | — | Expr | New |
| `P2-ORT-03` | ORT | g/j en palabras frecuentes | Jente. Elejir. Cojer. Dirijir. Exijir. Protejer. Recojer. → Gente. Elegir. Coger. Dirigir. Exigir. Proteger. Recoger. | Media. | Bajo: formas exactas. | — | Expr | New |
| `P2-ORT-04` | ORT | h muda y palabras homófonas con h | Estoy ablando. Abría que ir. Vamos haber. La honda del mar. La hola del mar. El huso del teléfono. El hasta de la bandera. → Estoy hablando. Habría que ir. Vamos a ver. La onda del mar. La ola del mar. El uso del teléfono. El asta de la bandera. | Media. | Medio: hay que distinguir homófonos. | — | Expr | New |
| `P2-ORT-05` | ORT | s/z/c en pares homófonos | La caza está en el pueblo. Cocer un botón. La cima del abismo. → La casa está en el pueblo. Coser un botón. La sima del abismo. | Media. | Medio: pares válidos; contexto. | POS | Expr | New |

#### Style (anglicism)

| ID | Cat. | Rule | Wrong → correct | Why it matters / frequency | FP risk | Needs | Impl. | Status |
|---|---|---|---|---|---|---|---|---|
| `P2-ANG-01` | ANG | email → correo electrónico | Enviar un email. → Enviar un correo electrónico. | Alta en textos laborales. | Medio: «email» es un préstamo extendido. | — | Weir | New |
| `P2-ANG-02` | ANG | feedback → comentarios | Recibí feedback. → Recibí comentarios. | Alta. | Medio: registro técnico. | — | Weir | New |
| `P2-ANG-03` | ANG | meeting → reunión | Tengo un meeting. → Tengo una reunión. | Alta. | Medio. | — | Weir | New |
| `P2-ANG-04` | ANG | deadline → fecha límite | El deadline es mañana. → La fecha límite es mañana. | Alta. | Medio. | — | Weir | New |
| `P2-ANG-05` | ANG | workshop → taller | Un workshop de escritura. → Un taller de escritura. | Media. | Bajo/Medio. | — | Weir | New |
| `P2-ANG-06` | ANG | brainstorming → lluvia de ideas | Hacer brainstorming. → Hacer una lluvia de ideas. | Media. | Bajo/Medio. | — | Weir | New |
| `P2-ANG-07` | ANG | link → enlace | Enviar un link. → Enviar un enlace. | Alta. | Medio: «link» es común en tecnología. | — | Weir | New |
| `P2-ANG-08` | ANG | online → en línea | Estar online. → Estar en línea. | Alta. | Medio. | — | Weir | New |
| `P2-ANG-09` | ANG | click → clic | Hacer click. → Hacer clic. | Alta. | Bajo. | — | Weir | New |
| `P2-ANG-10` | ANG | mouse → ratón | El mouse no funciona. → El ratón no funciona. | Media. | Medio: «mouse» es común en tecnología. | — | Weir | New |


---

## 5. Rationale for the top 30

These are the first thirty investments, in priority order. Some are bundles
because the individual pairs share one trigger model and one test harness.

1. **General accentuation (P0-ACC-16..19).** Accent errors are the most visible
   Spanish spelling problem in every register. A curated lexicon can ship
   quickly; a syllabifier later generalizes it without changing the user-facing
   rule.
2. **Tilde diacrítica core (P0-ACC-01..09).** Nine monosyllable pairs account
   for a large share of everyday accent mistakes. Most have stable local
   contexts (article + noun, preposition + pronoun, second-person verb), so the
   false-positive risk is low.
3. **Interrogative accents in indirect questions (P0-ACC-10..14).** `No sé que
   hacer` is extremely common and highly stigmatized. The trigger set (`no sé`,
   `dudar`, `preguntar`, `decir`, `no importa`) is finite and testable.
4. **`por qué` / `porque` / `porqué` / `por que` (P0-ACC-15).** Four forms, one
   of the most frequent Spanish confusions. A small context model pays off
   across every text type.
5. **Dequeísmo (P0-PRE-01).** Strong social evaluation, and the existing
   20-verb (120-form) rule is a good base. It misses copular and subject-clause cases such
   as `parece de que` and `es posible de que`.
6. **Queísmo (P0-PRE-02..03).** More frequent than dequeísmo and less
   stigmatized, so a checker that only handles dequeísmo looks asymmetric.
   Extend it to pronominal verbs and regimen verbs.
7. **Subject-verb agreement (P0-AGR-01, P0-AGR-09).** Core grammar, frequent
   in fast writing, and highly visible. Include gustar-type verbs (`me gusta
   las manzanas` → `me gustan las manzanas`), which are a high-frequency
   learner error. It needs a Spanish POS tagger or a verb-form lexicon.
8. **`la gente` and collective nouns (P0-AGR-02..03).** Very common in news and
   everyday prose. A small lexical list of collectives catches most cases.
9. **Impersonal `se` agreement (P0-AGR-04).** `Se vende casas` is a classic and
   highly visible error in ads and signs. The pattern is local and testable.
10. **`han habido` / `habían` / `hubieron` (P0-AGR-05).** Impersonal `haber` is
    a closed paradigm. The existing rules cover `habían` and `hubieron`; adding
    `han habido` completes the set.
11. **Pronoun-verb mismatch (P0-AGR-06).** `Yo son`, `tú soy`, `ustedes es` are
    common in learner and child writing. A small pronoun + verb table is cheap
    and accurate.
12. **Irregular verbs (P0-VER-01..02).** `sabo`, `haiga`, `andé`, `dijé` are
    high-salience errors. Exact-form substitutions are safe and easy.
13. **Irregular participles (P0-VER-03).** `rompido`, `escribido`, `abrido` are
    common in child and informal writing. A closed list is highly precise.
14. **Second-person `-stes` (P0-VER-04).** `dijistes` is one of the most
    recognizable nonstandard forms. A closed suffix rule is safe.
15. **Conditional `si` + conditional (P0-VER-09).** `Si tendría` is stigmatized
    and frequent in informal speech. The pattern is local and high-value.
16. **Subjunctive after volition/emotion (P1-VER-11).** `Espero que vienes` is a
    core grammar error. A trigger-verb list plus a mood check is feasible once
    a Spanish tagger exists.
17. **Ser/estar basics (P1-VER-01..02).** High impact for learners and edited
    prose. Start with professions, nationality, origin, transient states and
    person/thing location, not lexicalized adjective pairs.
18. **Haber/tener collocations (P1-VER-04).** `Soy 20 años` and `Tengo frío`
    are classic. A collocation list is low-risk and high-frequency.
19. **Por/para basics (P1-PRE-01).** Purpose vs cause/exchange is a core learner
    issue. Restrict to clear contexts (`gracias por`, `trabajo para`, `cambio
    por`).
20. **`a ver` / `haber` (P0-HOM-01).** One of the most common Spanish homophone
    errors. `SpanishHaberSi` covers `haber si/ver`; the remaining work is the
    reverse direction and more frames.
21. **`ahí` / `hay` / `ay` (P0-HOM-02).** Three high-frequency forms with
    distinct syntax. `SpanishHayAhi` covers `hay` + locative verb; add
    `ahí muchos` → `hay muchos` and the `ay` interjection.
22. **`haya` / `halla` / `allá` (P0-HOM-03).** Very common. It needs context,
    but the three forms occupy different syntactic slots.
23. **`vaya` / `valla` / `baya` (P0-HOM-04).** Common noun/verb/fruit
    confusion. Determiners and subjunctive cues separate most cases.
24. **Event location with `ser` (P1-VER-03).** `La fiesta está en casa` → `La
    fiesta es en casa` is a local, high-value rule that complements person/thing
    location and is common in learner and translated prose.
25. **`tubo` / `tuvo` (P0-HOM-06).** High frequency. Noun vs preterite is easy
    with local cues.
26. **Opening and closing marks (P0-PUN-01, P0-PUN-05).** Both directions are
    now implemented. Extend them to mixed marks (`¿¡...!?`) and quoted
    questions.
27. **Vocative comma (P0-PUN-02).** Highly visible in email and chat. A small
    greeting/title list covers most cases without a full name recognizer.
28. **Decimal comma (P0-PUN-04).** High-value for technical and administrative
    Spanish. Make it dialect-aware because Mexico commonly uses a point.
29. **Months/days and demonyms (P0-CAP-01..03).** Months and days are already
    implemented; demonyms and nationalities are the net-new part.
30. **`en base a` / `de acuerdo a` / `en relación a` (P0-PRE-06).** Extremely
    common in business prose. These are low-risk style suggestions with clear
    preferred forms.

---

## 6. Implementation roadmap

### Phase 1 — Deterministic coverage (1–2 weeks)

Target: 45–55 rules. These are the safest and most visible.

- Tilde diacrítica pairs: `él/el`, `tú/tu`, `mí/mi`, `sé/se`, `dé/de`,
  `té/te`, `sí/si`, `más/mas`, `aún/aun`.
- Homophone frames: `a ver/haber`, `ahí/hay/ay`, `haya/halla/allá`,
  `vaya/valla/baya`, `echo/hecho`, `tubo/tuvo`.
- Punctuation and capitalization extensions: opening marks, vocative comma,
  enumeration comma, decimal comma, months/days/seasons, languages/demonyms.
- Closed paradigms: irregular present/preterite/participles, `-stes`,
  `-ieron`, apocope, `han habido`, `has/haz`, `ves/ve`.
- A first anglicism and style batch, suggestion-only.

Most of these are Weir-friendly or simple `Expr` rules. They should not need
new engine work.

### Phase 2 — Morphology and agreement (2–4 weeks)

Target: the agreement block plus accentuation lexicon.

- Validate and extend the new nominal morphology rather than starting from
  scratch. `tools/spanish_nominals.tsv` already provides 3,371 noun lemmas and
  1,359 adjective lemmas; audit conflicts and keep `spanish_morphology.txt` as
  the hand-curated override.
- Add a Spanish verb paradigm table: infinitive, person, number, tense, mood,
  participle, gerund. `VerbData` currently has no Spanish paradigm.
- Build the agreement engine: subject-verb, determiner-noun, noun-adjective
  (including predicate adjectives), quantifier-noun, collective nouns,
  impersonal `se`.
- Build a 2,000–5,000-word accent lexicon from the dictionary plus frequency
  data. This covers P0-ACC-16..19 without a syllabifier.
- Add a Spanish syllabifier only after the lexicon proves the rule shapes.

### Phase 3 — Context-heavy grammar (4–6 weeks)

Target: the P1 context block.

- Replace or supplement the English Brill tagger with a Spanish POS tagger or a
  lexicon-based tagger. Until then, use closed-class word lists and local
  syntactic cues only.
- Ship dequeísmo/queísmo in full: cognition/speech verbs, copular cases,
  subject clauses, pronominal verbs, regimen verbs and the fixed conjunction
  families.
- Ship ser/estar, haber/tener, por/para, subjunctive, gerund and
  leísmo/laísmo/loísmo with conservative triggers and high test coverage.
- Add a confidence field or a `LintKind::Style`/`Regionalism` distinction so
  context-heavy rules can be suggestions rather than hard diagnostics.

### Phase 4 — Style, regional and precision (ongoing)

- Anglicisms, redundancy, nominalization, passive `ser`, `el cual` overuse.
- Regional consistency rules, gated by `Dialect::Spain`, `Mexico`,
  `Argentina`; never flag a regional variant as an error.
- False-positive tuning against a larger corpus; add clean samples per dialect
  and register.

---

## 7. Data and infrastructure work

### 7.1 Morphology

The nominal morphology base is no longer the main blocker: at commit
`6da9bfae` the dictionary has 10,243 flagged entries from the hand-curated
seed and 11,342 nominal surfaces (6,765 noun surfaces and 4,577 adjective
surfaces). The remaining work is:

1. Audit the kaikki-derived data and the conservative conflict handling; keep
   `spanish_morphology.txt` as the hand-curated override.
2. Preserve the CC BY-SA 4.0 attribution and keep the derived data separate
   from the Apache-2.0 source, as `tools/SPANISH_MORPHOLOGY.md` requires.
3. Add a Spanish verb paradigm table: infinitive, person, number, tense, mood,
   participle, gerund. Do not infer Spanish conjugation from the English
   `VerbData`.
4. Extend the agreement engine to predicate adjectives, quantifiers,
   collectives and impersonal `se`; the metadata alone does not provide syntax.

### 7.2 POS tagging

`Document::parse` calls `brill_tagger()` on every sentence, and the model is
English. Spanish tokens get English tags. This is fine for a rough chunking
experiment but not for `ser/estar`, subjunctive or agreement rules. Options:

- Train a Spanish Brill/UPOS tagger and swap the model behind a language check.
- Use a closed-class lexicon + suffix rules for the rules that only need
  pronoun/verb/article distinctions.
- Keep POS-dependent rules off until the tagger is validated on Spanish.

### 7.3 Syllabification

A Spanish syllabifier needs onset-nucleus-coda parsing, diphthong/triphthong
tables, hiatus rules and stress assignment. That is a separate module. For the
first year, a curated accent lexicon plus a "known error" list is enough for
P0. Use syllabification for generalization and for novel words, not as a
prerequisite.

### 7.4 Lexicons

Build small, reviewable data files rather than embedding long arrays in Rust:

- `homophones.tsv`: wrong form, right form, left/right context, example.
- `anglicisms.tsv`: loanword, preferred Spanish, register, domain.
- `regionalisms.tsv`: form, dialect, preferred local form, is-error flag.
- `absolute_adjectives.txt`: `óptimo`, `perfecto`, `único`, `excelente`, etc.
- `collective_nouns.txt`: `equipo`, `grupo`, `gente`, `familia`, `gobierno`,
  `ejército`, `público`, etc.
- `subjunctive_triggers.txt`: volition, emotion, evaluation, negation, purpose,
  future temporal, `como si`.
- `dequeismo_triggers.txt` / `queismo_triggers.txt`: verb, required
  preposition, example, exceptions.
- `preposition_regime.tsv`: verb, wrong preposition, right preposition.

### 7.5 Dialect gating

`Dialect` already distinguishes `Spain`, `Mexico` and `Argentina`. Use it for:

- `coger` vs `tomar` (taboo in parts of America).
- `ordenador` / `computadora`, `móvil` / `celular`, `coche` / `carro`,
  `conducir` / `manejar`.
- `a por` (normal in Spain, marked in America).
- `de acuerdo a` (common in America; `de acuerdo con` preferred in careful
  prose).
- Decimal comma vs point, thousands separator.
- `vosotros` / `ustedes`, voseo.

**Policy:** a regional variant is not a grammar error. If the rule fires at all,
it should be `Regionalism`/`Style` and suggestion-only, with the target dialect
named in the message.

---

## 8. False-positive policy and evaluation

### 8.1 Hard rules

1. **Never flag an accepted variant as an error.** This includes leísmo de
   persona masculino, `solo` without accent, `este/éste` without accent,
   `guion` without accent, `a por` in Spain, `coger` in Spain,
   `vosotros`/`ustedes`, and voseo.
2. **Use the right `LintKind`.** `Agreement`, `Grammar`, `Punctuation`,
   `Spelling` and `Typo` are diagnostics. Pleonasms such as `subir arriba`
   belong in `Redundancy`. `Style`, `Regionalism`, `Readability` and most
   `Enhancement` rules are suggestions.
3. **Prefer a narrow trigger to a broad heuristic.** `aun no + verb` is better
   than "every `aun`"; `depende en` is better than "every verb + en".
4. **Do not stack lints.** If `¿Porque no vienes?` triggers opening-mark,
   accent and `porque` rules, publish one diagnostic with a combined fix or
   suppress the lower-priority ones.
5. **Messages in Spanish.** The user-facing message should say what to write
   and why, in one short sentence. Keep the rule description separate.
6. **Suggestions preserve case and accents.** Use
   `Suggestion::replace_with_match_case` and test uppercase/initial contexts.

### 8.2 Tests

AGENTS.md requires at least 15 tests per new rule: true positives, false
positives and true negatives. Add:

- One clean sentence per rule to `jacinto-core/tests/corpus/`.
- One near-miss sentence per rule (the construction that must not fire).
- One dialect sample per regional rule.
- One uppercase/initial-position sample per case-sensitive rule.
- A "no double lint" test for overlapping rules.

The current corpus is only 329 words across four gold files (plus a README).
Before a rule set of this size, grow it to at least 2,000–3,000 words with:

- formal prose (news/essay),
- informal chat/email,
- technical/administrative text,
- recipe/travel/instruction text,
- Spain, Mexico and Argentina samples.

### 8.3 Evaluation

There is no runtime telemetry and there should not be. Evaluate offline:

- Lint density per 1,000 words on a held-out corpus.
- Precision on a manually annotated sample of 300–500 sentences.
- Suggestion acceptance in a small user study.
- Regression budget: no new lint on the clean corpus unless documented.
- Per-rule kill switch in `default_config.json`; P2 rules off by default.

---

## 9. What not to do

- Do not port English grammar rules or English lexical data.
- Do not copy LanguageTool rule text, messages or examples. The examples here
  are original; write new ones for every implementation.
- Do not treat regional variants, anglicisms or style preferences as hard
  grammar errors.
- Do not stop at nominal morphology: add verb paradigms, predicate agreement
  and a Spanish POS tagger.
- Do not trust the English Brill tagger for Spanish POS.
- Do not add a default keymap in the Neovim plugin; ship commands and examples.
- Do not expand scope to VS Code, browsers, wasm/npm, desktop or other editors.

---

## Appendix A — Existing rule inventory

The 32 tracked rules at commit `6da9bfae` are listed in §2.1. The net-new count
in the executive summary excludes `Exists` rows and counts `Extend` rows as work.

## Appendix B — References

- Real Academia Española y Asociación de Academias de la Lengua Española.
  *Diccionario panhispánico de dudas* (DPD), 2.ª ed.: entries and articles on
  `dequeísmo`, `queísmo`, `leísmo`, `laísmo`, `loísmo`, `haber`, `se`, `solo`,
  `guion`, `a por`, `en base a`, `de acuerdo a`.
- Real Academia Española y Asociación de Academias de la Lengua Española.
  *Ortografía de la lengua española* (2010): tilde diacrítica, interrogativos,
  mayúsculas, números, comillas, rayas.
- FundéuRAE (Fundación del Español Urgente): style recommendations on
  `en base a`, `de acuerdo a`, `a nivel de`, `el cual`, anglicisms and
  administrative prose.
- CORPES XXI / CREA: frequency and register evidence for prioritization.
- ASALE, *Diccionario de americanismos*: regional variants.
- Jacinto source: `jacinto-core/src/linting/spanish/`,
  `jacinto-core/src/linting/lint_group/mod.rs`,
  `jacinto-core/src/weir/`, `jacinto-core/src/dict_word_metadata.rs`,
  `tools/build_spanish_dictionary.py`, `tools/spanish_morphology.txt`,
  `jacinto-core/tests/corpus.rs`.

*All Spanish examples and rule descriptions in this report are original and
were written for this catalogue; no proprietary rule text was reproduced.*
