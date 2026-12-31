"""Mesure un modèle sur des phrases jamais vues et écrit un fichier JSON. Rien n'est arrondi à la main ni complété."""
import argparse
import json
import os
import platform
import resource
import time
from collections import Counter

import torch

from common import ROOT, check, detokenize, language, prompt, read_jsonl, sentence_length, sha256
from model import Codec, Reformulator, generate
from train import data_folder


def load(experiment):
    state = torch.load(ROOT / "checkpoints" / experiment / "best.pt", weights_only=True)
    model = Reformulator(len(state["vocab"]), **state["config"]["model"])
    model.load_state_dict(state["model"])
    return model.eval(), Codec(state["vocab"]), state


def answers(model, codec, rows, batch=50):
    out = []
    for i in range(0, len(rows), batch):
        part = rows[i : i + batch]
        out += [detokenize(t, language(r)) for t, r in zip(generate(model, codec, [prompt(r) for r in part], 120), part)]
    return out


def score(rows, outputs):
    details = []
    for r, o in zip(rows, outputs):
        references = r.get("references") or [r["output"]]
        problems, exact = check(r["input"], o, r["instruction"], language(r)), o in references
        keep = r["input"] in references  # la phrase est déjà simple
        details.append({"input": r["input"], "instruction": r["instruction"], "output": o, "expected": references[0],
                        "family": r.get("phenomenon") or r["family"], "exact": exact, "problems": problems,
                        "useful": not problems and (keep or o != r["input"])})
    n = len(details)
    families = {}
    for d in details:
        f = families.setdefault(d["family"], [0, 0])
        f[0] += d["exact"]
        f[1] += 1
    return {
        "examples": n,
        "exact": sum(d["exact"] for d in details) / n,
        "no_problem_detected": sum(not d["problems"] for d in details) / n,
        "useful": sum(d["useful"] for d in details) / n,
        "undetected_differences": sum(not d["problems"] and not d["exact"] for d in details),
        "problems": dict(Counter(p for d in details for p in d["problems"]).most_common()),
        "words_per_sentence": {"source": sum(sentence_length(d["input"]) for d in details) / n,
                               "output": sum(sentence_length(d["output"]) for d in details) / n},
        "families": {k: {"exact": v[0], "examples": v[1]} for k, v in sorted(families.items())},
    }, details


def main():
    args = argparse.ArgumentParser()
    args.add_argument("experiment")
    args.add_argument("--output", required=True)
    args = args.parse_args()
    torch.set_num_threads(os.cpu_count())
    model, codec, state = load(args.experiment)
    data = data_folder(state["config"])
    paths = {"fr": ROOT / "benchmarks" / "fr_reformulation_v1.jsonl", "en": ROOT / "benchmarks" / "en_reformulation_v1.jsonl"}
    sets, bench = {}, []
    for code, before, name in (("fr", "", "test_"), ("en", "en_", "test_en_")):
        if not (data / f"{name}mots_inedits.jsonl").exists():
            continue  # modèle entraîné sans cette langue
        real = read_jsonl(paths[code])
        bench += real
        sets |= {f"{before}{kind}_inedits": read_jsonl(data / f"{name}{kind}_inedits.jsonl") for kind in ("mots", "gabarits")}
        sets |= {f"{before}reel_{part}": [r for r in real if r["part"] == part] for part in ("analyse", "scellee")}
    results, baseline, samples = {}, {}, {}
    for name, rows in sets.items():
        results[name], details = score(rows, answers(model, codec, rows))
        baseline[name] = score(rows, [r["input"] for r in rows])[0]
        if name.endswith("reel_scellee"):
            continue  # les sorties de cette partie ne sont pas publiées, pour qu'elle reste une mesure honnête
        wrong = [d for d in details if not d["exact"]]
        samples[name] = details if name.endswith("reel_analyse") else {"réussites": [d for d in details if d["exact"]][:5], "erreurs": wrong[:20]}
    torch.set_num_threads(1)
    times = []
    for r in bench:
        t = time.perf_counter()
        answers(model, codec, [r])
        times.append((time.perf_counter() - t) * 1000)
    folder = ROOT / "checkpoints" / args.experiment
    report = {
        "experiment": args.experiment,
        "config": state["config"],
        "best_step": state["step"],
        "dataset": {"version": data.name, "train_sha256": state["dataset"], "sizes": {p.stem: len(read_jsonl(p)) for p in sorted(data.glob("*.jsonl"))}},
        "benchmark_sha256": sha256(paths["fr"]),
        "benchmark_en_sha256": sha256(paths["en"]),
        "training": json.loads((folder / "training.json").read_text(encoding="utf-8")),
        "model": {"sha256": sha256(folder / "best.pt"), "bytes": (folder / "best.pt").stat().st_size},
        "latency_ms_one_thread": {"median": sorted(times)[len(times) // 2], "max": max(times)},
        "peak_memory_mb": resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / 1024,
        "machine": {"cpus": os.cpu_count(), "system": platform.platform(), "python": platform.python_version(), "torch": torch.__version__, "gpu": torch.cuda.is_available()},
        "results": results,
        "copy_baseline": baseline,
        "samples": samples,
    }
    with open(args.output, "w", encoding="utf-8") as f:
        json.dump(report, f, ensure_ascii=False, indent=1)
    print(json.dumps({k: [round(v["exact"], 3), round(v["useful"], 3)] for k, v in results.items()}))


if __name__ == "__main__":
    main()
