#!/usr/bin/env python3
"""The same questions for every version of every model, and a model in the form a phone would run.

    python bench.py MODEL.gguf OUT_FOLDER [--server llama-server] [--limit 40] [--final] [--hours 5]

Writes answers.jsonl (read by improve.py) and marks.json, with the speed and the memory of this
machine. They are not those of a phone. Standard library only.
"""

import argparse
import collections
import hashlib
import json
import pathlib
import subprocess
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor

from tasks import mark, tasks

DATA = pathlib.Path(__file__).resolve().parent.parent / "datasets" / "generated" / "v4"
LONGEST_ANSWER = 450


def sealed(row):
    """Half of the public tests waits for a version that deserves it. Courses are all for diagnosis."""
    return row["source"] != "course" and int(hashlib.sha256(f"final {row['id']}".encode()).hexdigest()[:8], 16) % 2 == 0


def questions(rows, limit, final=False):
    """{group: [(task, row, request)]}, always the same ones, the shortest together."""
    groups = collections.defaultdict(list)
    for row in rows:
        if sealed(row) != final:
            continue
        for task, request, _ in tasks(row):
            unseen = " unseen" if row["extra"].get("unseen") else ""
            groups[f"{row['source']} {task} {row['lang']}{unseen}"].append((task, row, request))
    for key, asked in groups.items():
        chosen = sorted(asked, key=lambda g: hashlib.sha256(g[1]["id"].encode()).digest())[:limit]
        groups[key] = sorted(chosen, key=lambda g: len(g[2]))
    return groups


def line(key, task, row, request, answer, right):
    return json.dumps({"group": key, "id": row["id"], "task": task, "subject": row["subject"], "level": row["level"], "lang": row["lang"],
                       "request": request, "answer": answer, "right": right}, ensure_ascii=False) + "\n"


def main():
    a = argparse.ArgumentParser()
    a.add_argument("model")
    a.add_argument("out")
    a.add_argument("--server", default="llama-server")
    a.add_argument("--limit", type=int, default=40)
    a.add_argument("--hours", type=float, default=5)
    a.add_argument("--final", action="store_true")
    o = a.parse_args()
    began, out = time.time(), pathlib.Path(o.out)
    out.mkdir(parents=True, exist_ok=True)
    url = "http://127.0.0.1:8091"
    log = open(out / "server.log", "w", encoding="utf-8")
    server = subprocess.Popen([o.server, "-m", o.model, "--port", "8091", "-c", "4096", "-np", "2", "--jinja", "--reasoning-budget", "0", "--cache-ram", "0", "--seed", "1"], stdout=log, stderr=log)
    speeds, marks = [], {}
    try:
        for _ in range(300):
            try:
                if urllib.request.urlopen(f"{url}/health", timeout=5).status == 200:
                    break
            except OSError:
                if server.poll() is not None:
                    raise SystemExit(f"the server stopped, see {log.name}")
            time.sleep(1)

        def ask(request):
            body = {"messages": [{"role": "user", "content": request}], "temperature": 0, "max_tokens": LONGEST_ANSWER,
                    "chat_template_kwargs": {"enable_thinking": False}}
            sent = urllib.request.Request(f"{url}/v1/chat/completions", json.dumps(body).encode(), {"Content-Type": "application/json"})
            back = json.load(urllib.request.urlopen(sent, timeout=1200))
            speeds.append((back.get("timings", {}).get("predicted_n", 0), back.get("timings", {}).get("predicted_ms", 0)))
            return back["choices"][0]["message"].get("content") or ""

        with open(DATA / "test.jsonl", encoding="utf-8") as f:
            groups = questions(map(json.loads, f), o.limit, o.final)
        # What matters most first, in case time runs out.
        for key in sorted(groups, key=lambda k: (not k.startswith("course"), "exercise" not in k, k)):
            if time.time() - began > o.hours * 3600:
                marks[key] = "not asked: no time left"
                continue
            started = time.time()
            with ThreadPoolExecutor(2) as two:
                answers = list(two.map(ask, [g[2] for g in groups[key]]))
            told = [mark(task, row, answer) for (task, row, _), answer in zip(groups[key], answers)]
            with open(out / "answers.jsonl", "a", encoding="utf-8") as f:
                f.writelines(line(key, *g, answer, t) for g, answer, t in zip(groups[key], answers, told))
            marks[key] = {"asked": len(told), "right": told.count(True), "surely wrong": told.count(False), "to read": told.count(None), "seconds": round(time.time() - started)}
            print(key, marks[key], flush=True)
        status = pathlib.Path(f"/proc/{server.pid}/status").read_text()
        peak = next(int(l.split()[1]) // 1024 for l in status.splitlines() if l.startswith("VmHWM"))
    finally:
        server.terminate()
    tokens, spent = sum(n for n, _ in speeds), sum(t for _, t in speeds) / 1000
    with open(o.model, "rb") as f:
        sha = hashlib.file_digest(f, "sha256").hexdigest()
    (out / "marks.json").write_text(json.dumps({
        "model": pathlib.Path(o.model).name, "sha256": sha, "bytes": pathlib.Path(o.model).stat().st_size, "limit": o.limit, "final": o.final,
        "this machine, not a phone": {"peak_memory_mb": peak, "tokens_per_second_each_of_two": round(tokens / spent, 1) if spent else None, "hours": round((time.time() - began) / 3600, 2)},
        "marks": marks}, indent=1, ensure_ascii=False), encoding="utf-8")


if __name__ == "__main__":
    main()
