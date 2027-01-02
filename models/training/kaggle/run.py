"""One free Kaggle session of DivNova. The owner of the account starts it; no key is needed.

    MODE=check   about one hour: GPU, corpus rebuilt, open model marked on a sample.
                 Nothing is trained. The result to read is rapport.md.
    MODE=try     about one hour and a half: 30 steps, thrown away, on one card to know the real
                 cost, while the other card marks the open model. Nothing is kept of the training.
    MODE=compare about two hours: several open models answer the same questions.
    MODE=train   up to 10 hours: goes on from the last checkpoint found, then marks.
                 Refused unless ALLOW_TRAINING=yes, which only the owner of the account sets.

Everything worth keeping is written in /kaggle/working as it is made. To go on later, add
the output of the earlier version of the notebook as an input: it is found by itself.
"""

import json
import os
import pathlib
import shutil
import subprocess
import sys
import time

EXPERIMENT = os.environ.get("EXPERIMENT", "lora-001")
MODE = os.environ.get("MODE", "check")
BRANCH = "phase-1/foundations"
HOURS = float(os.environ.get("HOURS", "10"))  # a session is cut at 12 hours and may then lose its output

if MODE not in ("check", "try", "compare", "train"):
    raise SystemExit(f"MODE inconnu / unknown MODE: {MODE}")
if MODE in ("train", "try") and os.environ.get("ALLOW_TRAINING") != "yes":
    raise SystemExit("Entraînement refusé : lisez d'abord rapport.md, puis mettez ALLOW_TRAINING = True. / Training refused: read rapport.md first, then set ALLOW_TRAINING = True.")

began = time.time()
spent = lambda: (time.time() - began) / 3600
work = pathlib.Path(os.environ.get("KAGGLE_WORK", "/kaggle/working"))
inputs = pathlib.Path(os.environ.get("KAGGLE_INPUT", "/kaggle/input"))
repo = pathlib.Path(os.environ.get("KAGGLE_REPO", "/tmp/DivNova"))


def run(*command, **options):
    print("$", *command, flush=True)
    subprocess.run(list(map(str, command)), check=True, **options)


gpus = subprocess.run(["nvidia-smi", "--query-gpu=name,memory.total", "--format=csv,noheader"], capture_output=True, text=True).stdout.split("\n")[:-1] if shutil.which("nvidia-smi") else []
session = {"mode": MODE, "experiment": EXPERIMENT, "gpus": gpus, "cpus": os.cpu_count(), "free_disk_gb": round(shutil.disk_usage(work).free / 1e9, 1)}
print(json.dumps(session, indent=1), flush=True)
if not gpus and "NO_GPU_NEEDED" not in os.environ:
    raise SystemExit("Aucun GPU : Settings > Accelerator > GPU T4 x2, puis relancer. / No GPU: choose GPU T4 x2, then run again.")

if not repo.exists():
    run("git", "clone", "-q", "--depth", "1", "-b", BRANCH, "https://github.com/divinio28/DivNova", repo)
session["commit"] = subprocess.run(["git", "-C", repo, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
if "NO_INSTALL" not in os.environ:
    run(sys.executable, "-m", "pip", "install", "-q", "transformers==5.27.1", "peft==0.22.0")
if not shutil.which("cargo"):
    run("sh", "-c", "curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal")
    os.environ["PATH"] = f"{pathlib.Path.home()}/.cargo/bin:{os.environ['PATH']}"

# One T4 is enough for this model; the second would stay idle either way.
os.environ.setdefault("CUDA_VISIBLE_DEVICES", "0")
os.environ["DIVNOVA_RUNS"] = str(work)
place = work / EXPERIMENT


def steps(folder):
    try:
        return json.loads((folder / "training.json").read_text())["step"]
    except (OSError, ValueError, KeyError):
        return 0


earlier = sorted({f.parent for name in ("state.pt", "marks_base.json") for f in inputs.glob(f"**/{EXPERIMENT}/{name}")}, key=steps)
if earlier and not place.exists():
    shutil.copytree(earlier[-1], place)
    print("reprise / goes on from", earlier[-1], "step", steps(place), flush=True)

corpus, training = repo / "models/corpus", repo / "models/training"
if not (repo / "models/datasets/generated/v4/train.jsonl").exists():
    run(sys.executable, "corpus.py", "fetch", cwd=corpus)
    run(sys.executable, "corpus.py", "check", cwd=corpus)


def save():
    session["hours"] = round(spent(), 2)
    place.mkdir(parents=True, exist_ok=True)
    log = place / "sessions.json"
    done = json.loads(log.read_text()) if log.exists() else []
    log.write_text(json.dumps([*done, session], indent=1))


def finetune(*words, card, log, **more):
    """One command on one card, in parallel with others; what it says goes to the log as well."""
    out = open(work / log, "a", encoding="utf-8")
    return subprocess.Popen([sys.executable, "-u", "finetune.py", *map(str, words)], cwd=training, stdout=out, stderr=subprocess.STDOUT,
                            env={**os.environ, "CUDA_VISIBLE_DEVICES": str(card), "TOKENIZERS_PARALLELISM": "false", **more})


def speed(number):
    """Seconds of a step, without the time to load."""
    shutil.rmtree("/tmp/divnova-try", ignore_errors=True)
    done = finetune("train", EXPERIMENT, "--stop-after", os.environ.get("SPEED_STEPS", "30"), card=0, log=f"speed_{number}.log", DIVNOVA_RUNS="/tmp/divnova-try", DIVNOVA_DTYPE=number).wait()
    print((work / f"speed_{number}.log").read_text(encoding="utf-8")[-3000:], flush=True)
    found = pathlib.Path(f"/tmp/divnova-try/{EXPERIMENT}/training.json")
    if done or not found.exists():
        return {"exit": done}
    told = json.loads(found.read_text())
    step = told["training_seconds"] / told["step"]
    return {"exit": 0, "steps": told["step"], "skipped": told["skipped"], "seconds_per_step": round(step, 2), "peak_memory_gb": told.get("peak_memory_gb"),
            "hours_for_all_steps": round(step * told["config"]["steps"] / 3600, 2), "history": told["history"]}


def report(place=place):
    """What the open model can already do, in both languages, with answers to read."""
    marks = json.loads((place / "marks_base.json").read_text(encoding="utf-8"))
    answers = {}
    for line in (place / "answers_base.jsonl").read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        answers.setdefault(row["group"], []).append(row)
    out = [
        "# Contrôle avant entraînement · Check before any training",
        "",
        f"Commit `{session['commit'][:7]}`, {', '.join(gpus) or 'processeur / processor'}. "
        "Modèle ouvert seul, rien n'est entraîné. Open model alone, nothing is trained.",
        "",
        "| Source, tâche, langue · Source, task, language | Justes / posées · Right / asked | À lire · To read | Secondes · Seconds |",
        "|---|---|---|---|",
    ]
    out += [f"| {k} | {m['right']} / {m['asked'] - m['to read by hand']} | {m['to read by hand']} | {m['seconds']} |" for k, m in sorted(marks.items())]
    for key, rows in sorted(answers.items()):
        out += ["", f"## {key}"]
        # One right answer and one wrong, when there are both.
        chosen = [next((r for r in rows if r["right"] is w), None) for w in (True, False, None)]
        for row in [r for r in chosen if r][:2]:
            told = {True: "juste · right", False: "faux · wrong", None: "à lire · to read"}[row["right"]]
            out += ["", f"**{told}**", "", "```text", row["request"].replace("```", "'''")[:700], "", "→ " + row["answer"].replace("```", "'''")[:700], "```"]
    (place / "rapport.md").write_text("\n".join(out) + "\n", encoding="utf-8")
    print("\n".join(out[:6 + len(marks)]), flush=True)


try:
    if MODE == "compare":
        for name in os.environ["CANDIDATES"].split():
            # A model that cannot be loaded is written down, and the next one goes on.
            done = subprocess.run([sys.executable, "finetune.py", "assess", name, "--base", "--limit", os.environ.get("LIMIT", "40"), "--hours", "1.5"], cwd=training)
            session.setdefault("candidates", {})[name] = {"exit": done.returncode, "hours": round(spent(), 2)}
            if (work / name / "answers_base.jsonl").exists():
                report(work / name)
            shutil.rmtree(pathlib.Path.home() / ".cache/huggingface", ignore_errors=True)
    elif MODE == "try":
        # Once in the cache, the model is not fetched twice at the same time.
        config = json.loads((training / f"configs/{EXPERIMENT}.json").read_text())
        fetched = time.time()
        if not config["model"].startswith("random"):
            run(sys.executable, "-c", f"from huggingface_hub import snapshot_download as s; print(s({config['model']!r}, allow_patterns=['*.json', '*.safetensors', '*.jinja', '*.model']))")
        session["model_download_minutes"] = round((time.time() - fetched) / 60, 1)
        base = finetune("assess", EXPERIMENT, "--base", "--limit", os.environ.get("LIMIT", "40"), "--hours", "2", card=1, log="base.log", DIVNOVA_DTYPE="bfloat16")
        session["speed"] = {"float16": speed("float16")}
        save()
        first = session["speed"]["float16"]
        # bfloat16 is slower on this card: tried only if float16 overflows or learns nothing.
        losses = [h["validation"] for h in first.get("history", [])]
        full = "OutOfMemoryError" in (work / "speed_float16.log").read_text(encoding="utf-8")
        if not full and (first["exit"] or first["skipped"] > 3 or not all(0 < v < 20 for v in losses) or losses[-1] >= losses[0]):
            session["speed"]["bfloat16"] = speed("bfloat16")
        print(json.dumps(session, indent=1), flush=True)
        session["base_exit"] = base.wait()
        print((work / "base.log").read_text(encoding="utf-8")[-6000:], flush=True)
        if (place / "answers_base.jsonl").exists():
            report()
        # A failed trial must not look like a finished one.
        if session["base_exit"] or all(tried["exit"] for tried in session["speed"].values()):
            raise SystemExit("essai échoué / the trial failed")
    elif MODE == "check":
        run(sys.executable, "finetune.py", "assess", EXPERIMENT, "--base", "--limit", os.environ.get("LIMIT", "50"), "--hours", "2", cwd=training)
        report()
        # Only when asked: a few steps, thrown away, to know how long a training would take.
        if int(os.environ.get("SPEED_STEPS", "0")):
            run(sys.executable, "finetune.py", "train", EXPERIMENT, "--stop-after", os.environ["SPEED_STEPS"], cwd=training,
                env={**os.environ, "DIVNOVA_RUNS": "/tmp/divnova-try"})
            tried = json.loads(pathlib.Path(f"/tmp/divnova-try/{EXPERIMENT}/training.json").read_text())
            session["seconds_per_step"] = round(tried["seconds"] / tried["step"], 2)
            session["hours_for_all_steps"] = round(tried["seconds"] / tried["step"] * tried["config"]["steps"] / 3600, 1)
    else:
        run(sys.executable, "finetune.py", "assess", EXPERIMENT, "--base", "--hours", HOURS / 3, cwd=training)
        run(sys.executable, "finetune.py", "train", EXPERIMENT, "--hours", max(0.1, HOURS - spent() - 1.5), cwd=training)
        if steps(place) >= json.loads((training / f"configs/{EXPERIMENT}.json").read_text())["steps"]:
            run(sys.executable, "finetune.py", "assess", EXPERIMENT, "--hours", max(0.1, HOURS - spent()), cwd=training)
finally:
    save()
print(json.dumps(session, indent=1))
