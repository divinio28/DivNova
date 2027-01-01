#!/usr/bin/env python3
"""Damages the PDFs of the corpus in many ways and checks that DivNova survives.

    python3 validation/damage.py <folder of PDFs> [number] [seed]

Each file must be read or refused, without a crash, within a time and a memory limit.
Run validation/run.py first: it builds the tool and the documents.
"""
import json
import random
import re
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

TOOL = Path(__file__).resolve().parents[1] / "rust/target/release/validation"
SECONDS, MEGABYTES = 60, 500


def flip(r, b):
    for _ in range(r.randint(1, 60)):
        b[r.randrange(len(b))] = r.randrange(256)
    return b


def cut(r, b):
    return b[: r.randrange(1, len(b))]


def repeat(r, b):
    a = r.randrange(len(b))
    piece = b[a : a + r.randint(10, 5000)]
    return b[:a] + piece * r.randint(2, 40) + b[a:]


def remove(r, b):
    a = r.randrange(len(b))
    return b[:a] + b[a + r.randint(1, 3000) :]


def inflate(r, b):
    """Lengths, counts and references that announce far more than there is."""
    places = list(re.finditer(rb"\d+", bytes(b)))
    for m in r.sample(places, min(len(places), r.randint(1, 8))):
        b = b.replace(m.group(), str(r.choice([0, 1, 65535, 2**31 - 1, 2**63, 10**30])).encode(), 1)
    return b


def main():
    folder, count = Path(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 200
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    r = random.Random(seed)
    files = sorted(f for f in folder.glob("*.pdf") if f.stat().st_size < 1_000_000)
    outcome, bad, worst = Counter(), [], (0, 0)
    with tempfile.TemporaryDirectory() as temp:
        target = Path(temp) / "damaged.pdf"
        for i in range(count):
            source, way = r.choice(files), r.choice([flip, cut, repeat, remove, inflate])
            target.write_bytes(bytes(way(r, bytearray(source.read_bytes()))))
            name = f"{i} {source.stem} {way.__name__}"
            try:
                done = subprocess.run([str(TOOL), "understand", str(target)], capture_output=True, text=True, timeout=SECONDS)
            except subprocess.TimeoutExpired:
                bad.append(f"{name}: more than {SECONDS} s")
                continue
            if done.returncode:
                bad.append(f"{name}: stopped with {done.returncode}: {done.stderr[-200:]}")
                continue
            seen = json.loads(done.stdout)
            outcome["refused" if "refused" in seen else "read"] += 1
            worst = max(worst[0], seen["ms"]), max(worst[1], seen["peak_mb"])
            if seen["peak_mb"] > MEGABYTES:
                bad.append(f"{name}: {seen['peak_mb']} MB")
    print(f"{count} damaged files, seed {seed}: {dict(outcome)}, at most {worst[0]} ms and {worst[1]} MB, {len(bad)} problem(s)", *bad, sep="\n  ")
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
