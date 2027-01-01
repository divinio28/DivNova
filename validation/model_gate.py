#!/usr/bin/env python3
"""Decides whether a language model may enter DivNova. It can only refuse or allow: nothing is installed.

    python3 validation/model_gate.py docs/experiments/metrics/003.json …

It reads the measurements written by models/training/evaluate.py. A missing measurement
refuses the model. French and English are judged apart: one never makes up for the other.
The reference is deterministic: showing the sentence of the course unchanged, which is
always faithful. A model that is not clearly better has no reason to be there.
"""
import json
import sys

# Sentences from real courses, never seen in training. 200 in each language: with fewer,
# chance alone moves the results by several points.
LEAST_EXAMPLES = 200
RULES = [
    ("fidélité : aucune atteinte détectée", lambda r, c: r["no_problem_detected"], 0.99, "au moins"),
    ("réponses utiles", lambda r, c: r["useful"], 0.90, "au moins"),
    ("gain sur la phrase d'origine", lambda r, c: r["useful"] - c["useful"], 0.50, "au moins"),
    ("écarts non détectés, à relire à la main", lambda r, c: r["undetected_differences"] / r["examples"], 0.10, "au plus"),
]
PHONE = [("taille en Mo", lambda m: m["model"]["bytes"] / 1e6, 150), ("mémoire en Mo", lambda m: m["peak_memory_mb"], 400),
         ("temps d'une phrase en ms, un cœur", lambda m: m["latency_ms_one_thread"]["median"], 1500)]


def judge(m):
    reasons = []
    for language, before in (("français", ""), ("anglais", "en_")):
        sets = [(m["results"].get(f"{before}{part}"), m["copy_baseline"].get(f"{before}{part}")) for part in ("reel_analyse", "reel_scellee")]
        if any(r is None or c is None for r, c in sets):
            reasons.append(f"{language} : non mesuré")
            continue
        total = sum(r["examples"] for r, _ in sets)
        if total < LEAST_EXAMPLES:
            reasons.append(f"{language} : {total} phrases réelles seulement, il en faut {LEAST_EXAMPLES}")
        for name, value, limit, side in RULES:
            # Both parts count, the sealed one included.
            v = sum(value(r, c) * r["examples"] for r, c in sets) / total
            if v < limit if side == "au moins" else v > limit:
                reasons.append(f"{language} : {name} {v:.2f}, il faut {side} {limit}")
    for name, value, limit in PHONE:
        try:
            v = value(m)
        except KeyError:
            reasons.append(f"{name} : non mesuré")
            continue
        if v > limit:
            reasons.append(f"{name} {v:.0f}, au plus {limit}")
    if m.get("phone") is None:
        reasons.append("aucune mesure sur un vrai téléphone")
    return reasons


def main():
    for path in sys.argv[1:]:
        reasons = judge(json.load(open(path, encoding="utf-8")))
        print(f"{path} : {'REFUSÉ' if reasons else 'ADMIS'}", *reasons, sep="\n  - ")


if __name__ == "__main__":
    main()
