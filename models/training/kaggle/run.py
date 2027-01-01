"""One free Kaggle session of DivNova. The owner of the account starts it; no key is needed.

    MODE=check   about one hour: GPU, speed, corpus rebuilt, open model marked on a sample
    MODE=train   up to 10 hours: goes on from the last checkpoint found, then marks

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
if not (repo / "models/datasets/generated/v3/train.jsonl").exists():
    run(sys.executable, "corpus.py", "fetch", cwd=corpus)
    run(sys.executable, "corpus.py", "check", cwd=corpus)


def save():
    session["hours"] = round(spent(), 2)
    place.mkdir(parents=True, exist_ok=True)
    log = place / "sessions.json"
    done = json.loads(log.read_text()) if log.exists() else []
    log.write_text(json.dumps([*done, session], indent=1))


try:
    if MODE == "check":
        run(sys.executable, "finetune.py", "assess", EXPERIMENT, "--base", "--limit", os.environ.get("LIMIT", "50"), "--hours", "2", cwd=training)
        # A few real steps, apart: speed and memory are measured, nothing is kept from them.
        run(sys.executable, "finetune.py", "train", EXPERIMENT, "--stop-after", os.environ.get("TRY_STEPS", "30"), cwd=training,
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
