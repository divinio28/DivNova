"""Écrit le rapport d'une expérience à partir de ses mesures. Un ancien rapport n'est jamais remplacé."""
import argparse
import json
from datetime import datetime, timezone
from pathlib import Path

from common import REPO

DOCS = REPO / "docs"
NAMES = {
    "mots_inedits": "Mots inédits (synthétique)",
    "gabarits_inedits": "Tournures inédites (synthétique)",
    "reel_analyse": "Phrases réelles, partie analysée",
    "reel_scellee": "Phrases réelles, partie scellée",
}
ENGLISH = {f"en_{k}": f"Anglais : {v[0].lower()}{v[1:]}" for k, v in NAMES.items()}


def shown(results):
    """Jeux mesurés, français d'abord. Les deux langues ne sont jamais confondues dans une moyenne."""
    return {k: v for k, v in (NAMES | ENGLISH).items() if k in results}

TABLES = {
    "experiments/EXPERIMENTS_INDEX.md": ("# Index des expériences", "Chaque ligne est ajoutée par le workflow « Modèle ». Aucune n'est supprimée.",
        "Expérience | Date (UTC) | Titre | Paramètres | Exact, mots inédits | Exact, réel scellé | Décision"),
    "reports/TRAINING_HISTORY.md": ("# Historique des entraînements", "Durées mesurées sur la machine indiquée, validations comprises.",
        "Expérience | Date (UTC) | Sessions | Pas | Durée | Machine | SHA-256 du modèle"),
    "reports/TEST_HISTORY.md": ("# Historique des campagnes de test", "Les échecs sont conservés comme les réussites.",
        "Date (UTC) | Objet | Résultat | Détail"),
    "reports/MODEL_COMPARISON_EN.md": ("# Comparaison des modèles en anglais", "Mêmes règles que pour le [français](MODEL_COMPARISON.md), avec un benchmark écrit en anglais. Les modèles entraînés sans anglais n'y figurent pas.",
        "Modèle | Exact, mots inédits | Exact, tournures inédites | Exact, réel analysé | Utile, réel analysé | Exact, réel scellé | Utile, réel scellé"),
    "reports/MODEL_COMPARISON.md": ("# Comparaison des modèles", "Même benchmark pour toutes les lignes. « Exact » : identique à la référence. « Utile » : aucun défaut détecté par le contrôle automatique et phrase réellement reformulée. « Copie » recopie la source : c'est le plancher à dépasser.",
        "Modèle | Exact, mots inédits | Exact, tournures inédites | Exact, réel analysé | Utile, réel analysé | Exact, réel scellé | Utile, réel scellé"),
}


def percent(x):
    return f"{100 * x:.1f} %".replace(".", ",")


def add_row(name, row):
    path = DOCS / name
    title, note, header = TABLES[name]
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(f"{title}\n\n{note}\n\n| {header} |\n|{'---|' * (header.count('|') + 1)}\n", encoding="utf-8")
    with path.open("a", encoding="utf-8") as f:
        f.write("| " + " | ".join(str(c).replace("|", "\\|").replace("\n", " ") for c in row) + " |\n")


def free_name(experiment):
    name, i = experiment, 2
    while (DOCS / "experiments" / f"EXPERIMENT_{name}.md").exists():
        name, i = f"{experiment}-r{i}", i + 1
    return name


def decision(results):
    """Seuils fixés avant la première expérience."""
    sealed = [results[k] for k in ("reel_scellee", "en_reel_scellee") if k in results]
    if all(s["useful"] >= 0.95 and s["exact"] >= 0.7 for s in sealed):
        return "conserver", "Les seuils sont atteints. Une relecture humaine reste obligatoire avant l'intégration."
    if all(s["exact"] < 0.1 for s in sealed) and results["mots_inedits"]["exact"] < 0.1:
        return "abandonner", "Le modèle n'apprend pas les transformations attendues."
    return "améliorer", "Seuils non atteints : au moins 95 % de réponses utiles et 70 % de réponses exactes sur la partie scellée, dans chaque langue."


def compare(m):
    rows, alerts = [], []
    for path in sorted((DOCS / "experiments" / "metrics").glob("*.json")):
        old = json.loads(path.read_text(encoding="utf-8"))
        if old["benchmark_sha256"] != m["benchmark_sha256"]:
            continue
        for key, label in shown(m["results"]).items():
            if key not in old["results"] or (key.startswith("en_") and old.get("benchmark_en_sha256") != m["benchmark_en_sha256"]):
                continue
            a, b = old["results"][key]["exact"], m["results"][key]["exact"]
            rows.append(f"| {old['name']} | {label} | {percent(a)} | {percent(b)} | {100 * (b - a):+.1f} |".replace(".", ","))
            if b < a - 0.03:
                alerts.append(f"{label} : recul par rapport à {old['name']}")
    return rows, alerts


def write(m, version, run):
    name, date = free_name(m["experiment"]), datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M")
    c, t, r = m["config"], m["training"], m["results"]
    seconds, (choice, why) = sum(s["seconds"] for s in t["sessions"]), decision(r)
    rows, alerts = compare(m)
    names = shown(r)
    lines = [f"# Expérience {name} : {c['title']}", "",
        "Rapport généré par `models/training/report.py` à partir des mesures de "
        f"[`metrics/{name}.json`](metrics/{name}.json). Les commentaires humains sont dans [l'analyse des erreurs](../reports/ERROR_ANALYSIS.md).", "",
        f"- **Date :** {date} UTC", f"- **Code :** `{version}`", f"- **Exécution :** {run}",
        f"- **Hypothèse :** {c['hypothesis']}", f"- **Changement :** {c['changes']}", f"- **Décision :** {choice}. {why}", "",
        "## Configuration", "", "| | |", "|---|---|",
        f"| Architecture | Transformer encodeur-décodeur avec copie, {c['model']['layers']} + {c['model']['layers']} couches, dimension {c['model']['dim']}, {c['model']['heads']} têtes |",
        f"| Paramètres | {t['parameters']:,} |".replace(",", " "), f"| Vocabulaire | {t['vocab']} mots |",
        *(f"| {k} | {v} |" for k, v in c["training"].items()), f"| Graine | {c['seed']} |",
        f"| Dataset | {m['dataset']['version']}, SHA-256 `{m['dataset']['train_sha256']}` |",
        *(f"| Exemples, {k} | {v} |" for k, v in m["dataset"]["sizes"].items()),
        f"| Machine | {m['machine']['cpus']} cœurs, GPU : {'oui' if m['machine']['gpu'] else 'non'}, {m['machine']['system']}, PyTorch {m['machine']['torch']} |",
        f"| Durée | {seconds / 60:.1f} min en {len(t['sessions'])} session(s) : ".replace(".", ",") + ", ".join(f"pas {s['from']} à {s['to']}" for s in t["sessions"]) + " |",
        f"| Meilleur checkpoint | pas {m['best_step']} |", f"| SHA-256 du modèle | `{m['model']['sha256']}` |",
        f"| Taille du fichier | {m['model']['bytes'] / 1e6:.1f} Mo, non quantifié |".replace(".", ","), "",
        "## Résultats", "", "| Jeu | Phrases | Exact | Sans défaut détecté | Utile | Utile, copie seule |", "|---|---|---|---|---|---|"]
    lines += [f"| {label} | {r[k]['examples']} | {percent(r[k]['exact'])} | {percent(r[k]['no_problem_detected'])} | {percent(r[k]['useful'])} | {percent(m['copy_baseline'][k]['useful'])} |" for k, label in names.items()]
    w = r["reel_scellee"]["words_per_sentence"]
    lines += ["", f"Longueur moyenne des phrases sur la partie scellée : {w['source']:.1f} mots avant, {w['output']:.1f} après.".replace(".", ",", 2), "",
        f"Temps par phrase sur un cœur de cette machine : {m['latency_ms_one_thread']['median']:.0f} ms (médiane), {m['latency_ms_one_thread']['max']:.0f} ms (maximum). Ce n'est pas une mesure Android.", "",
        "**Limites de ces mesures :** le contrôle automatique repère des mots ajoutés, oubliés, des nombres, des négations et certains rôles inversés. Il ne juge ni la grammaire ni le sens. **Aucune évaluation humaine n'a encore été faite.** Chaque partie réelle ne compte que quelques dizaines de phrases : un écart de quelques points n'est pas significatif.", "",
        "## Réponses exactes par phénomène", "", "| Phénomène | " + " | ".join(names.values()) + " |", "|---" * (len(names) + 1) + "|"]
    for f in sorted({f for k in names for f in r[k]["families"]}):
        cells = [r[k]["families"].get(f) for k in names]
        lines.append(f"| {f} | " + " | ".join(f"{x['exact']}/{x['examples']}" if x else "—" for x in cells) + " |")
    lines += ["", "## Défauts détectés", "", "| Jeu | Défauts | Différents de la référence sans défaut détecté |", "|---|---|---|"]
    lines += [f"| {label} | {', '.join(f'{p} : {n}' for p, n in r[k]['problems'].items()) or 'aucun'} | {r[k]['undetected_differences']} |" for k, label in names.items()]
    lines += ["", "## Phrases réelles, partie analysée", "", "Les sorties de la partie scellée ne sont pas publiées.", "", "| Consigne | Source | Sortie du modèle | Référence | Défauts |", "|---|---|---|---|---|"]
    lines += [f"| {d['instruction']} | {d['input']} | {'✅ ' if d['exact'] else ''}{d['output'].replace('|', ' ')} | {'identique' if d['exact'] else d['expected']} | {', '.join(d['problems']) or '—'} |" for k in ("reel_analyse", "en_reel_analyse") for d in m["samples"].get(k, [])]
    lines += ["", "## Courbe d'entraînement", "", "| Pas | Perte | Perte de validation | Exact en validation |", "|---|---|---|---|"]
    lines += [f"| {x['step']} | {x['loss']} | {x['validation_loss']} | {percent(x['validation_exact'])} |" for x in t["log"]]
    lines += ["", "## Comparaison avec les expériences précédentes", ""]
    lines += ["| Référence | Jeu | Avant | Maintenant | Écart (points) |", "|---|---|---|---|---|", *rows] if rows else ["Première expérience : aucune comparaison possible."]
    lines += ["", "**Régressions (plus de 3 points) :** " + ("; ".join(alerts) or "aucune.")]
    folder = DOCS / "experiments"
    (folder / "metrics").mkdir(parents=True, exist_ok=True)
    (folder / "metrics" / f"{name}.json").write_text(json.dumps({"name": name, "date": date, "code": version, "run": run, **m}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    (folder / f"EXPERIMENT_{name}.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
    e = lambda k, x: percent(r[k][x])
    link = f"[{name}](EXPERIMENT_{name}.md)"
    add_row("experiments/EXPERIMENTS_INDEX.md", [link, date, c["title"], f"{t['parameters']:,}".replace(",", " "), e("mots_inedits", "exact"), e("reel_scellee", "exact"), choice])
    add_row("reports/TRAINING_HISTORY.md", [name, date, len(t["sessions"]), t["steps"], f"{seconds / 60:.1f} min".replace(".", ","), f"{m['machine']['cpus']} cœurs, sans GPU" if not m["machine"]["gpu"] else "GPU", f"`{m['model']['sha256']}`"])
    add_row("reports/TEST_HISTORY.md", [date, f"Évaluation de l'expérience {name}", choice, f"[rapport](../experiments/EXPERIMENT_{name}.md), {run}"])
    for before, table in (("", "reports/MODEL_COMPARISON.md"), ("en_", "reports/MODEL_COMPARISON_EN.md")):
        if f"{before}mots_inedits" not in r:
            continue
        if not (DOCS / table).exists():
            b = m["copy_baseline"]
            add_row(table, ["Copie", *(percent(b[before + k][x]) for k, x in COLUMNS)])
        add_row(table, [f"[{name}](../experiments/EXPERIMENT_{name}.md)", *(e(before + k, x) for k, x in COLUMNS)])
    return name


COLUMNS = [("mots_inedits", "exact"), ("gabarits_inedits", "exact"), ("reel_analyse", "exact"), ("reel_analyse", "useful"), ("reel_scellee", "exact"), ("reel_scellee", "useful")]

if __name__ == "__main__":
    args = argparse.ArgumentParser()
    args.add_argument("--metrics")
    args.add_argument("--failed", help="consigne un échec au lieu d'un rapport")
    args.add_argument("--code", required=True)
    args.add_argument("--run", required=True)
    args = args.parse_args()
    if args.failed:
        add_row("reports/TEST_HISTORY.md", [datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M"), args.failed, "échec", f"code `{args.code}`, {args.run}"])
    else:
        print(write(json.loads(Path(args.metrics).read_text(encoding="utf-8")), args.code, args.run))
