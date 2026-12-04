# Spanish Syllabification and Stress: Implementation Spec

Scope: orthographic syllabification and accentuation for Jacinto's Spanish-only
engine. Target RAE 2010 practice, not phonetic transcription. Pure Rust, no NLP
dependency.

> **Implementation status (2026-12):** implemented in
> `jacinto-core/src/syllables.rs`. All 570 vectors in
> `jacinto-core/tests/syllables/vectors.json` pass, and the exhaustive
> hiatus/diphthong/triphthong tests in that module are green. The accentuation
> rules built on it are `SpanishStressAccent`, `SpanishCommonAccents`,
> `SpanishDeTilde`, `SpanishSiTilde`, `SpanishMasTilde`, and
> `SpanishPorQueFamily`.

## 1. Normalization and units

Operate on a word token (`TokenKind::Word`) as `&[char]`. Lowercase for lookup
but keep original characters for suggestions. Reject digits and internal
punctuation.

Build units left to right:

- `ch`, `ll`, `rr` are one consonant unit.
- `qu`/`gu` before `e/i` are one onset unit; the `u` is silent and not a vowel.
  `gü` before `e/i` is one onset unit; `ü` is a glide, not a nucleus
  (`pin-güi-no`, `a-ve-ri-güéis`).
- Vowels are `a e i o u` and `á é í ó ú`. `ü` is never a nucleus after `g`.
- `y` is a consonant (`ma-yor`), except word-finally after a vowel, where it is
  a glide (`rey`, `buey`, `U-ru-guay`). Consonant + `y` loanwords are lexical
  exceptions (`whis-ky`).
- `h` is transparent: remove it before nucleus/consonant counting and reinsert
  it at its original position. It belongs to the onset of the syllable holding
  the following vowel (`a-dhe-si-vo`, `cohi-bir`, `bú-ho`, `a-ho-ra`). Word-
  initial `h` is the onset (`ho-la`).

## 2. Nuclei: diphthongs, triphthongs, hiatus

Scan maximal vowel sequences, ignoring an intervening `h`. Apply left to right:

- Open (`a e o`) + open, or two identical vowels: **hiatus**.
- Open + closed (`i u`) or closed + open: **diphthong**, unless the closed vowel
  carries an acute accent (`í`, `ú`), then **hiatus**.
- Closed + closed, different (`ui`, `iu`): **diphthong**, even when one is tonic.
  If a tilde is required it goes on the second vowel (`cuí-da-te`, `ben-juí`).
- Closed + open + closed, closed vowels unstressed: **triphthong**
  (`es-tu-diáis`, `a-ve-ri-güéis`, `U-ru-guay`, `buey`, `miau`). An acute accent
  on a closed vowel breaks it.
- `h` changes nothing: `de-sahu-cio` (diphthongs), `pro-hí-bo` and `bú-ho`
  (hiatus).

`ia ie io ua ue uo ai ei oi au eu ou` are diphthongs when the closed element is
unstressed. `aa ee ii oo uu ae ao ea eo oa oe` are always hiatus.

## 3. Consonant assignment

Between two nuclei, count consonant units (digraphs count once):

- 0: separate syllables.
- 1: onset of the next syllable.
- 2: if both form a legal onset, both go to the next; otherwise first is coda,
  second onset.
- 3: if the last two form a legal onset, first is coda and last two are onset
  (`es-plen-dor`, `com-pra`); otherwise first two are coda, last is onset
  (`ins-tar`, `pers-pi-caz`, `ist-mo`).
- 4: first two coda, last two onset when legal (`abs-trac-to`, `cons-truir`);
  otherwise first three coda, last onset.

Legal onsets: `pr br tr dr kr gr fr pl bl kl gl fl`, plus `tl` as a regional
variant (`a-tlas`/`at-las`, `a-tle-ta`/`at-le-ta`). Word-initial consonants are
onset; word-final consonants are coda. `x` is onset between vowels (`e-xa-men`),
but coda before a consonant, including silent `h` (`ex-tra-...`, `ex-hi-bir`).

## 4. Prefixes and compounds

Default is the phonotactic pass. RAE also allows a morphological boundary in
productive prefixed/compound words. Implement a closed prefix table:

- `sub-`/`post-` + base starting `r/l`: boundary after the prefix
  (`sub-ra-yar`, `sub-lu-nar`, `post-ro-mán-ti-co`; also `su-bra-yar`,
  `su-blu-nar`, `pos-tro-...`).
- Compounds: `ciudad-re-a-le-ño` (also `ciu-da-dre-a-le-ño`).
- `des-` + `h`: `des-ha-cer`, `des-hi-dra-tar`, `des-hie-lo`; `re-` + `h`:
  `re-ha-cer`; `sobre-` + `h`: `so-bre-hu-ma-no` or `so-brehu-ma-no`.
- Consonant-final prefix + vowel-initial base: consonant joins the vowel
  (`su-bal-ter-no`, `su-bo-fi-cial`).
- Vowel-final prefix + vowel-initial base: ordinary diphthong rules, with an
  accepted alternative (`reins-ta-lar`/`re-ins-ta-lar`,
  `rein-cor-po-rar`/`re-in-cor-po-rar`, `coin-ci-dir`/`co-in-ci-dir`).

Either accepted variant may be canonical; `also_valid` records the alternative.

## 5. Stress and the written accent

If the word has an acute accent, the stressed syllable is the one containing
that vowel. Otherwise:

- **Aguda**: ends in a consonant other than `n`/`s`; stress the last syllable.
- **Llana**: ends in `n`, `s`, or a vowel; stress the penultimate syllable.
- **Monosyllable**: one syllable; no accent unless diacritic.
- **Esdrújula / sobresdrújula**: stress the antepenultimate/earlier syllable;
  always accented.

A tilde is required when:

- Aguda ends in vowel, `n`, or `s`: `ca-fé`, `ca-mión`, `com-pás`.
- Llana ends in a consonant other than `n`/`s`: `ár-bol`, `lá-piz`, `cár-cel`.
- Llana ends in `-s` preceded by a consonant: `bí-ceps`, `ré-cords`, `có-mics`.
- Esdrújula/sobresdrújula: always (`mé-di-co`).

Placement: open vowel of a diphthong/triphthong; second vowel of `ui`/`iu`;
tonic vowel of a hiatus (`dí-a`, `ba-úl`, `ra-íz`). A hiatus with tonic closed
vowel (`í`/`ú`) always takes a tilde, even if the ending rule would not require
one (`ca-í-da`, `a-ún`).

Diacritic pairs are lexical: `el/él`, `tu/tú`, `mi/mí`, `si/sí`, `se/sé`,
`de/dé`, `te/té`, `mas/más`, `aun/aún`, `que/qué`, `quien/quién`,
`cual/cuál`, `como/cómo`, `cuando/cuándo`, `donde/dónde`, `cuanto/cuánto`,
`porque/porqué`, `conque/con que`. RAE 2010 removed the tilde from `solo` and
demonstratives (`este, ese, aquel`); write them unaccented even in ambiguity.
`sólo`, `éste`, `ése`, `aquél` are legacy style. The conjunction `o` between
numerals is unaccented.

## 6. Disputed and RAE-changed forms

Since 2010 these are monosyllables, no tilde: `guion`, `truhan`, `ion`, `Sion`,
`fie`, `fio`, `lio`, `lie`, `crie`, `crio`, `guie`, `guio`, `hui`, `rio`,
`riais`, `liais`, `fiais`, `fieis`, `guiais`, `guieis`. The older `guión`,
`truhán`, `ión`, `Sión`, `fié`, `fió`, `lió`, `lié`, `crié`, `crió`, `guié`,
`guió`, `huí`, `rió`, `riáis`, `liáis`, `fiáis`, `fiéis`, `guiáis`, `guiéis`
are obsolete. `híbrido` is esdrújula (`hí-bri-do`). `aún` (todavía) is `a-ún`,
accented; `aun` (incluso) is one syllable. `rehúso`, `rehúsa`, `rehúyen`,
`rehúyo` are hiatus with tonic `u`; `rehusar` is `rehu-sar` (diphthong), while
`rehuir` is `re-huir` or `re-hu-ir`. `tl` is `at-las` by default, `a-tlas` as a
regional variant. `whisky` is a loanword exception: llana ending `-y`, no tilde.

## 7. Test vectors

`vectors.json` has 570 validated rows; `vectors.csv` mirrors them. Fields:
`word`, `split` (hyphen-joined), `syllables` (array), `stress` (1-based),
`accent_syllable` (1-based or null), `accent_char` (1-based Unicode index or
null), `accent` (character or null), `kind`, `also_valid`, `obsolete`, `notes`, `tags`.

Coverage: 98 basic stress, 93 hiatus, 76 clusters, 69 diphthongs, 62 diacritic
pairs, 56 edge cases, 49 `h` words, 48 disputed/legacy forms, 32 prefix cases,
28 triphthongs, 3 `tl` cases. Every row was checked for split concatenation,
stress class, accent syllable, accent character.

## 8. Rust API and integration

Add `jacinto-core/src/syllables.rs`, with public re-exports in `lib.rs`:

```rust
pub struct Syllable { pub span: Range<usize>, pub onset: Range<usize>,
    pub nucleus: Range<usize>, pub coda: Range<usize> }
pub struct Syllabification { pub syllables: Vec<Syllable>,
    pub stress: usize, pub accent: Option<usize> }
pub enum StressClass { Monosilaba, Aguda, Llana, Esdrujula, Sobresdrujula }
pub enum AccentIssue { Missing { at: usize }, Unexpected { at: usize },
    WrongVowel { expected: usize, found: usize } }
pub fn syllabify(word: &[char]) -> Option<Syllabification>;
pub fn stress_class(word: &[char]) -> Option<StressClass>;
pub fn check_accent(word: &[char]) -> Option<AccentIssue>;
```

Use `&[char]` to match `Span<char>`; add a `&str` wrapper for tests. Keep the
prefix table and disputed forms in `static` slices or a `match`. `syllabify` is
O(n) and allocates only the syllable vector.

Integration:

1. Register `pub mod syllables;` and re-export the types in `lib.rs`.
2. Add `linting/spanish/stress_accent.rs` with `SpanishStressAccent`
   implementing `Linter`; iterate `TokenKind::Word`, skip URLs/emails and
   all-caps initials, call `check_accent`, and suggest
   `Suggestion::replace_with_match_case`.
3. Export from `linting/spanish/mod.rs`; register in
   `linting/lint_group/mod.rs` with `out.add("SpanishStressAccent", ...)` and
   add it to the Spanish default-enabled list.
4. Reuse the engine in `SpanishInterrogativeAccents`, `SpanishAunNo`,
   `SpanishMiAccent`, `SpanishTeTilde`, `SpanishTuAccent`, `SpanishSinoSiNo`,
   and `SpanishPorqueQuestion`.
5. Add unit tests in `syllables.rs`, linter tests in `stress_accent.rs`, and
   clean prose to `jacinto-core/tests/corpus/`. No `jacinto-ls` changes.

Sources: RAE/ASALE *Ortografía* 2010 §§2.2, 3.4; *Libro de estilo* (división
silábica); *DPD* entries for `rehusar`, `reunir`, `rehuir`.
