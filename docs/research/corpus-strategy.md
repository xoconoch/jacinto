# Spanish QA corpus strategy for Jacinto

**Current state:** the clean gate is four generic Spain-neutral documents, 329 words, `MAX_LINTS = 0`. The registry currently contains **28 Spanish linters**, not 19 (the brief is stale; it also lists `haber_si`, `language_case`, `month_day_case`, `opening_marks`, `se_que`, `aun_no`, `clitic_order`, `ha_participle`, `preposition_regime`). One FP at this size is **3.0 per 1000 words**, so the gate catches breakage but cannot measure precision. `Dialect` already has `Spain`, `Mexico`, `Argentina`, but all 28 rules run for all three; dialect only changes the dictionary.

## 1. Sources that permit redistribution

| Source | Genre / dialect | License | Conditions |
|---|---|---|---|
| [Gutenberg ES](https://www.gutenberg.org/browse/languages/es), [Wikisource](https://es.wikisource.org/) | Literature; ES/MX/AR | PD (check term); Wikisource contributions CC BY-SA 4.0 | Cite author/work/URL; strip Gutenberg trademark |
| [BOE](https://www.boe.es/buscar/act.php?id=BOE-A-1978-31229) | Government; ES | Reuse conditions (commercial/non-commercial) | “Fuente: Agencia Estatal BOE”; say consolidated text is informative; give update date; no official claim |
| [DOF / Diputados](https://www.diputados.gob.mx/LeyesBiblio/pdf/CPEUM.pdf) | Government; MX | Official texts not protected, LFDA art. 14.8 | Cite DOF; adhere to official text |
| [Argentina.gob.ar](https://www.argentina.gob.ar/acerca) | Government/news; AR | CC BY 4.0 | Credit, link, indicate changes |
| [EUR-Lex](https://eur-lex.europa.eu/content/legal-notice/legal-notice.html?locale=es) | Government/technical; EU | CC BY 4.0 | Credit EU, link, changes |
| [SINC](https://www.agenciasinc.es/Sobre-SINC/Licencia-CC) | Science news; ES | CC BY 4.0 (exclude EFE content) | Cite SINC + author, link |
| [Global Voices ES](https://es.globalvoices.org/) | News; LatAm | CC BY 3.0 | Author + original link at top; changes |
| [Wikinoticias](https://es.wikinews.org/) | News; LatAm/ES | CC BY 4.0 after 25-09-2005; older 2.5 | Link, changes; quality varies |
| [Wikipedia ES](https://es.wikipedia.org/) | Encyclopedic; all | CC BY-SA 4.0 | Link, changes, share-alike; isolate in `third-party/` |

True CC0 Spanish prose is scarce; PD is the practical equivalent. **Avoid:** The Conversation (CC BY-ND), BVMC (edition rights reserved), `eldiario.es` (CC BY-NC), RAE/Fundéu. Short attributed samples are in `samples.md`.

**Fetch/normalize:** pin URL + revision/oldid + date + SHA-256 in `sources.toml`; take 200–400-word excerpts, never full works. Use `action=raw` (Wikisource), `prop=extracts&explaintext=1` (Wikipedia), `?tn=1`/PDF (BOE, DOF). Strip nav, refs, captions, templates, `cita requerida`, zero-width spaces. UTF-8 NFC, LF, single spaces; keep `«»`, `¿¡`, accents. Fix real typos by hand; record edits. CI never downloads.

## 2. Layout

```text
tests/corpus/
  README.md  ATTRIBUTION.md  sources.toml
  gold/                     # 1–2k words, hand-vetted, zero lints
  clean/es-ES|es-MX|es-AR/{literature,government,news,encyclopedic,technical}/
  errors/{grammar,orthography,punctuation,dialect-negatives}.jsonl
  third-party/              # Wikipedia/SA, separate notice
```

Filenames `source-slug-year.md`; dialect/genre inferred from path, so the harness walks the tree instead of hard-coding files. Target 8–10k words per dialect (30k total, ~250 KB), then 40–50k. One excerpt per source, 200–400 words, cap 500.

## 3. Error corpus and CI harness

One JSON object per line:

```json
{"id":"es-grammar-dequeismo-001","dialect":"es-ES","genre":"grammar","category":"Grammar","rule":"SpanishDequeismo","input":"Creo de que vendrá.","output":"Creo que vendrá.","expect_lints":1}
{"id":"es-AR-voseo-001","dialect":"es-AR","genre":"dialect","category":"Regionalism","rule":null,"input":"Vos tenés razón y podés venir cuando quieras.","expect_lints":0}
```

`category` deserializes into `LintKind`. `rule` is the registered linter name; **prerequisite:** add a stable rule id to `Lint` (today it has only kind, message, span, suggestions). Without it, per-rule recall is impossible; the harness can still match category + span + suggestion.

Harness (Rust integration test, offline):
1. Walk `clean/**/*.md`; infer dialect/genre; count words; run `LintGroup::new_curated`.
2. `gold/`: zero lints in `Agreement`, `Grammar`, `WordChoice`, `Spelling`.
3. `clean/`: compute `lints / words * 1000`; compare per-genre budgets.
4. `errors/*.jsonl`: assert `lint_kind == category`; apply the expected lint’s suggestion; assert exact `output`; extra lints are FPs.
5. Metrics: recall = corrected/total; correction accuracy = exact outputs/cases; clean FP = lints/1000 words; error precision = expected/all emitted.
6. Gates: recall ≥95% overall, ≥90% per rule (≥20 cases/rule); correction accuracy ≥98%; clean FP ≤1.0/1000; zero grammar/spelling FPs on `gold/`; extra lints ≤2%.
7. `baseline.json`; fail on >5% relative regression; update only with `UPDATE_CORPUS_BASELINE=1`. `just test-corpus` (<2 s); larger runs nightly.

## 4. Budgets and growth

| Genre | Words | Grammar/spelling | Style | Total |
|---|---:|---:|---:|---:|
| Government/legal | 8k | 0 | 0.2/1000 | 0.2 |
| News/essay | 10k | 0 | 0.5/1000 | 0.5 |
| Literature | 8k | 0 | 1.0/1000 | 1.0 |
| Encyclopedic | 8k | 0.5/1000 (names) | 1.0/1000 | 1.5 |
| Technical | 8k | 0 | 0.5/1000 | 0.5 |

Overall cap **1.0/1000**, hard fail 1.5. At 40k words that is 40 lints; zero FPs in 10k words only proves ≲0.3/1000 (rule of three), so 30–50k is the minimum. Grow by 2–4 excerpts per dialect per quarter; cap each source at 500 words; deduplicate with SHA-256 + 5-gram shingles; keep frozen `v1`. `sources.toml` + a non-CI fetch script reproduce excerpts; no PDFs/binaries/full corpora. Cap corpus ~2 MB.

## 5. Dialect pitfalls

- **Voseo:** `vos tenés`, `sos`, `hablás`, `decís`, `vení`, `andá`, `decime`, `contame`, `fijate`; `ustedes` as informal plural. Never typos/nonstandard; add to AR dictionary; test all three configs.
- **Leísmo:** RAE accepts `le/les` for a masculine person direct object (`A Juan le vi`; plural less frequent but accepted). Do not flag it. `la dije` (laísmo) and `lo dije a ella` (loísmo) are errors; only rule those with clear context.
- **Regional lexicon:** `ordenador/computadora`, `móvil/celular`, `coche/carro/auto`, `piso/departamento`, `nevera/refrigerador`, `patata/papa`, `zumo/jugo`, `bolígrafo/lapicero/pluma`, `gafas/lentes`, `conducir/manejar`, `subte/metro`, `colectivo/autobús/camión`, `banqueta/acera/vereda`, `palta/aguacate`, `frutilla/fresa`, `plata/lana/dinero`. Accept all.
- **`solo/sólo`:** modern norm writes `solo`; tilde only in genuine ambiguity. Accept both; never a Spelling error. BOE’s 1978 text has `sólo`/`éstas/aquéllos`: use as true-negative, not correction target.
- **Demonstratives:** `este/ese/aquel` without tilde; old `éste/ése/aquél` appears in legal/historical prose. Accept; no auto-correct.
- **Context accents:** `aún/aun`, `más/mas`, `tú/tu`, `mí/mi`, `sí/si`, `dé/de`, `sé/se`, `qué/que`, `cómo/como`, `dónde/donde`, `cuándo/cuando`, `porqué/porque/por qué/por que`. Require POS/context.
- **`el agua/hacha/águila`:** feminine with stressed initial /a/ takes `el`, but `la misma`, `las aguas`; test exceptions.
- **Impersonal plurals:** `hubieron`/`habían` vs plural subject (`Ellos habían llegado`); `hubieron de` = `tuvieron que`; `habemos` restricted. Test both directions.
- **`dequeísmo`/`queísmo`:** include voseo triggers (`decís`, `pensás`) and correct `me di cuenta de que`.
- **`sino` vs `si no`:** `No solo… sino también` vs `Si no querés, no vayas`.
- **Regional gender/usage:** `el/la sida`, `el/la internet`, `el/la COVID` vary; avoid rules. `coger` is taboo in AR/MX but not grammar. `guagua` = baby in Chile, bus in the Caribbean; never synonym-correct.

**Next steps:** move the four files to `gold/`; add 6–9 CC BY/PD excerpts per dialect; add one case per rule (28) + 30 dialect negatives; add the walker/budget harness; add `rule_id`; set first budgets/baseline.
