# Spanish morphology data

`spanish_morphology.txt` is hand-curated.

`spanish_nominals.tsv` is derived from the Spanish Wiktionary extract published
by [kaikki.org](https://kaikki.org/dictionary/Spanish/), which is available under
**CC BY-SA 4.0** (and GFDL). Only derived grammatical facts (surface form,
lemma, part of speech, gender, number) are stored here. The file is used at
build time to emit Rune flags in `jacinto-core/dictionary.es.dict`.

The derived data remains under CC BY-SA 4.0 and is kept separate from the
Apache-2.0 source code. Review the licensing before distributing binaries that
embed the generated dictionary.

Generate the dictionary with `just dictionary-es`.
