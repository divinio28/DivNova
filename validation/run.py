#!/usr/bin/env python3
"""Validates DivNova on documents and learners whose right answers are known.

    python3 validation/run.py [--corpus DIR] [--report FILE] [--history FILE] [--accept]

A check that fails is always shown. The run itself fails only when a check that passed in
baseline.json no longer does, or when time or memory goes over its limit: what DivNova has
never known how to do is a gap, listed as such, and not an accident. --accept rewrites
baseline.json, and refuses to lose a check that used to pass.
"""
from fractions import Fraction
import argparse
import json
import re
import subprocess
import sys
import tempfile
import unicodedata
from datetime import date
from pathlib import Path
from statistics import mean

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
TOOL = ROOT / "rust/target/release/validation"
ABILITIES = {"text": "Texte du cours", "notions": "Notions définies", "subject": "Matière", "meaning": "Sens, sans les mots du cours", "absent": "Information absente signalée",
             "formulas": "Formules", "tables": "Tableaux", "charts": "Graphiques", "diagrams": "Diagrammes", "maps": "Cartes", "pictures": "Images scientifiques",
             "scans": "Documents scannés", "exercises": "Exercices du document", "solutions": "Corrigés du document", "variants": "Variantes calculées", "large": "Document volumineux",
             "explained": "Notion nouvelle expliquée d'abord", "own_words": "Explication avec d'autres mots que le cours", "discipline": "Exercices propres à la discipline",
             "corrections": "Corrections justifiées", "difficulty": "Difficulté qui suit l'élève", "progress": "Progression mesurée", "variety": "Assez d'exercices différents",
             "fit": "Adapté à l'âge", "speed": "Temps", "memory": "Mémoire"}


def fair(original, variant):
    """Only figures change, and every equality of the solution is right. Shares nothing with the engine."""
    words = lambda text: re.sub(r"[\d\s.,/]+", "", text or "")
    values = [variant["context"], variant["statement"]] != [original["context"] or "", original["statement"]]
    text = re.sub(r"(?<=\d)[\u00a0\u202f ](?=\d{3}\b)", "", variant["solution"]).replace("×", "*").replace("÷", "/").replace("−", "-")
    text = re.sub(r"(?<=\d),(?=\d)", ".", text)
    sides = [[Fraction(eval(re.sub(r"(\d+(?:\.\d+)?)", r'Fraction("\1")', s), {"Fraction": Fraction})) for s in chain.split("=")]
             for chain in re.findall(r"[\d.]+(?:\s*[-+*/=]\s*[\d.]*\d)+", text) if "=" in chain]
    made = "Calcul" in variant["statement"] and words(variant["solution"]) != words(original["solution"])
    return values and bool(sides) and all(len(set(s)) == 1 for s in sides) and (made or words(variant["statement"]) == words(original["statement"]))


def plain(text):
    text = unicodedata.normalize("NFKC", str(text)).replace("’", "'").casefold()
    return re.sub(r"\s+", " ", text)


def tool(*args):
    done = subprocess.run([str(TOOL), *map(str, args)], capture_output=True, text=True, timeout=600)
    if done.returncode:
        raise RuntimeError(f"{args[:2]}: {done.stderr[-600:]}")
    return json.loads(done.stdout)


class Results:
    def __init__(self):
        self.checks = []

    def add(self, ident, ability, language, ok, detail=""):
        self.checks.append({"id": ident, "ability": ability, "language": language, "ok": bool(ok), "detail": str(detail)[:300]})


def documents(folder, results, measures):
    for d in json.loads((HERE / "corpus.json").read_text())["documents"]:
        name, language = d["file"], d["language"]
        seen = tool("understand", folder / f"{name}.pdf", *[q["q"] for q in d["questions"]])
        measures[name] = {"seconds": seen["ms"] / 1000, "peak_mb": seen["peak_mb"], "pages": seen.get("page_count", 0)}
        results.add(f"{name}/speed", "speed", language, seen["ms"] / 1000 <= d.get("max_seconds", 5), f"{seen['ms']} ms")
        results.add(f"{name}/memory", "memory", language, seen["peak_mb"] <= d.get("max_mb", 60), f"{seen['peak_mb']} Mo")
        refused = seen.get("refused")
        if d["subject"]:
            results.add(f"{name}/subject", "subject", language, seen.get("subject") == d["subject"], refused or seen.get("subject"))
        known = [plain(t) for t in seen.get("definitions", [])]
        for notion in d["notions"]:
            results.add(f"{name}/notion/{notion}", "notions", language, plain(notion) in known, refused or ", ".join(known))
        # No function gives them yet; the day one does, it will be read here.
        found = seen.get("document_exercises", [])
        varied = [e for e in found if e["variants"]]
        for i in range(d.get("variants", 0)):
            results.add(f"{name}/variant/{i + 1}", "variants", language, i < len(varied) and all(fair(varied[i], v) for v in varied[i]["variants"]), refused or f"{len(varied)} exercices avec variantes")
        for i in range(d["document_exercises"]):
            results.add(f"{name}/exercise/{i + 1}", "exercises", language, len(found) > i and found[i].get("statement"), refused or f"{len(found)} trouvés")
        for i in range(d["document_solutions"]):
            results.add(f"{name}/solution/{i + 1}", "solutions", language, len(found) > i and found[i].get("solution"), refused or f"{len(found)} trouvés")
        answers = seen.get("answers", [{}] * len(d["questions"]))
        for i, (q, a) in enumerate(zip(d["questions"], answers)):
            ident = f"{name}/question/{i + 1}"
            passages = a.get("passages", [])
            if q["needs"] == "absent":
                # Saying which words the course never uses, or finding nothing, is the honest answer.
                results.add(ident, "absent", language, a and (a["coverage"] != "Full" or not passages), f"{q['q']} → {a.get('coverage')}")
                continue
            def good(p):
                return all(any(plain(form) in plain(p["text"]) for form in forms) for forms in q["all"]) and q.get("page", p["page"]) == p["page"]
            best = passages[0]["text"] if passages else refused or "aucun passage"
            # The passage shown first is the answer a learner reads.
            results.add(ident, q["needs"], language, bool(passages) and good(passages[0]), f"{q['q']} → {best}")


def sentences(text):
    return [s for s in re.split(r"(?<=[.!?])\s+", text) if s]


def learners(folder, results, measures):
    corpus = {d["file"]: d for d in json.loads((HERE / "corpus.json").read_text())["documents"]}
    with tempfile.TemporaryDirectory() as temp:
        for s in json.loads((HERE / "scenarios.json").read_text())["learners"]:
            def play(**changes):
                profile = Path(temp) / "profile.json"
                profile.write_text(json.dumps({**s, **changes}))
                return tool("learn", s["area"], folder / f"{s['course']}.pdf" if s["area"] == "course" else s["language"], profile)
            who, language = s["id"], s["language"]
            run = play()
            expert, lost = play(start=4, learns=0), play(start=0, learns=0)
            steps = run["steps"]
            learn = [x for x in steps if x["session"] > 0]
            # Something to teach: a skill never met, or never answered right, taken up in a new session.
            new, right, today = [], set(), set()
            for x in lost["steps"]:  # whoever knows nothing must be taught everything
                aim = [k for k in x["skills"] if k not in right]
                if x["session"] > 0 and (x["reason"] == "New" or x["reason"] == "Mistake" and len(aim) == len(x["skills"]) and not {(x["session"], k) for k in aim} & today):
                    new.append(x)
                right |= set(x["skills"]) if x["right"] else set()
                today |= {(x["session"], k) for k in x["skills"]}
            count = f"{len(steps)} exercices, {len({x['id'] for x in steps})} différents"
            measures[f"learner:{who}"] = {"exercises": len(steps), "different": len({x["id"] for x in steps})}
            results.add(f"{who}/explained", "explained", language, new and all(x["explanation"] for x in new), f"{sum(bool(x['explanation']) for x in new)} sur {len(new)}")
            source = plain(" ".join(p["text"] for p in tool("understand", folder / f"{s['course']}.pdf")["pages"]))
            lines = [line for x in learn for line in x["explanation"]]
            # An explanation that is a sentence of the course adds nothing to reading it.
            own = [line for line in lines if plain(line) not in source]
            results.add(f"{who}/own_words", "own_words", language, lines and len(own) >= len(lines) / 2, f"{len(own)} phrases sur {len(lines)} ne sont pas copiées du cours")
            fits = [x for x in steps if re.search(s["discipline"], f"{x['kind']} {x['question']} {x['answer']}")]
            results.add(f"{who}/discipline", "discipline", language, steps and len(fits) >= len(steps) / 3, f"{len(fits)} sur {len(steps)}")
            justified = [x for x in steps if x["proof"] and x.get("answer_accepted", True) and (x["kind"] not in ("choice", "recall") or plain(x["answer"])[:5] in plain(x["proof"]))]
            results.add(f"{who}/corrections", "corrections", language, steps and len(justified) == len(steps), f"{len(justified)} sur {len(steps)}")
            hard = [mean([x["difficulty"] for x in r["steps"]] or [0]) for r in (lost, expert)]
            results.add(f"{who}/difficulty", "difficulty", language, hard[1] >= hard[0] + 0.8, f"moyenne {hard[0]:.1f} pour un élève perdu, {hard[1]:.1f} pour un expert")
            top = [mean(r["levels"][-1].values()) if r["levels"][-1] else 0 for r in (lost, run, expert)]
            # Answers are drawn at random: half a level between two strong learners means nothing.
            start = mean(run["levels"][0].values()) if run["levels"][0] else 0
            results.add(f"{who}/progress", "progress", language, top[0] + 1 <= top[2] and top[0] <= top[1] <= top[2] + 0.5 and top[1] > start,
                        f"niveau moyen sur 5 : {start:.1f} au départ, {top[1]:.1f} à la fin ; élève perdu {top[0]:.1f}, expert {top[2]:.1f}")
            results.add(f"{who}/variety", "variety", language, len({x["id"] for x in steps}) >= 20, count)
            if s.get("longest_sentence"):
                easy = [x for x in steps if x["difficulty"] == 1]
                words = max((len(t.split()) for x in easy for t in sentences(x["question"])), default=0)
                numbers = [int(n) for x in easy for n in re.findall(r"\d+", x["question"])]
                ok = easy and words <= s["longest_sentence"] and max(numbers, default=0) <= s.get("largest_number", 10**9)
                results.add(f"{who}/fit", "fit", language, ok, f"phrase la plus longue {words} mots, plus grand nombre {max(numbers, default=0)}")
            assert corpus[s["course"]]


def write_report(results, measures, before, path, commit):
    passed = {c["id"] for c in results.checks if c["ok"]}
    old = set(before["passed"]) if before else set()
    lines = ["# Validation de DivNova", "", f"{date.today():%d/%m/%Y}, moteur `{commit}`. Documents et élèves sont fabriqués par le projet, avec des réponses connues d'avance.",
             "", f"**{len(passed)} contrôles réussis sur {len(results.checks)}.** " + (f"Version précédente (`{before['commit']}`) : {len(old)} sur {before['total']}." if before else "Première mesure."),
             "", "Un élève simulé vérifie que les questions suivent les réponses. Il ne montre pas qu'un vrai élève comprendrait. Rien ici n'est mesuré sur un téléphone.", ""]
    for title, wanted in (("Régressions", [c for c in results.checks if not c["ok"] and c["id"] in old]), ("Nouveaux succès", [c for c in results.checks if c["ok"] and before and c["id"] not in old])):
        if wanted:
            lines += [f"## {title}", ""] + [f"- `{c['id']}` : {c['detail']}" for c in wanted] + [""]
    lines += ["## Par capacité et par langue", "", "| Capacité | Français | Anglais |", "|---|---:|---:|"]
    for ability, name in ABILITIES.items():
        cells = []
        for language in ("fr", "en"):
            mine = [c["ok"] for c in results.checks if c["ability"] == ability and c["language"] == language]
            cells.append(f"{sum(mine)}/{len(mine)}" if mine else "–")
        lines.append(f"| {name} | {cells[0]} | {cells[1]} |")
    lines += ["", "## Temps et mémoire", "", "Sur la machine qui a fait le contrôle, pas sur un téléphone.", "", "| Document | Pages | Temps | Mémoire |", "|---|---:|---:|---:|"]
    lines += [f"| {n} | {m['pages']} | {m['seconds']:.2f} s | {m['peak_mb']} Mo |" for n, m in measures.items() if "pages" in m]
    lines += ["", "## Contrôles qui échouent", "", "Ils restent ici tant qu'ils échouent.", ""]
    for ability, name in ABILITIES.items():
        bad = [c for c in results.checks if c["ability"] == ability and not c["ok"]]
        if bad:
            lines += [f"**{name}**", ""] + [f"- `{c['id']}` : {c['detail'].replace('|', '/')}" for c in bad] + [""]
    Path(path).write_text("\n".join(lines).rstrip() + "\n")


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--corpus")
    args.add_argument("--report", default="/tmp/validation.md")
    args.add_argument("--history")
    args.add_argument("--accept", action="store_true")
    args = args.parse_args()
    subprocess.run(["cargo", "build", "--release", "--locked", "-q", "-p", "validation"], cwd=ROOT / "rust", check=True)
    folder = Path(args.corpus or tempfile.mkdtemp(prefix="divnova-corpus-"))
    subprocess.run([sys.executable, str(HERE / "build.py"), str(folder)], check=True)
    commit = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip()
    results, measures = Results(), {}
    documents(folder, results, measures)
    learners(folder, results, measures)
    saved = HERE / "baseline.json"
    before = json.loads(saved.read_text()) if saved.exists() else None
    write_report(results, measures, before, args.report, commit)
    passed = sorted(c["id"] for c in results.checks if c["ok"])
    lost = sorted(set(before["passed"]) - set(passed)) if before else []
    state = {"commit": commit, "date": f"{date.today()}", "total": len(results.checks), "passed": passed}
    if args.history:
        Path(args.history).write_text(json.dumps({**state, "checks": results.checks, "measures": measures}, ensure_ascii=False, indent=1) + "\n")
    print(f"{len(passed)} sur {len(results.checks)}, {len(lost)} régression(s)", *lost, sep="\n  ")
    if lost:
        sys.exit("A check that used to pass does not any more.")
    if args.accept:
        saved.write_text(json.dumps(state, ensure_ascii=False, indent=1) + "\n")


if __name__ == "__main__":
    main()
