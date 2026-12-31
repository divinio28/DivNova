#!/usr/bin/env python3
"""Cuts whole courses and books into three sizes, to see how length changes recognition.

    python3 passages.py CLONES OUTPUT SOURCES [--scripts]

Each source gives its whole text, up to four chapters of 1,500 words and up to four short
passages of 250 words, evenly spaced: OUTPUT/{courses,chapters,short}/LANGUAGE/SUBJECT/*.txt.
"""
import re
import sys
from pathlib import Path

from extract import prose

SIZES = {"chapters": 1500, "short": 250}
COUNT = 4


def main():
    clones, output, listing = map(Path, sys.argv[1:4])
    scripts = "--scripts" in sys.argv
    for line in listing.read_text().splitlines():
        if not line or line[0] == "#":
            continue
        subject, language, repository, _, pattern = line.split("\t")
        root = clones / repository.replace("/", "_")
        files = sorted(p for p in root.glob(pattern) if p.is_file() and not p.is_symlink() and ".git" not in p.parts)
        if repository.startswith("GITenberg/"):
            # A book is there in several formats and encodings: one is enough.
            files = sorted(files, key=lambda p: (p.suffix != ".txt", "-0" not in p.name, -p.stat().st_size))[:1]
        text = "\n\n".join(paragraph for p in files for paragraph in book(p, scripts))
        words = text.split(" ")
        name = re.sub(r"\W+", "_", repository)[:70]
        if len(words) < 400:
            print("too short:", repository, len(words))
            continue
        write(output / "courses" / language / subject / f"{name}.txt", text)
        for kind, size in SIZES.items():
            if len(words) < size:
                continue
            count = min(COUNT, len(words) // size)
            for i in range(count):
                start = int((i + 0.5) * len(words) / count - size / 2)
                write(output / kind / language / subject / f"{name}-{i}.txt", " ".join(words[start : start + size]))


def book(path, scripts):
    if path.suffix != ".txt":
        return prose(path, scripts)
    raw = path.read_bytes()
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        text = raw.decode("latin-1")
    # The licence before and after a Gutenberg book is not the book.
    text = re.split(r"\*\*\* ?START OF[^\n]*\n", text)[-1]
    text = re.split(r"\*\*\* ?END OF|End of (?:the )?Project Gutenberg", text)[0]
    paragraphs = (re.sub(r"\s+", " ", p).strip(" _*") for p in re.split(r"\r?\n\s*\n", text))
    return [p for p in paragraphs if len(p.split()) >= 12 and sum(c.isalpha() for c in p) > 0.6 * len(p)]


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
