#!/usr/bin/env python3
"""Cuts open courses into extracts of about 400 words, half for tuning and half for testing.

The documents the extracts come from are also written whole (up to 6,000 words), because that
is what the application reads: OUTPUT/HALF/extracts and OUTPUT/HALF/documents.

    python3 extract.py CLONES OUTPUT [SOURCES [--scripts]]

CLONES holds one clone per repository of SOURCES (sources.tsv by default), named owner_repository. A file never
gives extracts to both halves. Files are read as text: nothing they contain is executed.
"""
import hashlib
import html
import re
import subprocess
import sys
from pathlib import Path

WORDS, PER_HALF, PER_FILE = 400, 12, 3
COMMON = {"fr": set("le la les des est une dans que qui pour sur avec sont par du au".split()),
          "en": set("the of and is that for with are by this from which as was be to".split())}


def prose(path, scripts=False):
    kind = path.suffix
    if kind == ".pdf":
        text = subprocess.run(["pdftotext", "-q", str(path), "-"], capture_output=True).stdout.decode("utf-8", "replace")
    else:
        text = path.read_text(encoding="utf-8", errors="replace")
    if scripts and kind == ".html":
        # Some pages keep their course in a script: its sentences are read, never run.
        strings = re.findall(r"""(["'`])((?:\\.|(?!\1).){20,}?)\1""", " ".join(re.findall(r"(?is)<script\b[^>]*>(.*?)</script>", text)))
        text += "".join(f"<p>{s}</p>" for _, s in strings if not re.search(r"[{};=]", s))
    if kind in {".html", ".cnxml", ".ptx"}:
        text = re.sub(r"(?is)<(script|style|metadata|nav|head)\b.*?</\1>|<!--.*?-->", " ", text)
        text = re.sub(r"(?i)</?(p|para|li|item|div|h\d|title|br|tr|section|note)\b[^>]*>", "\n", text)
        text = html.unescape(re.sub(r"(?s)<[^>]+>", " ", text))
    elif kind == ".tex":
        text = text.split(r"\begin{document}")[-1]
        text = re.sub(r"(?m)(?<!\\)%.*$", "", text)
        text = re.sub(r"\$\$.*?\$\$|\$[^$]*\$|\\\[.*?\\\]|\\begin\{(align\*?|equation\*?|tikzpicture)\}.*?\\end\{\1\}", " ", text, flags=re.S)
        text = re.sub(r"\\[a-zA-Z]+\*?(\[[^\]]*\])?|[{}~\\]", " ", text)
    else:
        text = re.sub(r"(?s)^---\n.*?\n---\n|```.*?```|^----\n.*?^----\n", " ", text, flags=re.M)
        text = re.sub(r"!\[[^\]]*\]\([^)]*\)|https?://\S+", " ", text)
        text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
    lines = [re.sub(r"\s+", " ", line).strip(" #*>|-_=") for line in text.splitlines()]
    return [line for line in lines if len(line.split()) >= 4 and sum(c.isalpha() for c in line) > 0.6 * len(line)]


def main():
    listing = Path(sys.argv[3]) if len(sys.argv) > 3 else Path(__file__).parent / "sources.tsv"
    clones, output = Path(sys.argv[1]), Path(sys.argv[2])
    sources = [l.split("\t") for l in listing.read_text().splitlines() if l and l[0] != "#"]
    counts = {}
    for subject, language, repository, _, pattern in sources:
        root = clones / repository.replace("/", "_")
        name = re.sub(r"\W+", "_", f"{repository}_{pattern.split('/')[-1].split('.')[0]}").strip("_")
        found = {"tuning": [], "test": []}
        whole = {"tuning": [], "test": []}
        files = [p for p in root.glob(pattern) if p.is_file() and not p.is_symlink() and ".git" not in p.parts]
        # The order depends on the name only, so it is stable and not chosen.
        for path in sorted(files, key=lambda p: hashlib.sha256(str(p.relative_to(root)).encode()).hexdigest()):
            extracts, current, size = [], [], 0
            lines = prose(path, "--scripts" in sys.argv)
            for line in lines:
                current.append(line)
                size += len(line.split())
                if size >= WORDS:
                    extracts.append("\n\n".join(current))
                    current, size = [], 0
            if not extracts and size >= 150:
                extracts.append("\n\n".join(current))
            words = lambda t: re.findall(r"\w+", t.lower())
            share = lambda t, l: sum(w in COMMON[l] for w in words(t)) / max(1, len(words(t)))
            other = "en" if language == "fr" else "fr"
            extracts = [t for t in extracts if share(t, language) > 0.08 and share(t, language) > 2 * share(t, other)]
            half = min(found, key=lambda h: (len(found[h]), h))
            if extracts:
                whole[half].append(" ".join("\n\n".join(lines).split(" ")[:6000]))
            step = max(1, len(extracts) // PER_FILE)
            found[half] += [(path.relative_to(root), t) for t in extracts[::step][:PER_FILE]]
            if min(map(len, found.values())) >= PER_HALF:
                break
        for kind, sets in (("extracts", {h: [t for _, t in found[h]][:PER_HALF] for h in found}), ("documents", whole)):
            for half, texts in sets.items():
                target = output / half / kind / language / subject
                target.mkdir(parents=True, exist_ok=True)
                for i, text in enumerate(texts):
                    (target / f"{name}-{i:02}.txt").write_text(text + "\n", encoding="utf-8")
                key = half, kind, language, subject
                counts[key] = counts.get(key, 0) + len(texts)
    for key, n in sorted(counts.items()):
        print(*key, n)


if __name__ == "__main__":
    main()
