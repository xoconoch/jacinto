#!/usr/bin/env python3
"""Build the curated Spanish word list for Jacinto.

The base vocabulary is the public-domain olea/lemarios lemma list. To keep
startup fast, inflected forms are selected from a Spanish frequency list instead
of expanding every verb form. The frequency list is used at build time only and
is not shipped.

Usage:
    python3 tools/build_spanish_dictionary.py
"""

from __future__ import annotations

import argparse
import csv
import gzip
import sys
import urllib.request
from pathlib import Path

LEMARIO_URL = "https://raw.githubusercontent.com/olea/lemarios/master/lemario-general-del-espanol.txt"
FREQUENCY_URL = "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/es/es_50k.txt"

ROOT = Path(__file__).resolve().parent.parent
SUPPLEMENT = ROOT / "tools" / "spanish_supplement.txt"
MORPHOLOGY = ROOT / "tools" / "spanish_morphology.txt"
NOMINALS = ROOT / "tools" / "spanish_nominals.tsv"
VERBS = ROOT / "tools" / "spanish_verbs.tsv.gz"

NOMINAL_STOPWORDS = {
    "que", "con", "por", "los", "las", "una", "uno", "del", "al", "mas", "muy", "como",
    "cuando", "donde", "quien", "cual", "este", "esta", "estos", "estas", "ese", "esa",
    "esos", "esas", "aquel", "aquella", "aquellos", "aquellas", "todo", "toda", "todos",
    "todas", "mucho", "mucha", "muchos", "muchas", "poco", "poca", "pocos", "pocas",
    "otro", "otra", "otros", "otras", "mismo", "misma", "mismos", "mismas",
}


def fetch(url: str, cache_dir: Path) -> Path:
    cache_dir.mkdir(parents=True, exist_ok=True)
    target = cache_dir / url.rsplit("/", 1)[-1]
    if not target.exists():
        print(f"downloading {url}", file=sys.stderr)
        request = urllib.request.Request(url, headers={"User-Agent": "jacinto-dictionary-builder"})
        with urllib.request.urlopen(request) as response:
            target.write_bytes(response.read())
    return target


def read_words(path: Path) -> list[str]:
    return path.read_text(encoding="utf-8").splitlines()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--cache-dir",
        type=Path,
        default=ROOT / ".cache" / "spanish-dictionary",
        help="where downloaded source files are cached",
    )
    parser.add_argument(
        "--frequency-limit",
        type=int,
        default=50_000,
        help="how many frequency-ranked forms to include",
    )
    args = parser.parse_args()

    words: set[str] = set()

    # Keep every lemma from the public-domain source.
    for line in read_words(fetch(LEMARIO_URL, args.cache_dir)):
        word = line.strip()
        if word and word.isalpha():
            words.add(word.lower())

    # Add the most frequent surface forms so common conjugations and plurals
    # are recognized without expanding the entire verb paradigm.
    frequency_words: list[str] = []
    for line in read_words(fetch(FREQUENCY_URL, args.cache_dir)):
        parts = line.split()
        if not parts:
            continue
        word = parts[0].strip()
        if word and word.isalpha():
            frequency_words.append(word.lower())
            if len(frequency_words) >= args.frequency_limit:
                break

    words.update(frequency_words)

    # Curated gender/number metadata. These words are also included in the list.
    morphology: dict[str, str] = {}
    for line in read_words(MORPHOLOGY):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split()
        if len(parts) != 2:
            continue
        word, flags = parts
        if not word.isalpha():
            continue
        flags = flags.upper()
        if any(c not in "MFSPNA" for c in flags):
            continue
        if not any(c in "MF" for c in flags) or not any(c in "SP" for c in flags):
            continue
        morphology[word.lower()] = flags
        words.add(word.lower())

    # Derived nominal morphology from the Wiktionary/kaikki extract.
    nominals: dict[str, tuple[str, str, set[str]]] = {}
    conflicts: set[str] = set()
    with NOMINALS.open(encoding="utf-8", newline="") as source:
        for row in csv.DictReader(source, delimiter="\t"):
            surface = row.get("surface", "").strip()
            pos = row.get("pos", "")
            gender = row.get("gender", "").strip().upper()
            number = row.get("number", "").strip().upper()

            if not surface or not surface.isalpha() or surface[0].isupper():
                continue
            if len(surface) <= 2 or surface.lower() in NOMINAL_STOPWORDS:
                continue
            if pos not in {"noun", "adj"} or gender not in {"M", "F"} or number not in {"S", "P"}:
                continue

            surface = surface.lower()
            tag = "N" if pos == "noun" else "A"
            if surface in nominals:
                previous_gender, previous_number, previous_tags = nominals[surface]
                if (previous_gender, previous_number) != (gender, number):
                    conflicts.add(surface)
                else:
                    previous_tags.add(tag)
            else:
                nominals[surface] = (gender, number, {tag})

    for surface, (gender, number, tags) in nominals.items():
        if surface in conflicts:
            continue
        morphology.setdefault(surface, gender + number + "".join(sorted(tags)))
        words.add(surface)

    # Verb morphology from the Wiktionary/kaikki extract. Keep only features
    # shared by every analysis of a surface; syncretic forms drop ambiguous
    # fields rather than asserting one reading.
    verb_rows: dict[str, list[dict[str, str]]] = {}
    with gzip.open(VERBS, "rt", encoding="utf-8", newline="") as source:
        for row in csv.DictReader(source, delimiter="\t"):
            surface = row.get("surface", "").strip()
            if not surface or not surface.isalpha() or surface[0].isupper():
                continue
            if len(surface) <= 2 or surface.lower() in NOMINAL_STOPWORDS:
                continue
            if row.get("pos") != "verb":
                continue
            verb_rows.setdefault(surface.lower(), []).append(row)

    form_flags = {"Inf": "n", "Ger": "g", "Part": "d", "Fin": ""}
    mood_flags = {"Ind": "i", "Sub": "u", "Imp": "m", "Cnd": "c", "": ""}
    tense_flags = {"Pres": "e", "Preterite": "t", "Imperfect": "f", "Imp": "f", "Future": "w", "Past": "", "": ""}
    person_flags = {"1": "1", "2": "2", "3": "3", "": ""}
    number_flags = {"S": "s", "P": "p", "": ""}

    def common(values: list[str]) -> str:
        unique = {value for value in values if value}
        return unique.pop() if len(unique) == 1 else ""

    for surface, rows in verb_rows.items():
        existing = morphology.get(surface)

        form = common([form_flags.get(row.get("verb_form", ""), "") for row in rows])
        mood = common([mood_flags.get(row.get("mood", ""), "") for row in rows])
        tense = common([tense_flags.get(row.get("tense", ""), "") for row in rows])
        person = common([person_flags.get(row.get("person", ""), "") for row in rows])
        number = common([number_flags.get(row.get("number", ""), "") for row in rows])
        gender = common([row.get("gender", "").strip() for row in rows])
        top_number = ""
        if form == "d":
            top_number = {"S": "S", "P": "P"}.get(common([row.get("number", "") for row in rows]), "")
            gender = {"M": "M", "F": "F"}.get(gender, "")

        if existing:
            # Keep the nominal reading and add the verb reading. Do not add
            # verb gender/top-level number, which would conflict with the noun.
            morphology[surface] = existing + "V" + form + mood + tense + person + number
        else:
            morphology[surface] = "V" + form + mood + tense + person + number + gender + top_number
        words.add(surface)

    for line in read_words(SUPPLEMENT):
        word = line.strip()
        if not word or word.startswith("#"):
            continue
        if word.isalpha():
            words.add(word.lower())

    ordered = sorted(words)
    output = ROOT / "jacinto-core" / "dictionary.es.dict"
    with output.open("w", encoding="utf-8") as f:
        f.write(f"{len(ordered)}\n")
        f.write("# Spanish word list derived from the public-domain olea/lemarios project.\n")
        f.write("# Common inflected forms selected using a build-time frequency list.\n")
        f.write("# https://github.com/olea/lemarios\n")
        f.write("# Regenerate with tools/build_spanish_dictionary.py\n")
        for word in ordered:
            flags = morphology.get(word)
            if flags:
                f.write(f"{word}/{flags}\n")
            else:
                f.write(word + "\n")

    print(f"wrote {len(ordered):,} words to {output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
