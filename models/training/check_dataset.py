"""Contrôle le dataset avant tout entraînement. Le moindre défaut arrête le workflow."""
import re
import sys

import json

import generate_en
from common import ROOT, STYLES, check, detokenize, language, read_jsonl, tokenize
from generate import SEED, VERSIONS, split_nouns

BAD = {
    "élision ou contraction": re.compile(r"\b(?:de le|de les|à le|à les|ce [aeiouyéèê]|le [aeiouéèê]|la [aeiouéèê]|que [aeiouéèê]\w+ )\b", re.I),
    "espace": re.compile(r"  | [.,)]|^\s|\s$"),
    "donnée personnelle": re.compile(r"@|https?:|www\.|\d{9,}"),
}


BAD_EN = {
    "article": re.compile(r"\ba [aeio]|\ban [^aeiou]", re.I),
    "accord": re.compile(r"\b\w+[^aeiou]ys\b"),
    **{k: v for k, v in BAD.items() if k != "élision ou contraction"},
}


def main(version):
    errors, seen = [], {}
    folder = ROOT / "datasets" / "generated" / version
    benchmark = {r["input"] for code in ("fr", "en") for r in read_jsonl(ROOT / "benchmarks" / f"{code}_reformulation_v1.jsonl")}
    sizes = json.loads((ROOT / "datasets" / f"manifest_{version}.json").read_text(encoding="utf-8"))["files"]
    for name, size in ((k, v["examples"]) for k, v in sizes.items()):
        rows, repeated = read_jsonl(folder / f"{name}.jsonl"), 0
        if len(rows) != size:
            errors.append(f"{name} : {len(rows)} exemples au lieu de {size}")
        for i, r in enumerate(rows):
            where = f"{name}:{i + 1}"
            if r["instruction"] not in STYLES or not r["input"].strip() or not r["output"].strip():
                errors.append(f"{where} : champ invalide")
            if r["input"] in seen:
                errors.append(f"{where} : doublon de {seen[r['input']]}")
            seen[r["input"]] = where
            if r["input"] in benchmark:
                errors.append(f"{where} : phrase du benchmark")
            code = language(r)
            for text in (r["input"], r["output"]):
                errors += [f"{where} : {label} : {text}" for label, bad in (BAD_EN if code == "en" else BAD).items() if bad.search(text)]
                if detokenize(tokenize(text), code) != text:
                    errors.append(f"{where} : découpage non réversible : {text}")
            problems = check(r["input"], r["output"], r["instruction"], code)
            repeated += "répétition" in problems
            errors += [f"{where} : {p} : {r['input']} => {r['output']}" for p in problems if p != "répétition"]
        if repeated > size * 0.005:
            errors.append(f"{name} : {repeated} répétitions")
        print(f"{version}, {name} : {len(rows)} exemples contrôlés")
    words = {k: {w for ws in v.values() for w in ws} for k, v in split_nouns().items()}
    english = {k: {w for pair in v for w in pair} for k, v in generate_en.split_nouns(SEED).items()}
    for a, b in (("train", "validation"), ("train", "test"), ("validation", "test")):
        if words[a] & words[b]:
            errors.append(f"noms communs à {a} et {b} : {sorted(words[a] & words[b])[:5]}")
        if english[a] & english[b]:
            errors.append(f"noms anglais communs à {a} et {b} : {sorted(english[a] & english[b])[:5]}")
    print("\n".join(errors[:40]) or "Aucun défaut détecté.")
    return not errors


if __name__ == "__main__":
    sys.exit(not all([main(version) for version in VERSIONS]))
