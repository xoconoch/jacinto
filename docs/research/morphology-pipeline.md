# Spanish morphology pipeline — research report

**Bottom line:** no source gives complete Spanish gender + verb TAM under a permissive licence. RLA-ES is spelling-only; Wiktionary/kaikki is the practical source for noun/adjective gender and verb person/number/tense/mood; UD is validation. Recommended: kaikki → frequency-filtered TSV → conservative Rune flags, with CC BY-SA legal review.

## Licence / coverage / conversion

| Source | Licence | Coverage | Conversion |
|---|---|---|---|
| **RLA-ES** `es_ES` — https://github.com/sbosio/rla-es | MPL-1.1 **or** GPL-3+ **or** LGPL-3+ | 71,934 stems; `unmunch` gives 865,313 unique forms; 6,690 affix rules | Spelling only. `.dic`/`.aff` have **no morphological fields**; `G` derives feminine, `S` plural, `R/E/I/X/D` verb forms, but no POS/gender/TAM tags. |
| **morph-fst** — https://github.com/CoderDayton/morph-fst | Apache-2.0 code; `data/spanish.morph` MPL-1.1 | 36,280 lemmas, 1,041,540 forms | UD-ish `V;IND;PRS;1;SG`, `N;SG`, `ADJ;SG`; **no noun/adjective gender**. |
| **Wiktionary/kaikki** — https://kaikki.org/dictionary/Spanish/kaikki.org-dictionary-Spanish.jsonl.gz | CC BY-SA 4.0 + GFDL | 775,464 words, 879,175 senses; 8,850 verb tables; 92,024 gendered noun lemmas; 75,038 adjective lemmas | Direct: `pos`, `head_templates` (`m`/`f`), `forms[]` tags, `senses[]`. 1.0 GB JSONL; 102.5 MB gzip. |
| **UD AnCora** — https://github.com/UniversalDependencies/UD_Spanish-AnCora | CC BY 4.0 per `LICENSE.txt`; README says GNU inherited — conflicting | 547,558 tokens, 38,806 forms, 25,959 lemmas; 2,235 verb lemmas | Gold features; only corpus occurrences, not paradigms. Validate/disambiguate. |
| **UD GSD** — https://github.com/UniversalDependencies/UD_Spanish-GSD | CC BY-SA 4.0 | 423,258 tokens, 45,480 forms, 34,111 lemmas | Automatically tagged; lower authority. |
| **olea/lemarios** — https://github.com/olea/lemarios | Public-domain dedication | 10,783 verb lemmas, 543,570 forms; no features | Surface fallback. Conjugations were scraped from RAE pages; provenance needs review. |
| **esMorph** — https://github.com/SergeyShk/esMorph | MIT code; dictionary CC BY-SA 4.0 | 5.3 MB wheel; full analyses/forms | Easy converter, but overgenerates archaic forms (`fablar`, `fablava`); filter. |
| **doozan/spanish_data** — https://github.com/doozan/spanish_data | CC-BY-4.0 repo; `frequency.csv` says CC-BY-SA 3.0 | 25,018 lemmas, 159,351 surfaces with POS | Ranking only; 88.7% of surfaces are in kaikki (verbs 91.2%, nouns 99.2%, adjectives 99.6%). |
| **Fred Jehle** — https://github.com/ghidinelli/fred-jehle-spanish-verbs | CC BY-NC-SA 3.0 | 600 verbs, 11k forms | **Reject** (NonCommercial). |
| **SVMorph** — https://github.com/CoDaS-Lab/SVMorph | No licence | ~1,000 verbs | **Reject** until licensed. |

Frequency: existing `hermitdave/FrequencyWords` `es_50k.txt` is MIT code / CC BY-SA 4.0 content; use at build time. `doozan` adds lemma ranks but another CC-BY-SA source. Avoid SUBTLEX-ESP (research/non-commercial).

## Findings

- **RLA-ES cannot answer “is `libro` masculine?” or “is `hablaba` 1st or 3rd person?”** `unmunch` gives spellings only. `morph-fst` recovers verb TAM and plural, but loses lexical gender.
- **kaikki has what is needed**: verb `forms` like `{"form":"hablo","tags":["first-person","indicative","present","singular"]}`; nouns with `head_templates:[{"name":"es-noun","args":{"1":"m"}}]` and plural forms. Caveats: form-of records, obsolete/dialectal forms, `padre`→`madre` being another lemma, clitics, and `el/la` nouns.
- **UD AnCora validates well.** On AnCora dev, the top-1,000-verb sample matches **99.95%** of finite feature sets on covered tokens; the top-5,000-nominal sample matches **99.96%** of gender/number (common-gender adjectives as wildcards). Coverage: 94.5% of AnCora finite verb tokens, 81.6% of nominal tokens.

## Recommended pipeline

1. Cache `kaikki.org-dictionary-Spanish.jsonl.gz` (102.5 MB) with a pinned SHA-256; stream it, never commit the dump.
2. Filter:
   - Nouns: exactly one gender; lemma + `plural` forms; drop `feminine` counterparts and proper names; leave `el/la` ambiguous nouns (`frente`, `capital`, `orden`, `cura`) unannotated.
   - Adjectives: four-form → M/F × S/P; invariable (`feliz`, `libre`) → no gender, S/P.
   - Verbs: keep `source=conjugation`; drop `obsolete, archaic, dialectal, alternative, combined-form, table-tags, negative, vos-form, voseo`; drop multiword/clitic forms. Keep infinitive, gerund, past participle, finite indicative/subjunctive/imperative/conditional.
3. Rank with `es_50k` by summing a lemma’s form counts. Include all lemmas, all forms of top ~1,000–1,500 verbs and top ~5,000–8,000 nominals; full paradigms (~1M forms) are too large.
4. Write `tools/spanish_morphology.tsv` (gzip, derived facts only):
   `surface  lemma  pos  gender  number  verb_form  mood  tense  person  lemma_rank  lemma_freq  source`
5. In `build_spanish_dictionary.py`: read TSV, merge duplicate surfaces conservatively (intersection of gender/number/mood/tense/person), let `spanish_morphology.txt` overrides win, emit `word/FLAGS`.
6. Add `SpanishVerbData { mood, tense, person, number, non_finite }` under `VerbData.spanish`; add `Mood`, `Tense`, `NonFiniteVerbForm`; merge in `VerbData::or`; extend `annotations.es.json` and the allowed-flag check.
7. Add 15+ metadata tests, AnCora validation, and `just test-corpus`.

### Rune flags

| Flag | Meaning | Flag | Meaning |
|---|---|---|---|
| `V` | verb | `n/g/d` | infinitive/gerund/past participle |
| `i/u/m/c` | indicative/subjunctive/imperative/conditional | `e/t/f/w` | present/preterite/imperfect/future |
| `1/2/3` | person | `S/P` | singular/plural (top-level + verb) |

`annotations.es.json`:
```json
"V": {"metadata": {"verb": {}}},
"i": {"metadata": {"verb": {"spanish": {"mood": "Indicative"}}}},
"S": {"metadata": {"grammatical_number": "Singular",
                    "verb": {"spanish": {"number": "Singular"}}}}
```

**Limit:** one Rune entry holds one value per field. Syncretic forms (`hablaba` 1/3 sg; `casas` noun pl vs verb 2 sg) cannot carry both readings; emit only shared features (`hablaba/VifS`, `casas/Vie2FN`). For exact analyses, keep the TSV sidecar or make `VerbData.spanish` a `SmallVec<[SpanishVerbData; 2]>`.

### Sample rows

```text
hablar  hablar  verb  -  -  Inf  -  -  -  16  1051556  kaikki
hablo   hablar  verb  -  S  Fin  Ind  Pres  1  16  1051556  kaikki
hablaba hablar  verb  -  S  Fin  Ind  Imp   1  16  1051556  kaikki
hablado hablar  verb  M  S  Part  -  Past  -  16  1051556  kaikki
libro   libro   noun  M  S  -  -  -  -  128  143250  kaikki
libros  libro   noun  M  P  -  -  -  -  128  143250  kaikki
bueno   bueno   adj   M  S  -  -  -  -  55  259609  kaikki
feliz   feliz   adj   -  S  -  -  -  -  110  159733  kaikki
```

Rune: `hablar/Vn`, `hablo/Vie1S`, `hablaba/VifS`, `hablado/VdSM`, `libro/MSN`, `libros/MPN`, `bueno/MSA`, `feliz/SA`.

Samples: `sample_verbs_top1000.tsv` (999 lemmas, 66,266 rows), `sample_nominals_top5000.tsv` (3,371 nouns + 1,359 adjectives, 11,342 rows), `sample_rune.dict` (64,896 surfaces), `annotations.es.proposed.json`, `tsv_to_rune.py`, `build_samples.py`.

## Legal review required

- **CC BY-SA:** the derived TSV/dictionary is a derivative database; keep it CC BY-SA 4.0 with notices; do not relicense as Apache-2.0. Confirm Apache code + CC BY-SA data.
- **MPL-1.1:** RLA-ES/morph-fst data has file-level copyleft/notice obligations; compatibility with Apache-2.0 needs counsel.
- **AnCora:** `LICENSE.txt` says CC BY 4.0; README says GNU inherited. Resolve before use.
- **olea:** public-domain dedication may not clear RAE-scraped conjugations.
- **Frequency selection:** CC BY-SA counts may make the selection derivative.
- **Proper names / EU database rights:** filter names; confirm sui-generis rights.
