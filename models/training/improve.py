#!/usr/bin/env python3
"""From one version of the model to the next: compare, find what is weak, promote or refuse.

    python improve.py compare BEFORE.jsonl AFTER.jsonl [--readings readings.json] [--out report.md]
    python improve.py blind   FOLDER ONE.jsonl TWO.jsonl […]       # answers to read, names hidden
    python improve.py reveal  FOLDER                              # after FOLDER/scores.json is written

The files are the answers written by `finetune.py assess`. Both versions must have answered
exactly the same questions. Standard library only.

A version is promoted only when every rule holds (see RULES). Nothing here installs a model,
and an earlier version is never deleted: registry.json keeps them all.
"""

import argparse
import collections
import json
import math
import pathlib
import random

ENOUGH = 20  # with fewer paired answers, a group is shown but decides nothing
RULES = """progrès démontré sur l'ensemble (p < 0,01)
aucun groupe matière, niveau, langue en recul net (p < 0,05, ou plus de 5 points sur 20 réponses ou plus)
lecture à l'aveugle faite, meilleure que la version précédente, sans erreur grave en plus
jeu final scellé passé une seule fois, avec les mêmes règles
mesures sur un vrai téléphone""".split("\n")


def read(path):
    with open(path, encoding="utf-8") as f:
        rows = [json.loads(line) for line in f if line.strip()]
    return {(r["group"], r["id"], r["request"]): r for r in rows}


def sign(wins, losses):
    """Chance of such a gap, or a larger one, if both versions were equal (exact, two sides)."""
    n, k = wins + losses, max(wins, losses)
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(k, n + 1)) / 2**n) if n else 1.0


def paired(before, after):
    if set(before) != set(after):
        raise SystemExit("the two versions did not answer the same questions")
    cells = collections.defaultdict(lambda: [0, 0, 0, 0, 0])  # told, right before, right after, wins, losses
    for key, b in before.items():
        a = after[key]
        # "None" is for a person: not surely wrong. Only a sure mistake counts against a version here.
        told_b, told_a = b["right"] is not False, a["right"] is not False
        for name in (("ensemble",), (b["group"].split()[1], b["subject"], b["level"], b["lang"])):
            c = cells[name]
            c[0] += 1
            c[1] += told_b
            c[2] += told_a
            c[3] += told_a and not told_b
            c[4] += told_b and not told_a
    return cells


def judge(cells, readings=None, final=None, phone=None):
    """Reasons to refuse; empty when the new version may be promoted."""
    reasons = []
    n, right_b, right_a, wins, losses = cells[("ensemble",)]
    if not (wins > losses and sign(wins, losses) < 0.01):
        reasons.append(f"progrès non démontré : {right_b} → {right_a} réponses acceptées sur {n}, p = {sign(wins, losses):.3f}")
    for name, (n, b, a, wins, losses) in sorted(cells.items()):
        if name != ("ensemble",) and n >= ENOUGH and losses > wins and (sign(wins, losses) < 0.05 or (b - a) / n > 0.05):
            reasons.append(f"recul : {', '.join(name)}, {b} → {a} sur {n}")
    if not readings:
        reasons.append("lecture à l'aveugle non faite")
    elif readings["after"]["mean"] <= readings["before"]["mean"] or readings["after"]["serious"] > readings["before"]["serious"]:
        reasons.append(f"lecture à l'aveugle : {readings['before']} → {readings['after']}")
    if not final:
        reasons.append("jeu final scellé non passé")
    if not phone:
        reasons.append("aucune mesure sur un vrai téléphone")
    return reasons


def report(cells, reasons):
    out = ["# Comparaison de deux versions · Comparison of two versions", "", f"**{'REFUSÉE · REFUSED' if reasons else 'PROMUE · PROMOTED'}**", ""]
    out += [f"- {r}" for r in reasons]
    out += ["", "« Acceptées » : ce qu'un calcul ne peut pas déclarer faux. Ce n'est pas une note de qualité.", "",
            "| Tâche, matière, niveau, langue | Réponses | Avant | Après | Gagnées | Perdues | p |", "|---|---:|---:|---:|---:|---:|---:|"]
    for name, (n, b, a, w, l) in sorted(cells.items(), key=lambda c: (c[0] != ("ensemble",), c[1][2] / c[1][0])):
        few = " (peu de réponses)" if n < ENOUGH and name != ("ensemble",) else ""
        out.append(f"| {', '.join(name)}{few} | {n} | {b} | {a} | {w} | {l} | {sign(w, l):.3f} |")
    weak = [(a / n, name) for name, (n, b, a, w, l) in cells.items() if name != ("ensemble",) and a / n < 0.7]
    out += ["", "## À corriger en premier · To fix first", ""]
    out += [f"- {', '.join(name)} : {100 * share:.0f} %" for share, name in sorted(weak)] or ["- rien sous 70 %"]
    return "\n".join(out) + "\n"


def blind(files, folder, seed=20270102):
    """Courses only, for two versions or more. The key is written apart: read `pairs.md`, write
    `scores.json`, then reveal."""
    folder, sets = pathlib.Path(folder), {pathlib.Path(f).stem.split(".")[0]: read(f) for f in files}
    if len(sets) != len(files):
        raise SystemExit("two files have the same name")
    folder.mkdir(parents=True, exist_ok=True)
    pick, key, out, first = random.Random(seed), {}, [], next(iter(sets.values()))
    for i, k in enumerate(sorted(k for k in first if k[0].startswith("course "))):
        names = list(sets)
        pick.shuffle(names)
        out += [f"## {i + 1} · {k[0]}", "", k[2], ""]
        for letter, who in zip("ABCDEFGH", names):
            key[f"{i + 1}{letter}"] = who
            out += [f"### {i + 1}{letter}", "", sets[who][k]["answer"], ""]
    (folder / "pairs.md").write_text("\n".join(out), encoding="utf-8")
    (folder / "key.json").write_text(json.dumps(key, indent=1), encoding="utf-8")


def reveal(folder):
    """scores.json: {"1A": {"relevant": 0-2, "right": 0-2, "clear": 0-2}, …}. "right": 0 is a serious mistake."""
    folder = pathlib.Path(folder)
    key, scores = (json.loads((folder / f"{n}.json").read_text(encoding="utf-8")) for n in ("key", "scores"))
    if set(key) != set(scores):
        raise SystemExit("every answer must be read before the names are shown")
    out = {}
    for who in sorted(set(key.values())):
        mine = [scores[k] for k in key if key[k] == who]
        out[who] = {"read": len(mine), "mean": round(sum(s["relevant"] + s["right"] + s["clear"] for s in mine) / len(mine), 2),
                    "serious": sum(s["right"] == 0 for s in mine), **{f: round(sum(s[f] for s in mine) / len(mine), 2) for f in ("relevant", "right", "clear")}}
    (folder / "readings.json").write_text(json.dumps(out, indent=1), encoding="utf-8")
    return out


if __name__ == "__main__":
    a = argparse.ArgumentParser()
    a.add_argument("command", choices=["compare", "blind", "reveal"])
    a.add_argument("paths", nargs="+")
    a.add_argument("--readings")
    a.add_argument("--out")
    o = a.parse_args()
    if o.command == "reveal":
        print(json.dumps(reveal(o.paths[0]), indent=1))
    elif o.command == "blind":
        blind(o.paths[1:], o.paths[0])
    else:
        found = paired(read(o.paths[0]), read(o.paths[1]))
        told = json.load(open(o.readings)) if o.readings else None
        if told:
            told = dict(zip(("before", "after"), (told[pathlib.Path(f).stem.split(".")[0]] for f in o.paths)))
        text = report(found, judge(found, told))
        pathlib.Path(o.out).write_text(text, encoding="utf-8") if o.out else print(text)
