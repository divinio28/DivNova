"""One free Kaggle session: rebuild the corpus, go on with the training, mark the model.

Nothing starts by itself: the owner of the account launches it. No key is needed here.
The files left in /kaggle/working are the output; the next session finds them through
"kernel_sources" and goes on from the last checkpoint.
"""

import json
import pathlib
import shutil
import subprocess
import sys
import time

EXPERIMENT = "lora-001"
BRANCH = "phase-1/foundations"
HOURS = 10.0  # a session stops at 12 hours: time is left to mark and to save

began = time.time()
work = pathlib.Path("/kaggle/working")
repo = pathlib.Path("/kaggle/tmp/DivNova")
run = lambda *a, **k: subprocess.run(list(map(str, a)), check=True, **k)

print(subprocess.run(["nvidia-smi", "-L"], capture_output=True, text=True).stdout or "no GPU")
repo.parent.mkdir(parents=True, exist_ok=True)
run("git", "clone", "-q", "--depth", "1", "-b", BRANCH, "https://github.com/divinio28/DivNova", repo)
run(sys.executable, "-m", "pip", "install", "-q", "transformers==5.27.1", "peft==0.22.0")
if not shutil.which("cargo"):
    run("sh", "-c", "curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal")
    import os
    os.environ["PATH"] = f"{pathlib.Path.home()}/.cargo/bin:{os.environ['PATH']}"
corpus = repo / "models/corpus"
run(sys.executable, "corpus.py", "fetch", cwd=corpus)
run(sys.executable, "corpus.py", "check", cwd=corpus)

place = repo / "models/checkpoints" / EXPERIMENT
for old in pathlib.Path("/kaggle/input").glob(f"**/{EXPERIMENT}/state.pt"):
    shutil.copytree(old.parent, place, dirs_exist_ok=True)
    print("checkpoint of an earlier session:", old.parent)
training = repo / "models/training"
# The bar to pass is measured first, once.
if not (place / "marks_base.json").exists():
    run(sys.executable, "finetune.py", "assess", EXPERIMENT, "--base", cwd=training)
    shutil.copytree(place, work / EXPERIMENT, dirs_exist_ok=True)
left = HOURS - (time.time() - began) / 3600
run(sys.executable, "finetune.py", "train", EXPERIMENT, "--hours", f"{left:.2f}", cwd=training)
shutil.copytree(place, work / EXPERIMENT, dirs_exist_ok=True)
done = json.loads((place / "training.json").read_text())
print("steps:", done["step"], "GPU hours of this session:", round((time.time() - began) / 3600, 2))
if done["step"] >= done["config"]["steps"]:
    run(sys.executable, "finetune.py", "assess", EXPERIMENT, cwd=training)
    shutil.copytree(place, work / EXPERIMENT, dirs_exist_ok=True)
