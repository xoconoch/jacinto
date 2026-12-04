# Spanish POS tagging and noun chunking for Jacinto

Research report, 2026-12-04. No repository files were modified. All experiments
ran outside the repo under `/tmp/opencode/research/pos/`.

## TL;DR

1. **The current pipeline is shipping English models into a Spanish product.**
   `jacinto-brill` embeds an English Brill tagger/chunker and an English
   Burn BiLSTM chunker. On Spanish AnCora, the embedded tagger scores **17.4%
   UPOS accuracy** and returns `None` for 48.8% of tokens. Any rule that starts
   using `pos_tag` today would be poisoned. This must be fixed before POS work
   is exposed to rules.

2. **Retraining Brill on UD Spanish-AnCora is feasible but not enough with the
   current templates.** The model format and feature templates are
   language-neutral; the blockers are data preparation (multiword tokens), a
   few Unicode/index bugs, and weak feature templates. A 40-epoch retrain on
   the full AnCora train split scores **91.1% UPOS on dev (91.1% test)**, only
   +1.1 points over the most-frequent-tag baseline and far below the 95%+
   usually expected from a Brill tagger. The model is 0.9 MB of JSON and needs
   no new runtime dependency, but its ceiling is capped by `None` for OOV words
   (Brill patches cannot create a tag where the base has none) and by the lack
   of suffix features.

3. **A native Spanish tagger already exists and is much better.** `esMorph`
   (pure Rust, MIT code, CC BY-SA 4.0 dictionary, 4 MB) scores **98.0% UPOS on
   AnCora** and, unlike Brill, returns gender, number, person, tense, mood and
   verb-form features. It runs at ~189k tokens/s in context and adds ~12.5 MB
   resident memory. It is young (0.7.0, first published 2026-11) but is the
   best fit for Jacinto's actual need: agreement and verb constructions need
   morphology, not just a UPOS label.

4. **Do not integrate Stanza, FreeLing or spaCy at runtime.** They are 20 MB-
   642 MB model downloads plus Python/C++ runtimes; spaCy's Spanish models are
   GPL-3.0 and FreeLing is AGPL-3.0, both raising license conflicts with
   Jacinto's Apache-2.0 distribution. UDPipe is smaller but its models are
   non-commercial/treebank-licensed. These tools are only worth using at build
   time to generate a lexicon.

5. **Noun chunking does not need a neural model or a retrained Brill chunker.**
   The Brill chunker plateaus at 85.3% token accuracy / 53.3% exact-span F1.
   A deterministic "nominal UPOS run containing a noun/pronoun head" heuristic
   gets 81.7% token accuracy and **73.8% exact-span F1** with gold tags, and
   **71.9%** end-to-end with esMorph tags, with no model at all. Use the
   heuristic for v0.1; revisit a learned chunker only if rules need finer
   PP/coordination boundaries.

**Recommendation.** The Brill retrain missed the 93.5% gate (91.1% dev), so do
not make it the primary tagger. For v0.1, integrate **esMorph** behind a
`PosTagger` trait, keep the Brill model as a feature-flagged fallback, replace
the Burn chunker with the deterministic POS chunker, and use the tags/features
in a handful of high-precision rules. The only reason to ship the Brill retrain
first is a hard "no new dependency" constraint; in that case accept ~91% UPOS,
add an OOV suffix guesser and suffix features before expecting it to improve,
and restrict v0.1 rules to closed-class homophones and determiner/adjective
agreement. Post-v0.1, extend the esMorph features to subject-verb agreement,
ser/estar, passive/impersonal *se*, periphrasis and participle agreement.

---

## 1. What exists today

### 1.1 Data model

`jacinto-core/src/dict_word_metadata.rs` already has the right hooks:

```rust
pub struct DictWordMetadata {
    // ... noun/pronoun/verb/adjective/... data ...
    pub gender: Option<Gender>,                 // Spanish addition
    pub grammatical_number: Option<GrammaticalNumber>, // Spanish addition
    pub np_member: Option<bool>,                // chunker output
    pub pos_tag: Option<UPOS>,                  // tagger output
}
```

`TokenKind::Word(Option<DictWordMetadata>)` stores this per word token, and
`DictWordMetadata::infer_pos_tag()` derives a UPOS from unambiguous dictionary
metadata (e.g. `noun: Some` + `is_proper: None` → `NOUN`).

`jacinto-core/src/patterns/upos_set.rs` already exposes a `UPOSSet` pattern
that matches on `metadata.pos_tag`. No Spanish rule uses it yet.

### 1.2 Runtime flow

`Document::parse()` in `jacinto-core/src/document.rs` (lines ~175-212) does,
for every sentence:

1. Build `token_strings` from every non-whitespace token.
2. `brill_tagger().tag_sentence(&token_strings)` → `Vec<Option<UPOS>>`.
3. `burn_chunker().chunk_sentence(&token_strings, &token_tags)` → `Vec<bool>`.
4. For each `TokenKind::Word`, look up dictionary metadata and set:
   ```rust
   inner.pos_tag = token_tags[ti].or_else(|| inner.infer_pos_tag());
   inner.np_member = Some(np_flags[ti]);
   ```

Two important consequences:

- **Only words present in the dictionary get metadata at all.** If lookup
  returns `None`, `*meta = found_meta` discards the tag. OOV names/verbs never
  receive `pos_tag`.
- **The statistical tag wins over the dictionary.** `token_tags[ti].or_else(...)`
  means a (currently English) tagger overrides `infer_pos_tag()` even when the
  dictionary is unambiguous. This is exactly backwards for known words.

`np_member` is currently consumed only by `Document::iter_nominal_phrases`
(and the CLI `nominal-phrases` command) and the deprecated `NominalPhrase`
pattern; no Spanish grammar rule uses it yet. `pos_tag` is used only by the
CLI `annotate` command and `UPOSSet`; no Spanish rule uses `UPOSSet` yet. Both
are greenfield hooks.

### 1.3 Model crates

`jacinto-brill/src/lib.rs` embeds:

- `trained_tagger_model.json` — English Brill tagger, 660 KB, 201 patches,
  26,900-word frequency dictionary.
- `trained_chunker_model.json` — English Brill chunker, 53 KB, 200 patches.
- `finished_chunker/model.mpk` + `vocab.json` — English Burn BiLSTM chunker,
  806 KB + 628 KB.

`jacinto-cli` has `--features training` subcommands:

```sh
jacinto-cli train-brill-tagger  <output> <epochs> <datasets...> [--candidate-selection-chance]
jacinto-cli train-brill-chunker <output> <epochs> <datasets...> [--candidate-selection-chance]
jacinto-cli train-burn-chunker  <output> <epochs> <datasets...> --test-file ... --dim ... --dropout ... --lr ...
```

### 1.4 Measured damage from the English tagger

Evaluation on UD Spanish-AnCora dev (54k tokens, merged multiword tokens to
match Jacinto's lexer):

| Model | UPOS accuracy | `None` rate |
|---|---:|---:|
| Embedded English Brill tagger | **17.40%** | 48.80% |
| Most-frequent-tag baseline trained on AnCora train | **89.96%** | 4.8% |

The English model tags Spanish `la` as `PROPN`, `es` as `None`, `grande` as
`NOUN`, etc. It is not merely useless; it is actively worse than no tagger.

---

## 2. Option A — retrain the existing Brill tagger/chunker

### 2.1 How language-agnostic is the code?

**Model format:** fully language-agnostic.

```json
{
  "base": { "mapping": { "word": "UPOS", ... } },
  "patches": [
    { "from": "PRON", "to": "SCONJ",
      "criteria": { "Combined": { ... } } }
  ]
}
```

The chunker format is the same but `base.counts` is a `UPOS -> isize`
NP-likelihood table and patches flip a boolean.

**Feature templates** (`jacinto-pos-utils/src/patch_criteria.rs`):

| Criterion | Meaning | Language-specific? |
|---|---|---|
| `WordIsTaggedWith { relative, is_tagged }` | token at offset has UPOS | No |
| `AnyWordIsTaggedWith { max_relative, is_tagged }` | any token in window has UPOS | No (but see bug) |
| `SandwichTaggedWith { prev, post }` | neighbors have UPOS | No |
| `WordIs { relative, word }` | exact word identity | No, but ASCII-only |
| `NounPhraseAt { is_np, relative }` | chunker only | No |
| `Combined { a, b }` | conjunction | No |

Candidate generation (`brill_tagger/patch.rs`, `brill_chunker/patch.rs`) also
uses only UPOS and word identity. Nothing in the JSON format or templates
assumes English. The language-specific parts are the training data, the
tokenizer alignment, and a handful of hardcoded English contractions
(`"n't"`, `"'ll"`, ...).

**Weaknesses for Spanish:**

- No suffix/prefix/capitalization features. Spanish is morphologically rich;
  `-ción`, `-mente`, `-ado/-ido`, `-ar/-er/-ir`, and person/number endings are
  exactly the signals a Brill tagger needs. The English implementation omits
  them; Brill's original English tagger used suffix features.
- `FreqDict` stores only the single most frequent tag per word. It cannot
  represent "que = PRON or SCONJ" or "la = DET or PRON", so the base tagger
  collapses 10% of types / 50.4% of tokens to one guess. A candidate-set or
  HMM base would be stronger.
- `WordIs` uses `eq_ignore_ascii_case` and `zip` without a length check:
  "casa" matches "casamiento" and `Él`/`él` do not match. Must fix before
  training Spanish.
- `AnyWordIsTaggedWith` iterates `min..max` (exclusive), so
  `max_relative: 1` checks only the token itself. Off-by-one.
- English contraction merging is hardcoded in both tagger and chunker training
  loops. It is harmless for Spanish text but does not handle the real Spanish
  issue: UD multiword tokens (`del`, `al`, `dárselo`, `hacerlo`).
- `UPOS::from_conllu` drops `X`; AnCora uses `X` for a handful of tokens
  (3 in train) and no `PART`. Negligible, but worth a comment/test.
- Tagset mapping: AnCora uses 16 UPOS tags (all except `PART`); GSD uses 17
  (including `PART` and `X`). `UPOS` in `jacinto-pos-utils` has no `X`, and
  `from_conllu(X)` returns `None`. For Spanish rules this is fine (X/PART are
  rare/foreign), but if you add `X` later, note that the Burn chunker hardcodes
  a 20-row UPOS embedding and must be retrained; Brill's format is unaffected.

### 2.2 Data and licensing

| Dataset | Sentences | Tokens | UPOS | License | Use |
|---|---:|---:|---|---|---|
| UD Spanish-AnCora train | 14,287 | 459,539 | manual, converted | **CC BY 4.0** | train |
| UD Spanish-AnCora dev | 1,654 | 54,256 | manual | CC BY 4.0 | tune/eval |
| UD Spanish-AnCora test | 1,721 | 54,455 | manual | CC BY 4.0 | final eval |
| UD Spanish-GSD | 16,013 | 423,258 | manual, converted | **CC BY-SA 4.0** | optional, share-alike |
| AnCora raw corpus | — | — | — | originally GNU; UD metadata now CC BY 4.0 | check attribution |

AnCora's UD metadata says CC BY 4.0; the GitHub README still carries the older
"GNU license inherited" sentence. Use the UD metadata/changelog (v2.9 changed
to CC BY 4.0), keep the Taulé et al. 2008 citation, and add a
`THIRD_PARTY_LICENSES`/`NOTICE` entry. If GSD is mixed in, the combined model
or lexicon may inherit CC BY-SA 4.0; for a clean v0.1, train on AnCora only.

No additional frequency list is needed for the tagger. A larger unlabeled
corpus only helps the `FreqDict`; AnCora's 34.5k types already cover 95.3% of
its own test tokens, and Jacinto's 122k dictionary supplies extra forms (but
those forms still need tags from AnCora, esMorph, or a suffix guesser).

### 2.3 Tokenization is the real data problem

UD AnCora contains 12,558 multiword tokens (1,095 types) in train: `del`, `al`,
`hacerlo`, `dárselo`, `convertirse`, etc. `rs-conllu` returns these as
`TokenID::Range` entries *in addition to* the syntactic words. The current
training code does not skip or merge them:

- `BrillTagger::epoch` pushes the range surface form with `upos = None`, then
  pushes `de`/`el` separately. Patch context sees an extra token; alignment
  between tokens and tags is shifted.
- `np_extraction::get_children` compares `TokenID::Single(i)` with
  `i - 1 == of_node`, assuming the token vector index equals ID-1. Range and
  empty tokens break that assumption. Since most AnCora sentences contain at
  least one range token, the gold NP labels used to train the chunker are
  frequently wrong.

Concrete fix: a normalization layer in `conllu_utils` that:

1. Drops `TokenID::Empty` rows.
2. Merges each `Range(s, e)` into one token with the range surface form and the
   first syntactic word's UPOS/features/head.
3. Renumbers single tokens sequentially and rewrites heads to the new IDs.

This produces a token stream that matches Jacinto's lexer (`del` is one word,
`hacerlo` is one word) and makes NP extraction correct. It is also the right
input for the Burn chunker if that is ever retrained.

### 2.4 Measured Brill results

Experiment setup: AnCora train; FreqDict base; Brill patches; 1% candidate
sampling; `threaded` feature for candidate scoring. Evaluated both on UD
syntactic tokens and on merged tokens that match Jacinto's lexer. Model written
as JSON.

| Configuration | Dev UPOS | Test UPOS | Notes |
|---|---:|---:|---|
| FreqDict only (most frequent tag) | 89.96% | — | 95.3% known coverage; 50.4% of tokens ambiguous |
| Brill, 1 epoch (3k-sentence subset) | 79.77% | — | undertrained / 15% OOV; not representative |
| **Brill, 40 epochs (full train, UD tokenization)** | **91.09%** | **91.07%** | 40 patches, 34,556-word base |
| Brill, 40 epochs (merged Jacinto tokenization) | 89.92% | 89.91% | `del`/clitics become OOV |
| Embedded English model | 17.40% | — | must be removed |

The +1.1-point gain from 40 patches is small because the base already returns
`None` for 4.8% of tokens (OOV) and Brill patches can only change an existing
tag. Even with perfect patches, the current architecture tops out near 95%;
reaching it needs an OOV guesser and suffix features.

Out of domain, the gap widens: on UD Spanish-PUD (Wikipedia-style text), the
same Brill model scores **85.29%** (7.6% `None`), while esMorph scores
**93.63%** on the same file. Brill's AnCora-tuned word frequencies do not
transfer to new vocabulary; esMorph's dictionary and suffix guesser do.

Per-tag dev accuracy is uneven: ADP 100%, DET 99.5%, CCONJ 99.8%, AUX 98.3%,
ADV 97.0%, NUM 96.4%, VERB 95.0%, NOUN 94.0%, PRON 91.3%, ADJ 88.2%, SCONJ
83.9%, PROPN 82.5%. Closed-class homophone rules (`el/él`, `mi/mí`, `se/sé`,
`de/dé`) are therefore viable even at 91% overall; adjective/proper-noun
distinctions and subject-verb agreement are not. The largest single confusion
is `que` (PRON vs SCONJ), which drives most of the SCONJ error; do not build
`queismo` rules on UPOS alone.

Training cost and size:

| Metric | Value |
|---|---|
| Train tokens | 469,669 (raw incl. ranges) / 453,040 (clean) |
| Candidate pool per epoch at 1% | 47,336 |
| Time per epoch (20 cores, threaded) | 37 s |
| 40 epochs | ~25 min |
| Single-threaded | ~2.5 h |
| Model size (34,556-word FreqDict + 40 patches) | **897 KB JSON** |
| Inference | < 1 ms/sentence typical |

The 40-epoch model's dev accuracy is **91.09%**, below the 93.5% gate. This is
a lower bound: it uses the current unnormalized training stream (range tokens
included). A normalized/merged retrain should recover roughly a point on
merged evaluation, but not the seven-point gap to esMorph. Do not ship it as
the primary tagger for grammar rules without further feature work.

**Why the ceiling is not higher with the current templates:** 50.4% of tokens
are ambiguous types; the base has no candidate set; OOV words (4.8% of dev) can
never receive a tag; and there are no suffix features. Adding
`WordEndsWith`/`WordStartsWith` criteria, an OOV suffix/capitalization guesser,
and a 2-3 candidate base is the minimum work needed to reach the mid-90s. That
is several days of work and still unlikely to match esMorph's 98%.

### 2.5 Brill chunker results

Gold NP labels were extracted with the repo's dependency heuristic after
merging multiword tokens (constituents: `det`, `amod`, `nummod`, `compound`,
`fixed`, `flat`, `acl`, `aux:pass`; roots: `NOUN/PROPN/PRON`).

| Chunker | Token accuracy | NP-token P/R/F1 | Exact-span P/R/F1 | Model |
|---|---:|---:|---:|---:|
| `UPOSFreqDict` base | 79.51% | 69.76 / 64.39 / 66.97 | 29.92 / 45.45 / 36.09 | 0.4 KB |
| Brill, 15 patches | 84.34% | 74.98 / 77.25 / 76.10 | 46.45 / 62.57 / 53.32 | 5.8 KB |
| Brill, 25 patches | 85.3% (token only; span not re-measured) | — | — | ~10 KB |
| Deterministic POS run, gold tags | 81.69% | 63.85 / 99.68 / 77.84 | 61.94 / 91.11 / **73.75** | code only |
| Deterministic POS run, esMorph tags | 80.90% | 63.15 / 97.98 / 76.80 | 60.57 / 88.32 / **71.86** | code only |
| All nominal UPOS, gold tags | 78.79% | 60.38 / 99.69 / 75.21 | 56.40 / 91.11 / 69.67 | code only |

The deterministic rule is simple:

> A maximal contiguous run of `DET|NUM|ADJ|NOUN|PROPN|PRON` is an NP if it
> contains at least one `NOUN|PROPN|PRON`; otherwise it is discarded.

It over-predicts NP membership (precision ~64%), but its exact-span recall is
91% and span F1 is 74%, far better than the learned chunker. For linting,
over-prediction inside a candidate NP is less dangerous than missing the NP
entirely, as long as rules only assert agreement when the head's feature is
known. If higher precision is needed, add "runs must start with DET/NUM/ADJ or
a head" and stop at `ADP/VERB/SCONJ/CCONJ/PUNCT`.

End-to-end, the heuristic's span F1 tracks tagger quality: 54.1% with the weak
1-epoch tagger, **64.2% with the 40-epoch Brill tagger**, **71.9% with esMorph
tags**, and 73.8% with gold tags. Even the Brill end-to-end number beats the
Brill chunker's 53.3%; esMorph is within 2 points of the gold-tag ceiling and
requires no trained chunker.

**Verdict:** do not retrain the Burn chunker for v0.1. It would need the same
tokenization fixes, likely hours of CPU training, and ~1.4 MB of model/vocab for a
result that a 30-line POS heuristic beats on span F1. Retrain the Brill chunker
only if a compact learned model is wanted for comparison (it is 6-10 KB).

---

## 3. Option B — integrate an offline Spanish tagger

### 3.1 Comparison

| Option | License | Footprint | Spanish UPOS (AnCora / PUD / COSER) | Runtime | Integration effort | Verdict |
|---|---|---|---:|---|---|---|
| **Brill retrain (AnCora)** | Apache-2.0 code; AnCora CC BY 4.0 data | 0.9 MB model, 0 deps | 91.09 / 85.29 / n/a | Rust, <1 ms/sent | 3-4 days (data prep + fixes) | Fallback |
| **esMorph 0.7** | MIT code; dictionary CC BY-SA 4.0 | 4 MB crate, 12.5 MB RAM | **98.01 / 92.94 / 93.33** (GSD 94.80) | Pure Rust, 189k tok/s | 2-3 days | **Recommended v0.1** |
| Stanza | Apache-2.0 model card; data licenses inherited | POS 21.9-44.3 MB; full pipeline 642 MB zip; 578 MB-1.6 GB RAM | 98.96 / 93.26 / 93.64 (GSD 95.40) | Python + PyTorch | 5-10 days (sidecar/IPC) | Build-time only |
| spaCy `es_core_news_sm` | MIT code; **GPL-3.0 models** | 12 MB (sm), 40 MB (md), 541 MB (lg); Python | 97.08 / 90.94 / 90.03 | Python | 5-10 days | Reject (GPL) |
| FreeLing 4.2 | **AGPL-3.0** | ~1.1 GB install; 771 MB es+common data | ~97% (Carreras 2004); modern similar | C++ FFI/sidecar | 5-10 days | Reject (AGPL/size) |
| UDPipe 2 | MPL-2.0 code; models non-commercial/treebank | 20.2 MB model | 99.05 / 97.10 (GSD; raw text) | C++ FFI (`udpipe-rs`) | 3-5 days | Possible but license/FFI risk |
| Dictionary-only | repo data | ~0.5-1 MB lexicon | 90.0 (most frequent) | Rust, µs | 1-2 days | Not enough alone; good complement |

Notes:

- **esMorph** is the standout. It is a Spanish morphological analyzer, not just
  a tagger: it returns lemma, UPOS and UD features (Gender, Number, Person,
  Tense, Mood, VerbForm, ...), handles clitics (`dámelo` → VERB + `da`/`me`/`lo`),
  contractions (`del` → ADP), unknown words by suffix/paradigm, and orders
  analyses with a small context BiLSTM. We spot-checked `La casa blanca es
  grande .`, `Del dicho al hecho hay mucho trecho .`, `Dámelo ahora .`,
  `Él es mi amigo , el mío .` and `No sé si sí .`; all tokens received the
  expected UPOS and gender/number features. Its dictionary is built from
  Wiktionary + AnCora + GSD. It is pure Rust (deps: `fst`, `memmap2`, `anyseg`
  optional), starts in 3.7 ms, and adds 12.5 MB RSS. Its weaknesses are
  maturity (0.7.0, first release 2026-11-10, 1 maintainer, 74 downloads) and
  the CC BY-SA 4.0 dictionary license.
- **Stanza** accuracy is excellent but the runtime is a non-starter for an
  editor LSP. It also pulls a 642 MB default pipeline; the POS-only model is
  21.9 MB but still needs Python + PyTorch. Use it only in a build script if
  you need to annotate a large word list.
- **spaCy** Spanish models are explicitly GPL-3.0 on the model page (because
  they are trained on AnCora). Shipping them with an Apache-2.0 binary is a
  license risk that needs a GPL compliance review. Even the 12 MB `sm` model needs CPython.
- **FreeLing** is AGPL-3.0 and ~1 GB installed. The license makes it a poor fit
  for a distributed Apache-2.0 editor.
- **UDPipe 2** is technically attractive (20 MB, 99% UPOS) but the model is
  distributed "free for non-commercial use" / under treebank-specific terms,
  and `udpipe-rs` requires a C++ toolchain. Not worth it over esMorph.
- **nlprule** has Spanish support but it is experimental, uses
  LanguageTool's tagset/disambiguation (not UD), and its binaries are LGPL.
  It is a grammar-rule engine, not a Spanish POS solution.

### 3.2 What "integration" means

For esMorph:

```rust
// jacinto-core/src/pos/esmorph_tagger.rs (new)
static DICT: LazyLock<esmorph::Dictionary> =
    LazyLock::new(|| esmorph::Dictionary::bundled().expect("esMorph dictionary"));

pub fn tag(sentence: &[String]) -> Vec<Option<PosTag>> {
    let Ok(analyses) = DICT.analyze_sentence(sentence) else {
        return vec![None; sentence.len()];
    };
    analyses.iter().map(|per_token| {
        let first = per_token.first()?;
        let ud = DICT.ud_tag(first.ud)?;
        Some(PosTag {
            upos: ud.pos().parse().ok()?,
            features: UdFeatures::from_esmorph(ud),
            confidence: first.prob as f32,
            source: PosSource::Esmorph,
        })
    }).collect()
}
```

The API returns `Vec<Vec<Analysis>>` per sentence (multiple analyses per token,
best first); use the first analysis and optionally a confidence threshold
(e.g. 0.8) for rules that assert errors. `Dictionary::open(path)` allows
shipping the 4 MB dictionary as a sidecar file instead of embedding it, which
makes the CC BY-SA data boundary cleaner.

For Stanza/spaCy/FreeLing/UDPipe at runtime, integration would require a
sidecar process (JSON over stdin/stdout), process lifecycle management,
packaging, and startup latency; none of that is justified by the accuracy gain
over esMorph.

**Build-time use is different.** A Python/C++ tagger can be run once over
AnCora, a word list, or a Spanish corpus to produce a `form -> UPOS/features`
lexicon, which is then shipped as data. That avoids runtime dependencies and
keeps the binary small. The cost is a build-time toolchain (Python/PyTorch or
C++), a licensing review of the model outputs, and lower quality on isolated
words (no context). Given that AnCora already supplies 34.5k tagged forms and
esMorph supplies a 4 MB lexicon with features, a build-time Stanza/UDPipe pass
is only worth it if you need coverage for a much larger vocabulary and accept
the extra machinery. FreeLing's AGPL data should not be used this way.

---

## 4. Option C — dictionary-driven / rule-based tagging

### 4.1 What the dictionary already provides

The curated dictionary has ~122k entries. 10,243 entries carry morphology
flags (`N` noun, `A` adjective, `M/F`, `S/P`). That is 8.3% of entries but
**26.5% of AnCora test tokens**; nouns are 78.5% flagged, adjectives 49.8%.
`infer_pos_tag()` already returns `NOUN`/`ADJ` for those. The existing
determiner/adjective agreement rules depend on exactly this.

Coverage by UPOS in AnCora test:

| UPOS | Tokens | In dictionary | Morphology-flagged |
|---|---:|---:|---:|
| NOUN | 9,541 | 95.8% | 78.5% |
| ADP | 8,317 | 100% | 45.4% (usually as a homograph noun/adjective) |
| DET | 8,058 | 100% | 0.8% |
| VERB | 4,663 | 88.5% | 4.0% |
| PROPN | 3,971 | 68.2% | 19.7% |
| ADJ | 3,518 | 90.9% | 49.8% |
| PRON | 2,428 | 100% | 0.2% |
| ADV | 1,805 | 98.9% | 2.2% |
| CCONJ | 1,416 | 100% | 0.3% |
| AUX | 1,305 | 100% | 4.4% |
| SCONJ | 1,245 | 100% | 0.0% |

The closed-class words are all *in* the dictionary but not annotated. Adding
POS flags for determiners, pronouns, prepositions, conjunctions, adverbs and
auxiliaries is a small, high-value data task: a few hundred types cover ~40%
of tokens. Verbs are 88.5% in the dictionary but only 4% annotated; adding verb
flags from AnCora covers most verb tokens.

### 4.2 Most-frequent-tag baseline

Training a `FreqDict` on AnCora train gives **89.96% dev / ~90.0% test** UPOS
accuracy with 95.3% vocabulary coverage. That is the honest ceiling for a
pure dictionary lookup with one tag per form. The remaining 10% is ambiguity
(50.4% of tokens have more than one possible tag) and OOV.

If ambiguous forms are left untagged (multiple flags → `infer_pos_tag` returns
`None`), precision rises but coverage falls; rules become conservative, which
is acceptable for linting. Expect roughly 85-90% usable tags without context.

### 4.3 Hybrid: lexicon + Brill + deterministic chunks

The best lightweight design is not "dictionary only" or "Brill only":

1. Build a Spanish POS/morphology lexicon from AnCora (34.5k forms, 15k with
   gender/number). Store it as a compact FST/JSON sidecar, not as dictionary
   flags.
2. At parse time, look up the lexicon. If the form has a single analysis
   (unambiguous), use it directly; this covers most nouns/adjectives and all
   closed-class words.
3. If the form is ambiguous or OOV, ask the Brill tagger. The tagger only has
   to resolve the hard 50% of tokens, so its errors matter less.
4. Run the deterministic POS chunker over the final tags.
5. Feed `pos_tag`, `np_member`, gender/number/person/tense into metadata.

This is more code than either single approach (roughly 3-4 days), but it gives
the best accuracy per byte and keeps the runtime dependency-free. It also
provides a natural seam for swapping in esMorph later.

### 4.4 Rule-based disambiguation for homophones

A small set of closed-class words causes most homophone errors. These can be
handled without a statistical tagger, using POS + local context:

| Pair | Signal |
|---|---|
| `el` (DET) vs `él` (PRON) | accent is lexical; tag differs; `él` is never followed by a noun |
| `mi` (DET) vs `mí` (PRON) | `mí` follows a preposition; `mi` precedes a noun |
| `tu` (DET) vs `tú` (PRON) | `tú` is a subject pronoun / after preposition; `tu` precedes a noun |
| `te` (PRON) vs `té` (NOUN) | `té` is a noun (beverage); `te` is a clitic |
| `se` (PRON) vs `sé` (VERB) | `sé` is first-person `saber`; `se` precedes a 3rd-person verb or clitic |
| `de` (ADP) vs `dé` (VERB) | `dé` is subjunctive `dar`; `de` is a preposition |
| `mas` (CCONJ) vs `más` (ADV) | `mas` = "but"; `más` = "more" |
| `si` (SCONJ) vs `sí` (PRON/ADV) | `sí` is affirmative/reflexive; `si` introduces a clause |
| `aun` vs `aún` | `aún` = "still" before a verb; `aun` = "even" |
| `porque` (SCONJ) vs `por qué` (ADP+PRON) vs `porqué` (NOUN) | POS sequence and accent |

These rules are cheap, high precision, and don't need a 98% tagger. They do
need a reliable distinction between `DET/PRON/ADP/SCONJ/VERB`, which a
dictionary + a few context checks can provide.

---

## 5. How tags reach `TokenKind::Word` — integration design

### 5.1 Current path (to be fixed)

```
Document::new
  -> parser.parse
  -> Document::parse(dictionary)
       -> brill_tagger().tag_sentence(&token_strings)
       -> burn_chunker().chunk_sentence(...)
       -> for each TokenKind::Word:
            found_meta = dictionary.get_word_metadata(word)
            if Some(meta):
                meta.pos_tag = tag.or_else(meta.infer_pos_tag())
                meta.np_member = Some(np_flag)
            *meta = found_meta
```

### 5.2 Required fixes

1. **Create metadata for OOV words when a tag exists.**
   ```rust
   let mut found_meta = dictionary.get_word_metadata(word).map(Cow::into_owned)
       .or_else(|| token_tags[ti].map(|_| DictWordMetadata::default()));
   ```
   Otherwise proper nouns and unknown verbs never get `pos_tag`.

2. **Prefer the dictionary when it is unambiguous.**
   ```rust
   inner.pos_tag = inner.infer_pos_tag().or(token_tags[ti]);
   ```
   A statistical tag should fill gaps, not override known lexical facts. For
   ambiguous dictionary entries, `infer_pos_tag()` returns `None`, so the tagger
   still decides.

3. **Store features, not just UPOS.** Add a compact `PosFeatures` to
   `DictWordMetadata` (or a parallel `Document` side table):
   ```rust
   pub struct PosFeatures {
       pub person: Option<Person>,
       pub number: Option<GrammaticalNumber>,
       pub tense: Option<Tense>,
       pub mood: Option<Mood>,
       pub verb_form: Option<VerbForm>,
       pub confidence: u8,
   }
   ```
   `gender` and `grammatical_number` already exist; reuse them.

4. **Make `np_member` independent of dictionary lookup.** Set it from the
   POS chunker for every word token, even if metadata was `None` (then create
   default metadata).

5. **Guard indexing.** `token_tags[ti]` / `np_flags[ti]` assume all
   non-whitespace tokens are in the tagger input. `ParagraphBreak`,
   `Unlintable`, headings, etc. are not whitespace; verify they are filtered
   or handled so a long document cannot panic. Prefer a `get(ti)` with a
   fallback.

6. **Fix `infer_pos_tag()` for proper nouns.** It pushes `PROPN` when
   `is_proper_noun()` is true and then also pushes `NOUN` because
   `is_noun()` is true for any `noun: Some(_)`. The `exactly_one()` then fails,
   so a dictionary entry marked proper never infers `PROPN`. Treat `PROPN` as a
   specialization of `NOUN` rather than a second candidate. This matters once
   the lexicon starts flagging proper nouns.

7. **Expose a stable tagger trait.** Today `jacinto-core` imports
   `jacinto_brill::{Tagger, brill_tagger}` directly. Introduce:
   ```rust
   pub trait PosTagger: Send + Sync {
       fn tag_sentence(&self, sentence: &[String]) -> Vec<Option<PosTag>>;
   }
   ```
   Then Brill and esMorph are interchangeable, and tests can use a fake tagger.

8. **Handle multiword tokens at inference.** Jacinto's lexer produces `del`,
   `al`, `dámelo`, `hacerlo` as single words. A UD-trained Brill model will see
   them as OOV unless the training corpus is merged or a small contraction/
   clitic splitter is applied before tagging. esMorph handles them natively.

### 5.3 How rules consume tags

Existing API:

```rust
let meta = token.kind.as_word()?.as_ref()?;
if meta.pos_tag == Some(UPOS::NOUN) { ... }
```

Pattern API:

```rust
SequenceExpr::default()
    .then(UPOSSet::new(&[UPOS::DET]))
    .t_ws()
    .then(UPOSSet::new(&[UPOS::ADJ, UPOS::NOUN]));
```

`UPOSSet` already exists; add convenience constructors/consts (e.g.
`UPOSSet::nominal()`, `UPOSSet::verb_like()`) and use it in `SequenceExpr`.
`NominalPhrase` pattern is marked deprecated in favor of `np_member`; use
`document.iter_nominal_phrases()` or a new `PosChunker`.

---

## 6. Rules that can use tags

### 6.1 Existing rules and what changes

| Rule | Current mechanism | With POS/NP | Impact |
|---|---|---|---|
| `SpanishDeterminerAgreement` | article + next word; requires noun metadata | article + `ADJ*` + noun within NP; skip adverbs | catches `la gran casa`, `el nuevo problema`; fewer false positives |
| `SpanishAdjectiveAgreement` | adjacent noun+adj in punctuation chunk | noun + adj anywhere in NP; use `pos_tag` + gender/number | catches `casa muy bonita`; expands beyond 10k flagged forms |
| `SpanishElAgua` / feminine/masculine exceptions | hardcoded noun lists | `NOUN` + feminine + initial stressed `a` (needs stress info) | generalize beyond lists |
| `SpanishTuAccent` | `tu` + hardcoded verb list | `tu` DET vs `tú` PRON; any VERB after `tú` | fewer misses |
| `SpanishMiAccent` | `mi` + preposition/follower lists | `mi` DET vs `mí` PRON | fewer misses |
| `SpanishTeTilde` | `te` + determiner/verb lists | `te` PRON vs `té` NOUN | fewer misses |
| `SpanishSeQue` | literal `se que` at sentence start | `se` PRON + `que` SCONJ; check verb person/number | avoids false positive on passive `se` |
| `SpanishAunNo` | `aun no` + 40 hardcoded verbs | `aun` ADV + `no` ADV + VERB/AUX | generalizes |
| `SpanishSinoSiNo` | `sino` + hardcoded verbs | `sino` CCONJ vs `si no` SCONJ+ADV | generalizes |
| `SpanishPorqueQuestion` | literal patterns | `porque` SCONJ vs `por qué` ADP+PRON | fewer false positives |
| `SpanishQueismo` / `Dequeismo` | verb lists | VERB + `de que`; transitivity still needed | incremental |
| `SpanishPronounOrder` | clitic lists | PRON + PRON | already lexical; tags help disambiguate `se` |
| `SpanishHabemos` / `HabianImpersonal` / `Hubieron` | literal forms | AUX/VERB + following NP vs participle | reduces false positives |

### 6.2 New rules unlocked

| Rule | Pattern | Required tags/features |
|---|---|---|
| Subject-verb agreement | subject NP + finite verb | `Person`, `Number` on both |
| `ser`/`estar` selection | copula + adjective | `AUX/VERB`, adjective semantics (lexical) |
| Impersonal `haber` | `haber` 3sg + NP (no participle) | `AUX`, `VERB`, NP |
| Passive vs impersonal `se` | `se` + 3sg/3pl verb + NP | `PRON`, `Person`, `Number` |
| Periphrasis | `ir a` + INF, `tener que` + INF, `acabar de` + INF, `estar` + GER | `AUX/VERB`, `ADP/SCONJ`, `VerbForm` |
| Participle agreement | `ser/estar` + participle + NP | `Gender`, `Number`, `VerbForm=Part` |
| Noun-adjective order/style | adjective before/after noun | `ADJ`, `NOUN`, `np_member` |
| Determiner + noun distance | `DET` ... `NOUN` within NP | `DET`, `NOUN`, `np_member` |
| Homophones | see §4.4 | `DET/PRON/ADP/SCONJ/VERB/NOUN` |

Start with high-precision rules that only assert when all features are known:
determiner agreement across adjectives, adjective agreement within NP,
`el/él`, `mi/mí`, `tu/tú`, `se/sé`, `de/dé`, `mas/más`, `si/sí`. Leave
subject-verb agreement and participle agreement until features are reliable
(esMorph or a reviewed AnCora lexicon).

---

## 7. Comparison table (summary)

| Approach | Accuracy (AnCora UPOS) | Model/footprint | License | Runtime deps | Effort | v0.1? |
|---|---:|---|---|---|---:|---|
| Retrain Brill (current code) | **91.1%** AnCora / **85.3%** PUD | 0.9 MB JSON | Apache + CC BY 4.0 data | none | 3-4 d | Fallback only (gate fails) |
| Brill + suffix features + OOV guesser + lexicon | ~94-96% (est.) | 1.5-2 MB | same | none | 7-10 d | If no-dependency constraint |
| esMorph | **98.0%** | 4 MB data, 12.5 MB RAM | MIT + CC BY-SA 4.0 dict | pure Rust | 2-3 d | **Yes — recommended** |
| Stanza | 98.96% | 21.9-642 MB + PyTorch | Apache card / treebank data | Python | 5-10 d | No (build-time only) |
| spaCy sm | 97.08% | 12 MB + CPython | GPL-3.0 models | Python | 5-10 d | No (GPL) |
| FreeLing | ~97% | ~1.1 GB | AGPL-3.0 | C++ | 5-10 d | No (AGPL/size) |
| UDPipe 2 | 99.05% | 20 MB | MPL + non-commercial model | C++ FFI | 3-5 d | No (license/FFI) |
| Dictionary-only | 90.0% | 0.5-1 MB lexicon | repo/AnCora | none | 1-2 d | Complement only |
| Brill chunker | 84.3% token / 53.3% span | 6-10 KB | Apache | none | 1 d | No (heuristic better) |
| POS-run heuristic | 81.7% token / 73.8% span (gold); 71.9% span with esMorph | code only | — | none | 0.5 d | **Yes** |

---

## 8. Recommended path

### 8.0 Decision matrix

| If v0.1 must… | Choose |
|---|---|
| maximize accuracy and minimize total code | **esMorph** (98.0% vs 91.1%, features included, 4 MB) |
| ship verb constructions, ser/estar, passive/impersonal *se*, participle agreement | **esMorph** (Brill cannot supply person/tense/mood reliably) |
| avoid a young 0.x dependency | Brill retrain now, esMorph behind a feature flag later |
| ship agreement + homophone rules only, with zero new dependencies | Brill retrain + AnCora lexicon + POS chunker |
| stay Apache-2.0-only at the binary level | Brill retrain (AnCora data is CC BY 4.0; keep attribution) |

### 8.1 Recommended v0.1 — esMorph + deterministic chunker

1. **Remove the English models.** Replace the Burn chunker in
   `Document::parse` with the POS heuristic (or all-false flags until it lands)
   immediately; the English chunker produces nonsense, and the current
   `Document::parse` pipeline costs ~0.7 s per 2,600 words end-to-end.
2. **Add esMorph behind a trait.** Pin `esmorph = "=0.7.0"`. Load
   `Dictionary::bundled()` (or a sidecar via `Dictionary::open`) once in a
   `LazyLock`; call `analyze_sentence` per sentence; take the first analysis;
   map `ud_tag(...).pos()` to `UPOS` and copy Gender/Number/Person/Tense/Mood/
   VerbForm into metadata. Keep a confidence threshold for rules that assert
   errors.
3. **Replace the chunker with the deterministic POS-run heuristic**
   (`PosChunker`), which beats the Brill chunker on exact-span F1 and costs
   nothing.
4. **Fix `Document::parse`** so OOV words get metadata/tags, dictionary facts
   win over statistical tags when unambiguous, and `np_member` is set for all
   word tokens.
5. **Ship 4-6 high-precision rules** in the first pass: determiner agreement
   across adjectives, adjective agreement within NP, `el/él`, `mi/mí`,
   `tu/tú`, `se/sé`. Each rule asserts only when the head feature is known and
   confidence is high.
6. **Keep Brill as a feature-flagged fallback.** Do not delete the crate yet;
   if esMorph causes trouble, switch the `PosTagger` implementation.

Expected result: ~98% UPOS on AnCora-like text, ~93% on out-of-domain
PUD/COSER, full morphology for agreement, and a much smaller maintenance
surface than a hand-tuned Brill pipeline.

### 8.2 Fallback v0.1 — Brill retrain, accept ~91%

Only choose this if a new dependency is unacceptable. Then:

1. Retrain Brill on AnCora with the tokenization/Unicode fixes below; 40
   epochs gives 91.1% dev. Train 100-200 epochs and add suffix features + an
   OOV guesser if you need mid-90s; budget 7-10 days.
2. Add an AnCora-derived morphology lexicon for gender/number (15k forms) and
   closed-class POS. This is the data agreement rules actually need.
3. Replace the chunker with `PosChunker`.
4. Fix `Document::parse` as above.
5. Ship only high-precision rules: determiner/adjective agreement with known
   morphology, and closed-class homophones (`el/él`, `mi/mí`, `tu/tú`,
   `se/sé`, `de/dé`, `mas/más`, `si/sí`). Do not attempt subject-verb
   agreement or participle agreement at 91% UPOS.
6. Gate the release on a hand-checked corpus: no new false positives on
   `jacinto-core/tests/corpus/`.

### 8.3 Post-v0.1

1. Extend the `PosTagger` trait and `PosTag { upos, features, confidence, source }` introduced in v0.1.
2. Use esMorph (or a reviewed AnCora feature lexicon) for gender, number,
   person, tense, mood and verb form.
3. Add subject-verb agreement, ser/estar, impersonal/passive `se`, periphrasis,
   and participle agreement, each with confidence thresholds and 15+ tests.
4. Consider a learned NP chunker only if rules need PP/coordination boundaries
   that the POS heuristic cannot express. Train it on correctly extracted
   AnCora NPs, not the current buggy extraction.
5. Add an evaluation harness (`jacinto-cli eval-pos`, `eval-chunker`) to CI so
   model upgrades are measured, not guessed.

---

## 9. Concrete integration steps and file changes

### 9.1 Data and training (Brill path)

| File | Change |
|---|---|
| `tools/fetch_ancora.py` (new) | Download UD Spanish-AnCora train/dev/test; verify CC BY 4.0; cache under `.cache/ancora/`; never commit the conllu. |
| `tools/prepare_ancora.py` (new) | Merge `TokenID::Range` multiword tokens, drop empty nodes, renumber IDs, rewrite heads; emit `ancora_train_merged.conllu`, `ancora_dev_merged.conllu`, `ancora_test_merged.conllu`. |
| `tools/build_spanish_pos.py` (new) | Run `jacinto-cli train-brill-tagger` / `train-brill-chunker`; evaluate on dev/test; write `jacinto-brill/trained_tagger_model.es.json` and `trained_chunker_model.es.json`; emit `tools/spanish_pos_lexicon.tsv`. |
| `tools/spanish_pos_lexicon.tsv` (new, generated) | `form<TAB>UPOS<TAB>Gender<TAB>Number<TAB>Person<TAB>Tense<TAB>Mood<TAB>VerbForm<TAB>count` from AnCora train. Keep the license header/citation in the file. |
| `tools/spanish_morphology.txt` | Optional: append high-confidence entries from the lexicon for nouns/adjectives; keep the existing curated file as the editorial layer. |
| `justfile` | Add `pos-es` (fetch + prepare + train + eval) and `pos-eval` recipes. |
| `.gitignore` | Ignore `.cache/ancora/` and generated conllu. |

### 9.2 `jacinto-pos-utils`

| File | Change |
|---|---|
| `src/conllu_utils.rs` | Add `iter_sentences_normalized` / `NormalizedSentence` that merges ranges, drops empty nodes, and provides `id -> index` mapping. Keep the old iterator for compatibility. |
| `src/chunker/np_extraction.rs` | Use the ID map instead of `i - 1 == of_node`; take a configurable constituent set; default Spanish set `det/amod/nummod/compound/fixed/flat` (review `acl`/`aux:pass`). |
| `src/patch_criteria.rs` | Unicode-aware `WordIs` with length equality; fix `AnyWordIsTaggedWith` inclusivity; add `WordEndsWith`, `WordStartsWith`, `IsCapitalized` criteria. |
| `src/tagger/brill_tagger/mod.rs` | Remove English contraction list; use normalized iterator; keep patches/format unchanged. |
| `src/chunker/brill_chunker/mod.rs` | Same; optionally add a `train_with_eval` split. |
| `src/chunker/pos_chunker.rs` (new) | `PosChunker` implementing `Chunker`: maximal nominal-UPOS run containing a head; configurable. |
| `src/lib.rs` | Export `PosChunker`, `PatchCriteria` helpers if needed. |
| `Cargo.toml` | No new dependency unless adding suffix features (none required). |

### 9.3 `jacinto-brill`

| File | Change |
|---|---|
| `src/lib.rs` | `include_str!` the Spanish tagger/chunker JSON; remove or feature-gate the Burn includes; keep `brill_tagger()`/`brill_chunker()` names. |
| `trained_tagger_model.json` | Replace with Spanish model (or add `.es.json` and update the include). |
| `trained_chunker_model.json` | Replace with Spanish Brill chunker if keeping it; otherwise delete and use `PosChunker`. |
| `finished_chunker/` | Delete the English Burn model/vocab (or move behind an `english` feature until the code is removed). |
| `Cargo.toml` | Remove `burn`-related dependencies from `jacinto-pos-utils` if the Burn chunker is removed; this is a large compile-time win. |

### 9.4 `jacinto-core`

| File | Change |
|---|---|
| `src/pos/mod.rs` (new) | `PosTagger` trait, `PosTag { upos, features, confidence, source }`, `UdFeatures` (person/number/tense/mood/verb_form), and a `tag_sentence` adapter that returns `Vec<Option<PosTag>>`. |
| `src/pos/esmorph_tagger.rs` (new) | `LazyLock<esmorph::Dictionary>`, `analyze_sentence`, `ud_tag`, string→`UPOS`, feature mapping, confidence threshold. |
| `src/document.rs` | Replace `burn_chunker()` with `PosChunker` or `brill_chunker()`; create metadata for OOV words; `infer_pos_tag().or(tag)` precedence; guard indexing; set `np_member` for all words. |
| `src/dict_word_metadata.rs` | Add `PosFeatures` (person/number/tense/mood/verb_form/confidence) or a compact `pos_features` field; add `from_upos`/`merge` helpers; keep `gender`/`grammatical_number`. |
| `src/patterns/upos_set.rs` | Add constants/constructors (`nominal()`, `verb_like()`, `function_word()`); maybe `UPOSSet::from_slice`. |
| `src/patterns/nominal_phrase.rs` | Deprecate/remove in favor of `np_member` + `PosChunker`; update docs. |
| `src/linting/spanish/determiner_agreement.rs` | Use NP chunks and `pos_tag` to find the head noun across adjectives. |
| `src/linting/spanish/adjective_agreement.rs` | Use NP chunks and head/adjective POS; support non-adjacent adjective. |
| `src/linting/spanish/*.rs` | Add homophone rules (`el_el.rs`, `mi_mi.rs`, `tu_tu.rs`, `se_se.rs`, `de_de.rs`, `mas_mas.rs`, `si_si.rs`) or extend existing ones. |
| `src/linting/spanish/mod.rs` | Register new modules and re-exports. |
| `src/linting/lint_group/mod.rs` | Add rules to `new_curated` and the Spanish enabled list. |
| `default_config.json` | Add entries/descriptions for new rules. |
| `Cargo.toml` | If esMorph: add `esmorph = { version = "=0.7.0" }` (bundled dictionary) and a `pos-esmorph` feature; otherwise no change. |

### 9.5 `jacinto-cli`

| File | Change |
|---|---|
| `src/main.rs` | Add `EvalPos` / `EvalChunker` subcommands (dev-only) that load a model and a conllu/TSV split and print accuracy/P/R/F1. Useful for CI and model upgrades. |
| `src/annotate.rs` | Print UPOS + features + confidence, so `annotate --annotation-type upos` is a real debugging tool. |

### 9.6 Documentation, licenses, tests

| File | Change |
|---|---|
| `ARCHITECTURE.md` | Document the POS pipeline, model provenance, and the Brill→esMorph seam. |
| `README.md` | Mention the Spanish POS model and the CC BY 4.0 attribution. |
| `THIRD_PARTY_LICENSES.md` / `NOTICE` (new) | AnCora CC BY 4.0 + Taulé et al. 2008 citation; esMorph CC BY-SA 4.0 if used; GSD CC BY-SA if used. |
| `jacinto-core/tests/corpus/*.md` | Add clean prose containing agreement, homophones, periphrasis; keep `MAX_LINTS = 0`. |
| `jacinto-core/src/linting/spanish/<rule>.rs` | 15+ tests per rule: true positives, false positives, true negatives. |
| `editors/nvim/tests/smoke.lua` | Update if the LSP behavior or diagnostics change. |

### 9.7 Suggested order of work

1. **Stop the bleeding (0.5 d):** remove the English Burn chunker from
   `Document::parse` and make `pos_tag` not override dictionary facts. Add a
   regression test that `casa` → `NOUN` and `La` is not `PROPN`.
2. **esMorph adapter (1 d):** pin 0.7.0, load the dictionary, map first
   analyses + features to `PosTag`, wire it through a `PosTagger` trait, keep
   Brill behind a feature flag.
3. **PosChunker (0.5 d):** implement + tests + replace `burn_chunker`.
4. **Rules (1-2 d):** determiner/adjective agreement updates; 4-6 homophone
   rules; clean-corpus gate; 15+ tests per rule.
5. **Only if the dependency is rejected:** do the Brill path instead — data
   prep (1 d), train/evaluate (0.5 d), lexicon (1 d), suffix/OOV improvements
   (3-5 d), then the same rules.
6. **CI evaluation (0.5 d):** add `eval-pos`/`eval-chunker` commands and a
   small fixture so future model changes are measured.

---

## 10. Risks and open questions

1. **Evaluation tokenization.** Our 98.2% esMorph / Brill numbers use UD gold
   tokenization merged to Jacinto-like words. Jacinto's lexer differs on
   punctuation, numbers, URLs, and some clitics. A fair end-to-end evaluation
   should tokenize AnCora raw text with Jacinto's parser and project gold tags
   onto those tokens. Expect a few points lower.
2. **AnCora license ambiguity.** UD metadata says CC BY 4.0; the GitHub README
   still mentions the inherited GNU license. Keep attribution and a license
   note; if distributing a model trained on AnCora, document the source and
   citation. GSD is CC BY-SA 4.0; avoid mixing unless share-alike is acceptable.
3. **esMorph maturity.** 0.7.0, first published 2026-11-10, one maintainer.
   Pin the exact version, wrap it, and keep a fallback. Its dictionary is
   CC BY-SA 4.0; ship it as a separate file and include the license.
4. **Genre bias.** AnCora is news; PUD/COSER accuracies drop to ~93%. User
   prose (chat, email, fiction) may be harder. Rules must be conservative and
   confidence-gated.
5. **Feature coverage in AnCora.** Only 36.5% of tokens have Gender+Number
   (nouns/adjectives/determiners/pronouns). A lexicon from AnCora covers 71%
   of nominal tokens; the rest need suffix rules or esMorph.
6. **NP extraction definition.** Including `acl` and `aux:pass` in NP
   constituents can over-extend relative/passive clauses. Review the set for
   Spanish before training a chunker or using `np_member` for agreement.
7. **Performance.** Current `Document::parse` takes ~0.7 s for 2,600 words
   with the Burn chunker (parser + tagger + chunker). Replacing it
   with a POS chunker should bring this to tens of milliseconds; measure on
   every change, since the LSP reparses on each edit.
8. **Ambiguity handling.** A single `pos_tag` per token hides uncertainty.
   For rules that assert errors, store confidence and require a high threshold
   (especially for `que`, `se`, `la`, `como`).

---

## Appendix A — Measurement details

- Data: UD Spanish-AnCora v2.18 (2026-05-15), train/dev/test conllu from
  `UniversalDependencies/UD_Spanish-AnCora`.
- Counts: 14,287 / 1,654 / 1,721 sentences; 459,539 / 54,256 / 54,455
  syntactic tokens; 34,556 train types.
- Brill base: `FreqDictBuilder` on train, most frequent tag per lowercase form.
- Brill training: `jacinto-cli` and a temp `train_brill` crate with
  `jacinto-pos-utils` features `training,threaded`; 1% candidate sampling;
  37 s/epoch on 20 cores; 40 epochs, 47,336 candidate patches inspected per
  epoch, 897 KB final model.
- Evaluation: dev/test conllu converted to `word|gold` TSV, multiword tokens
  merged to the first syntactic word's UPOS for the Jacinto-like run, and
  unmerged syntactic words for the UD-tokenization run;
  `BrillTagger::tag_sentence`; `None` counted as wrong. Brill: 91.09% dev /
  91.07% test UD; 89.92% dev merged; 85.29% on UD Spanish-PUD. Base-only:
  89.96% dev UD / 88.77% dev merged. esMorph: 93.63% on PUD.
- esMorph: 0.7.0, `Dictionary::bundled()`, `analyze_sentence`, first analysis,
  `ud_tag(...).pos()`; same merged test TSV; 52,454 tokens, 98.20% (2.66 s
  under load; 0.38 s when idle).
- Chunker: gold NP membership from `np_extraction` after merging multiword
  tokens; Brill chunker trained on 453,040 clean tokens; 15 patches; eval on
  53,476 dev tokens.
- Heuristic: maximal contiguous `DET|NUM|ADJ|NOUN|PROPN|PRON` run containing
  `NOUN|PROPN|PRON`. With gold tags: 81.69% token / 73.75% exact-span F1; with
  the 40-epoch Brill tags: 78.87% token / 64.20% exact-span F1; with esMorph
  tags: 80.90% token / 71.86% exact-span F1.

## Appendix B — Reproduction commands

```sh
# 1. Fetch the treebank (CC BY 4.0; keep the LICENSE/README alongside it)
curl -O https://raw.githubusercontent.com/UniversalDependencies/UD_Spanish-AnCora/master/es_ancora-ud-train.conllu
curl -O https://raw.githubusercontent.com/UniversalDependencies/UD_Spanish-AnCora/master/es_ancora-ud-dev.conllu
curl -O https://raw.githubusercontent.com/UniversalDependencies/UD_Spanish-AnCora/master/es_ancora-ud-test.conllu

# 2. Build the training CLI
nix develop --command cargo build --release -p jacinto-cli --features training

# 3. Train a Brill tagger (40 epochs is a quick gate; 100-200 for production)
./target/release/jacinto-cli train-brill-tagger \
  --candidate-selection-chance 0.01 \
  /tmp/spanish_tagger.json 40 /tmp/es_ancora-ud-train.conllu

# 4. Train a Brill chunker if you want the comparison model
./target/release/jacinto-cli train-brill-chunker \
  --candidate-selection-chance 0.002 \
  /tmp/spanish_chunker.json 15 /tmp/es_ancora-ud-train.conllu

# 5. The full-train 40-epoch measurement in this report used a temp crate that
#    enables jacinto-pos-utils features "training,threaded" (rayon candidate
#    scoring); the stock CLI is single-threaded and takes ~2.5 h instead of ~25 min.
```

Evaluation used a small temp crate (`/tmp/opencode/research/pos/eval_tagger`)
that loads the JSON model, reads a `word|gold` TSV, calls
`BrillTagger::tag_sentence`, and counts `None` as wrong. The repo should grow a
proper `jacinto-cli eval-pos` command instead of relying on ad-hoc scripts.

## Appendix C — Key source locations

| Topic | Location |
|---|---|
| POS/chunk metadata fields | `jacinto-core/src/dict_word_metadata.rs:73-75` |
| Sentence parse/tag/chunk | `jacinto-core/src/document.rs:175-212` |
| `UPOSSet` pattern | `jacinto-core/src/patterns/upos_set.rs` |
| Nominal phrase iterator | `jacinto-core/src/document.rs:308` |
| Brill model embedding | `jacinto-brill/src/lib.rs:9-57` |
| Brill training | `jacinto-pos-utils/src/tagger/brill_tagger/mod.rs:262` |
| Brill patch templates | `jacinto-pos-utils/src/tagger/brill_tagger/patch.rs` |
| Brill chunker training | `jacinto-pos-utils/src/chunker/brill_chunker/mod.rs:256` |
| Burn chunker | `jacinto-pos-utils/src/chunker/burn_chunker.rs` |
| NP extraction | `jacinto-pos-utils/src/chunker/np_extraction.rs` |
| Conllu loader | `jacinto-pos-utils/src/conllu_utils.rs` |
| CLI training commands | `jacinto-cli/src/main.rs:139-183, 540-578` |
| Spanish rules | `jacinto-core/src/linting/spanish/` |
| Rule registration | `jacinto-core/src/linting/lint_group/mod.rs:278-310` |
