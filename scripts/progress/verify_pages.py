#!/usr/bin/env python3
"""Looks for every sentence shown to a learner on the page DivNova names.

    cd rust
    cargo run --release -p progress-engine --example journey -- *.pdf > /tmp/journey.txt
    python3 ../scripts/progress/verify_pages.py /tmp/journey.txt

The pages are read again by `pdftotext` (poppler), which shares no code with DivNova.
Only letters and digits are compared: the two programs do not cut lines, words and
ligatures in the same way. `--shift 3` checks the checker: with page numbers made
wrong on purpose, almost nothing may be found.
"""

import collections
import functools
import re
import subprocess
import sys
import unicodedata


def letters(text):
    text = unicodedata.normalize("NFKD", text.replace("œ", "oe").replace("æ", "ae").replace("Œ", "OE"))
    return "".join(c for c in text.lower() if c.isalnum())


@functools.lru_cache(maxsize=4000)
def page(path, number):
    if number < 1:
        return ""
    out = ""
    for mode in ([], ["-raw"]):
        run = subprocess.run(
            ["pdftotext", *mode, "-f", str(number), "-l", str(number), path, "-"], capture_output=True, check=False
        )
        out += letters(run.stdout.decode("utf-8", "replace")) + " "
    return out


def found(sentence, text):
    """All of it, or for two columns and notes cut in the middle, nearly all of its words in a row."""
    if letters(sentence) in text:
        return "exact"
    words = [letters(w) for w in re.split(r"\s+", sentence)]
    words = [w for w in words if len(w) > 2]
    if len(words) >= 4 and sum(w in text for w in words) >= 0.9 * len(words):
        return "words"
    return None


def main():
    shift = int(sys.argv[sys.argv.index("--shift") + 1]) if "--shift" in sys.argv else 0
    path, total = None, collections.Counter()
    courses = collections.Counter()
    wrong = []
    sums = collections.Counter()
    for line in open(sys.argv[1], encoding="utf-8"):
        kind, *rest = line.rstrip("\n").split("\t")
        if kind == "COURSE":
            path = rest[0]
            courses[rest[1]] += 1
            for name, value in re.findall(r"(\w+)=(\d+)", rest[2] if len(rest) > 2 else ""):
                sums[(rest[1], name)] += int(value)
        elif kind == "FAULT":
            total["fault"] += 1
            print(f"FAULT {path}: {rest[0]}", file=sys.stderr)
        elif kind == "QUOTE":
            number, sentence = int(rest[0]) + shift, rest[1]
            total["quotes"] += 1
            how = found(sentence, page(path, number))
            if how:
                total[how] += 1
            elif any(found(sentence, page(path, number + d)) == "exact" for d in (-1, 1)):
                total["other page"] += 1
                wrong.append((path, number, sentence))
            else:
                total["not found"] += 1
                wrong.append((path, number, sentence))
    print("documents:", dict(courses))
    print("followed:", {k: v for (state, k), v in sums.items() if state == "followed"})
    print("sentences shown:", dict(total))
    if "--wrong" in sys.argv:
        for path, number, sentence in wrong:
            print(f"{path.split('/')[-1]} p. {number}: {sentence[:160]}")


if __name__ == "__main__":
    main()
