# Spanish regression corpus

## Gold corpus

`gold/` contains clean Spanish prose used as a zero-lint false-positive gate.

- `manana.md`, `viaje.md`, `tecnologia.md`, `receta.md` are hand-written.
- `generado-*.md` is a deterministic synthetic regression corpus covering
  everyday declarative prose and common noun/verb/adjective combinations.
- The gate requires at least 10,000 words and zero lints.

The hand-written samples are original text written for Jacinto and may be reused
under the repository's Apache-2.0 license.

## Error corpus

`error/cases.tsv` contains `rule`, `wrong`, and `right` columns and currently
has 79 curated cases. The `error_corpus` test requires every case to be detected
by the named rule and, when a correction is provided, the correction to be exact
and the corrected sentence to produce zero lints.

Together these form the precision/recall gate:

- gold corpus: zero false positives, minimum 10,000 words
- error corpus: every curated error detected, every correction exact, corrected
  sentences clean
