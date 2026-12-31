"""Contrôle le dataset avant tout entraînement. Le moindre défaut arrête le workflow."""
import re
import sys

from common import ROOT, STYLES, check, detokenize, read_jsonl, tokenize
from generate import SIZES, VERSION, split_nouns

BAD = {
    "élision ou contraction": re.compile(r"\b(?:de le|de les|à le|à les|ce [aeiouyéèê]|le [aeiouéèê]|la [aeiouéèê]|que [aeiouéèê]\w+ )\b", re.I),
    "espace": re.compile(r"  | [.,)]|^\s|\s$"),
    "donnée personnelle": re.compile(r"@|https?:|www\.|\d{9,}"),
}


def main():
    errors, seen = [], {}
    folder = ROOT / "datasets" / "generated" / VERSION
    benchmark = {r["input"] for r in read_jsonl(ROOT / "benchmarks" / "fr_reformulation_v1.jsonl")}
    for name, size in SIZES.items():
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
            for text in (r["input"], r["output"]):
                errors += [f"{where} : {label} : {text}" for label, bad in BAD.items() if bad.search(text)]
                if detokenize(tokenize(text)) != text:
                    errors.append(f"{where} : découpage non réversible : {text}")
            problems = check(r["input"], r["output"], r["instruction"])
            repeated += "répétition" in problems
            errors += [f"{where} : {p} : {r['input']} => {r['output']}" for p in problems if p != "répétition"]
        if repeated > size * 0.005:
            errors.append(f"{name} : {repeated} répétitions")
        print(f"{name} : {len(rows)} exemples contrôlés")
    words = {k: {w for ws in v.values() for w in ws} for k, v in split_nouns().items()}
    for a, b in (("train", "validation"), ("train", "test"), ("validation", "test")):
        if words[a] & words[b]:
            errors.append(f"noms communs à {a} et {b} : {sorted(words[a] & words[b])[:5]}")
    print("\n".join(errors[:40]) or "Aucun défaut détecté.")
    sys.exit(bool(errors))


if __name__ == "__main__":
    main()
