#!/usr/bin/env python3
"""Build the lexical accent table used by the Spanish accent linter.

The table maps a commonly mistyped, unaccented Spanish form to its accented
standard spelling (for example ``tambien`` -> ``también``). It is derived from
the shipped dictionary plus the build-time frequency list:

* Every accented dictionary entry with morphology is a candidate.
* The unaccented form must be absent from the dictionary, or be present only
  as an untagged frequency-list entry.
* The unaccented form must not be a valid lemma in the public-domain lemario.
* When the unaccented form is present but untagged, the accented form must be
  clearly more frequent, so common words such as ``papa``/``papá`` and
  ``sabana``/``sábana`` are not confused.

The frequency list is a build-time input only and is not shipped.

Usage:
    python3 tools/build_spanish_accent_lexicon.py
"""

from __future__ import annotations

import collections
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DICTIONARY = ROOT / "jacinto-core" / "dictionary.es.dict"
CACHE = ROOT / ".cache" / "spanish-dictionary"
LEMARIO = CACHE / "lemario-general-del-espanol.txt"
FREQUENCY = CACHE / "es_50k.txt"
OUTPUT = ROOT / "jacinto-core" / "data" / "spanish_accent_lexicon.tsv"

# Accents that change a word's grammatical category are handled by dedicated
# context rules. They must not be guessed from spelling alone.
DIACRITIC_PAIRS = {
    "de", "el", "la", "mas", "me", "mi", "se", "si", "su", "te", "tu", "un",
    "aun", "solo", "este", "esta", "estos", "estas", "ese", "esa", "esos",
    "esas", "aquel", "aquella", "aquellos", "aquellas",
}

# Forms that are unambiguously wrong in standard Spanish even though the
# current dictionary carries a weak or conflicting tag for them.
CURATED = {
    "auna": "aúna",
    "frio": "frío",
    "pais": "país",
    "rehuso": "rehúso",
    "tahur": "tahúr",
}

# Unambiguous verb forms that the raw lemario happens to contain as
# unaccented strings. They are never valid unaccented words in standard
# Spanish.
CURATED_FORCE = {
    "andate": "ándate",
    "cai": "caí",
    "metete": "métete",
    "oi": "oí",
    "prometio": "prometió",
    "rei": "reí",
    "salio": "salió",
}

TRANS = str.maketrans("áéíóúÁÉÍÓÚ", "aeiouAEIOU")


def deaccent(word: str) -> str:
    return word.translate(TRANS)


def read_dictionary() -> dict[str, str]:
    words: dict[str, str] = {}
    for line in DICTIONARY.read_text(encoding="utf-8").splitlines()[2:]:
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        word, _, flags = line.partition("/")
        if not word.isalpha() or word[0].isupper():
            continue
        words[word.lower()] = flags
    return words


def read_lemmas() -> set[str]:
    return {
        line.strip().lower()
        for line in LEMARIO.read_text(encoding="utf-8").splitlines()
        if line.strip()
    }


def read_frequency() -> dict[str, int]:
    frequency: dict[str, int] = {}
    for line in FREQUENCY.read_text(encoding="utf-8").splitlines():
        parts = line.split()
        if len(parts) >= 2:
            try:
                frequency[parts[0].lower()] = int(parts[1])
            except ValueError:
                continue
    return frequency


def main() -> int:
    words = read_dictionary()
    lemmas = read_lemmas()
    frequency = read_frequency()

    candidates: dict[str, list[tuple[str, str]]] = collections.defaultdict(list)
    for word, flags in words.items():
        plain = deaccent(word)
        if plain == word:
            continue
        candidates[plain].append((word, flags))

    pairs: dict[str, str] = {}
    for plain, analyses in candidates.items():
        if plain in DIACRITIC_PAIRS or len(plain) < 3:
            continue
        if plain in lemmas:
            continue
        plain_flags = words.get(plain)
        if plain_flags:
            # A tagged unaccented form is usually a legitimate homograph.
            continue

        # Prefer the clearly dominant spelling. Conflicting analyses of similar
        # frequency (for example ``ultimo`` -> ``ultimó`` and ``último``) are
        # ambiguous and must stay untouched.
        analyses.sort(key=lambda item: frequency.get(item[0], 0), reverse=True)
        accented, flags = analyses[0]
        best_frequency = frequency.get(accented, 0)
        second_frequency = frequency.get(analyses[1][0], 0) if len(analyses) > 1 else 0
        if len(analyses) > 1 and best_frequency <= max(200, second_frequency * 10):
            continue

        if plain in words:
            # Untagged frequency-list noise: only correct it when the accented
            # form is clearly the word people meant.
            plain_frequency = frequency.get(plain, 0)
            accented_frequency = frequency.get(accented, 0)
            if accented_frequency <= max(200, plain_frequency * 2):
                continue
        elif not flags and frequency.get(accented, 0) <= 200:
            # Without morphology or frequency evidence we cannot tell a typo
            # from an uncommon regional or foreign spelling.
            continue

        pairs[plain] = accented

    for plain, accented in CURATED.items():
        if plain not in lemmas and plain not in DIACRITIC_PAIRS:
            pairs[plain] = accented

    for plain, accented in CURATED_FORCE.items():
        if plain not in DIACRITIC_PAIRS:
            pairs[plain] = accented

    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    ordered = sorted(pairs.items())
    with OUTPUT.open("w", encoding="utf-8", newline="\n") as output:
        output.write("# Unaccented form\taccented form\n")
        output.write("# Derived from the Jacinto Spanish dictionary (public-domain lemario + CC BY-SA morphology).\n")
        output.write("# Regenerate with tools/build_spanish_accent_lexicon.py\n")
        for plain, accented in ordered:
            output.write(f"{plain}\t{accented}\n")

    print(f"wrote {len(ordered):,} accent pairs to {OUTPUT}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
