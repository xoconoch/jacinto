#!/usr/bin/env python3
"""Build the curated Spanish word list for Jacinto.

Sources are public domain (olea/lemarios). The generated file is committed so
that builds do not need network access.

Usage:
    python3 tools/build_spanish_dictionary.py
"""

from __future__ import annotations

import argparse
import sys
import urllib.request
from pathlib import Path

LEMARIO_URL = "https://raw.githubusercontent.com/olea/lemarios/master/lemario-general-del-espanol.txt"
VERBOS_URL = "https://raw.githubusercontent.com/olea/lemarios/master/verbos-espanol-conjugaciones.txt"

ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "jacinto-core" / "dictionary.es.dict"
SUPPLEMENT = ROOT / "tools" / "spanish_supplement.txt"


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
    args = parser.parse_args()

    words: set[str] = set()

    for source in (fetch(LEMARIO_URL, args.cache_dir), fetch(VERBOS_URL, args.cache_dir)):
        for line in read_words(source):
            word = line.strip()
            if not word:
                continue
            # The lexer splits on whitespace, hyphens, and punctuation, so only
            # single alphabetic tokens can ever match a source word.
            if not word.isalpha():
                continue
            words.add(word.lower())

    for line in read_words(SUPPLEMENT):
        word = line.strip()
        if not word or word.startswith("#"):
            continue
        if word.isalpha():
            words.add(word.lower())

    ordered = sorted(words)
    with OUTPUT.open("w", encoding="utf-8") as output:
        output.write(f"{len(ordered)}\n")
        output.write("# Spanish word list derived from the public-domain olea/lemarios project.\n")
        output.write("# https://github.com/olea/lemarios\n")
        output.write("# Regenerate with tools/build_spanish_dictionary.py\n")
        for word in ordered:
            output.write(word + "\n")

    print(f"wrote {len(ordered):,} words to {OUTPUT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
