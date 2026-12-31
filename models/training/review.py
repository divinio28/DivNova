"""Complète une expérience avec les mesures de docs/benchmarks/EVALUATION_METHOD.md, langue par langue.

    python review.py 003                 mesures sur les phrases réelles analysées
    python review.py 003 --sheet lot.csv feuille de relecture humaine, à l'aveugle

La clé de la feuille est écrite à côté, à n'ouvrir qu'après la notation.
"""
import argparse
import csv
import json
import random

from common import CONNECTORS, CONNECTORS_EN, REPO, check, content, same_word, strip_list_numbers, tokenize


def words(text):
    return [t.lower() for t in tokenize(text) if t[0].isalnum()]


def measures(rows, code, field):
    """Parts de phrases avec un mot doublé, avec un mot absent de la source, et part des suites de trois mots reprises."""
    doubled = invented = 0
    reused = []
    for r in rows:
        source, out = words(r["input"]), words(r[field])
        doubled += any(a == b for a, b in zip(out, out[1:]))
        joined = (CONNECTORS_EN if code == "en" else CONNECTORS).sub(" ", r["input"])
        known = content(tokenize(joined), code)
        said = content(strip_list_numbers(tokenize(r[field])), code)
        invented += any(not any(same_word(w, k, code) for k in known) for w in said)
        grams = [tuple(out[i : i + 3]) for i in range(len(out) - 2)]
        before = {tuple(source[i : i + 3]) for i in range(len(source) - 2)}
        if grams:
            reused.append(sum(g in before for g in grams) / len(grams))
    n = len(rows)
    faithful = sum(not check(r["input"], r[field], r["instruction"], code) for r in rows)
    return {"phrases": n, "mot doublé": doubled / n, "mot absent de la source": invented / n,
            "sans défaut de fidélité détecté": faithful / n, "suites de trois mots reprises": sum(reused) / len(reused)}


def main():
    args = argparse.ArgumentParser()
    args.add_argument("experiment")
    args.add_argument("--sheet")
    args = args.parse_args()
    metrics = json.loads((REPO / "docs" / "experiments" / "metrics" / f"{args.experiment}.json").read_text(encoding="utf-8"))
    sets = {code: metrics["samples"][key] for code, key in (("fr", "reel_analyse"), ("en", "en_reel_analyse")) if key in metrics["samples"]}
    print("| Langue | Texte | " + " | ".join(measures(sets["fr"], "fr", "output")) + " |")
    for code, rows in sets.items():
        for label, field in (("modèle", "output"), ("référence humaine", "expected"), ("source recopiée", "input")):
            cells = [str(v) if isinstance(v, int) else f"{100 * v:.0f} %" for v in measures(rows, code, field).values()]
            print(f"| {code} | {label} | " + " | ".join(cells) + " |")
    if args.sheet:
        items = [(code, r, who) for code, rows in sets.items() for r in rows for who in ("output", "expected", "input")]
        random.Random(args.experiment).shuffle(items)
        with open(args.sheet, "w", encoding="utf-8-sig", newline="") as f, open(args.sheet + ".cle", "w", encoding="utf-8", newline="") as k:
            sheet, answers = csv.writer(f), csv.writer(k)
            sheet.writerow(["n°", "langue", "consigne", "phrase du cours", "phrase à juger", "même sens (0-2)", "rien d'inventé (oui/non)",
                            "fluidité (0-2)", "dit autrement (0-2)", "aide l'élève (0-2)", "remarque"])
            answers.writerow(["n°", "origine"])
            for i, (code, r, who) in enumerate(items, 1):
                sheet.writerow([i, code, r["instruction"], r["input"], r[who], "", "", "", "", "", ""])
                answers.writerow([i, {"output": "modèle", "expected": "référence", "input": "source"}[who]])


if __name__ == "__main__":
    main()
