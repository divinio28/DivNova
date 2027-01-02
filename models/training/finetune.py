#!/usr/bin/env python3
"""Adapts an open model to DivNova's tasks with LoRA.

    python finetune.py train  lora-001 [--stop-after N] [--hours 11]
    python finetune.py assess lora-001 [--base] [--limit 200]

Stops cleanly before the end of a free session and goes on from the last checkpoint:
weights of the adapter, optimiser, step and order of the examples are all kept.
"""

import argparse
import collections
import hashlib
import json
import os
import pathlib
import random
import time

import torch

from tasks import mark, tasks

HERE = pathlib.Path(__file__).resolve().parent
DATA = HERE.parent / "datasets" / "generated" / "v4"
RUNS = pathlib.Path(os.environ.get("DIVNOVA_RUNS", HERE.parent / "checkpoints"))


def read(split):
    with open(DATA / f"{split}.jsonl", encoding="utf-8") as f:
        return [json.loads(line) for line in f]


def load(config, adapter=None):
    """The open model in its frozen version, or a tiny random one to try the chain."""
    from peft import LoraConfig, PeftModel, get_peft_model
    from transformers import AutoModelForCausalLM, AutoTokenizer, ByT5Tokenizer
    torch.manual_seed(config["seed"])
    if config["model"] == "random":
        from transformers import Qwen3Config, Qwen3ForCausalLM
        words = ByT5Tokenizer()
        model = Qwen3ForCausalLM(Qwen3Config(
            vocab_size=len(words), hidden_size=64, intermediate_size=128, num_hidden_layers=2, num_attention_heads=4,
            num_key_value_heads=2, head_dim=16, max_position_embeddings=4096,
        ))
    else:
        words = AutoTokenizer.from_pretrained(config["model"], revision=config["revision"])
        # T4 cards have no fast bfloat16: float16 with a scaler in `train`.
        model = AutoModelForCausalLM.from_pretrained(config["model"], revision=config["revision"], dtype=torch.float16)
    device = "cuda" if torch.cuda.is_available() else "cpu"
    model = model.to(device)
    if adapter:
        model = PeftModel.from_pretrained(model, adapter, is_trainable=True)
    elif config.get("lora"):
        model = get_peft_model(model, LoraConfig(task_type="CAUSAL_LM", **config["lora"]))
    for p in model.parameters():
        if p.requires_grad:
            p.data = p.data.float()
    return words, model, device


def encode(words, request, answer, longest):
    """Ids, and labels that count the answer only."""
    if getattr(words, "chat_template", None):
        start = words.apply_chat_template([{"role": "user", "content": request}], tokenize=False, add_generation_prompt=True, enable_thinking=False)
    else:
        start = f"{request}\n\n"
    first = words(start, add_special_tokens=False)["input_ids"]
    if answer is None:
        return first
    last = words(answer, add_special_tokens=False)["input_ids"] + [words.eos_token_id]
    if len(first) + len(last) > longest:
        return None
    return first + last, [-100] * len(first) + last


def examples(config, words, split):
    """Balanced by source, so that the largest source does not decide alone."""
    groups = collections.defaultdict(list)
    for row in read(split):
        if row["source"] in config.get("without", []):
            continue
        for task, request, answer in tasks(row):
            if (both := encode(words, request, answer, config["longest"])) is not None:
                groups[(row["source"], task, row["lang"])].append(both)
    pick = random.Random(config["seed"])
    chosen = []
    for key in sorted(groups):
        rows = groups[key]
        pick.shuffle(rows)
        chosen += rows[:config["most_per_group"]]
    pick.shuffle(chosen)
    return chosen, {" ".join(k): min(len(v), config["most_per_group"]) for k, v in sorted(groups.items())}


def batch(rows, pad, device):
    longest = max(len(i) for i, _ in rows)
    ids = torch.tensor([i + [pad] * (longest - len(i)) for i, _ in rows], device=device)
    labels = torch.tensor([l + [-100] * (longest - len(l)) for _, l in rows], device=device)
    seen = torch.tensor([[1] * len(i) + [0] * (longest - len(i)) for i, _ in rows], device=device)
    return {"input_ids": ids, "labels": labels, "attention_mask": seen}


def train(name, config, stop_after=None, hours=11.0):
    began, place = time.time(), RUNS / name
    state_file = place / "state.pt"
    words, model, device = load(config, place / "adapter" if state_file.exists() else None)
    rows, counts = examples(config, words, "train")
    held, _ = examples({**config, "most_per_group": 40}, words, "validation")
    weights = [p for p in model.parameters() if p.requires_grad]
    optimiser = torch.optim.AdamW(weights, lr=config["rate"], weight_decay=0.01)
    scaler = torch.amp.GradScaler(device, enabled=device == "cuda")
    state = {"step": 0, "seconds": 0.0, "history": [], "version": getattr(model.config, "_commit_hash", None)}
    if state_file.exists():
        saved = torch.load(state_file, map_location=device, weights_only=True)
        optimiser.load_state_dict(saved["optimiser"])
        scaler.load_state_dict(saved["scaler"])
        state = saved["state"]
        print("goes on from step", state["step"])
    size, total, before = config["batch"], config["steps"], state["seconds"]

    def save():
        state["seconds"] = before + time.time() - began
        place.mkdir(parents=True, exist_ok=True)
        model.save_pretrained(place / "adapter")
        torch.save({"optimiser": optimiser.state_dict(), "scaler": scaler.state_dict(), "state": state}, place / "state.new")
        (place / "state.new").replace(state_file)
        (place / "training.json").write_text(json.dumps({"config": config, "examples": counts, **state}, indent=1), encoding="utf-8")

    def validation():
        model.eval()
        losses = []
        with torch.no_grad(), torch.autocast(device, torch.float16, enabled=device == "cuda"):
            for i in range(0, len(held), size):
                losses.append(model(**batch(held[i:i + size], 0, device)).loss.item())
        model.train()
        return sum(losses) / max(len(losses), 1)

    model.train()
    end = min(total, stop_after or total)
    while state["step"] < end and time.time() - began < hours * 3600:
        step = state["step"]
        # Dropout and order depend on the step alone, so a resumed run is the same run.
        torch.manual_seed(config["seed"] * 1_000_003 + step)
        at = [(step * size + k) % len(rows) for k in range(size)]
        with torch.autocast(device, torch.float16, enabled=device == "cuda"):
            loss = model(**batch([rows[i] for i in at], 0, device)).loss
        scaler.scale(loss).backward()
        scaler.unscale_(optimiser)
        torch.nn.utils.clip_grad_norm_(weights, 1.0)
        warm = min(1.0, (step + 1) / max(1, total // 20))
        for group in optimiser.param_groups:
            group["lr"] = config["rate"] * warm * max(0.1, 1 - step / total)
        scaler.step(optimiser)
        scaler.update()
        optimiser.zero_grad(set_to_none=True)
        state["step"] += 1
        if state["step"] % config["check_every"] == 0 or state["step"] == end:
            state["history"].append({"step": state["step"], "train": loss.item(), "validation": validation()})
            print(state["history"][-1], flush=True)
            save()
    save()
    return state


def generate(words, model, device, requests, most):
    """Answers to several requests at once; the padding goes on the left."""
    rows = [encode(words, r, None, 0) for r in requests]
    longest = max(map(len, rows))
    ids = torch.tensor([[0] * (longest - len(r)) + r for r in rows], device=device)
    seen = torch.tensor([[0] * (longest - len(r)) + [1] * len(r) for r in rows], device=device)
    with torch.no_grad(), torch.autocast(device, torch.float16, enabled=device == "cuda"):
        out = model.generate(input_ids=ids, attention_mask=seen, max_new_tokens=most, do_sample=False, eos_token_id=words.eos_token_id, pad_token_id=0)
    return [words.decode(o[longest:], skip_special_tokens=True) for o in out]


def sealed(row):
    """Half of the public tests waits for a version that deserves it. Courses are all for diagnosis."""
    return row["source"] != "course" and int(hashlib.sha256(f"final {row['id']}".encode()).hexdigest()[:8], 16) % 2 == 0


def assess(name, config, base=False, limit=200, hours=11.0, final=False):
    """Marks on the test, for each source, task and language. The open model alone is the bar to pass.

    A group that is done is saved at once: an interrupted assessment goes on from there."""
    began, which = time.time(), ("base" if base else "adapted") + ("_final" if final else "")
    place = RUNS / name
    place.mkdir(parents=True, exist_ok=True)
    marks_file, answers_file = place / f"marks_{which}.json", place / f"answers_{which}.jsonl"
    result = json.loads(marks_file.read_text(encoding="utf-8")) if marks_file.exists() else {}
    words, model, device = load({**config, "lora": None} if base else config, None if base else place / "adapter")
    model.eval()
    groups = collections.defaultdict(list)
    for row in read("test"):
        if sealed(row) != final:
            continue
        for task, request, _ in tasks(row):
            unseen = " unseen" if row["extra"].get("unseen") else ""
            groups[f"{row['source']} {task} {row['lang']}{unseen}"].append((task, row, request))
    for key in sorted(groups):
        if result.get(key, {}).get("asked", -1) >= min(limit, len(groups[key])) or time.time() - began > hours * 3600:
            continue
        started = time.time()
        # The same examples for every model, then the shortest together.
        rows = sorted(groups[key], key=lambda g: hashlib.sha256(g[1]["id"].encode()).digest())[:limit]
        rows.sort(key=lambda g: len(g[2]))
        size, marks, lines = config.get("batch_answers", 16), [], []
        for i in range(0, len(rows), size):
            part = rows[i:i + size]
            for (task, row, request), answer in zip(part, generate(words, model, device, [g[2] for g in part], config["longest_answer"])):
                marks.append(mark(task, row, answer))
                lines.append(json.dumps({"group": key, "id": row["id"], "subject": row["subject"], "level": row["level"], "lang": row["lang"], "request": request, "answer": answer, "right": marks[-1]}, ensure_ascii=False) + "\n")
        told = [m for m in marks if m is not None]
        result[key] = {"asked": len(marks), "right": sum(told), "to read by hand": len(marks) - len(told), "seconds": round(time.time() - started)}
        with open(answers_file, "a", encoding="utf-8") as f:
            f.writelines(lines)
        marks_file.write_text(json.dumps(result, indent=1), encoding="utf-8")
        print(key, result[key], flush=True)
    return result


if __name__ == "__main__":
    a = argparse.ArgumentParser()
    a.add_argument("command", choices=["train", "assess"])
    a.add_argument("name")
    a.add_argument("--stop-after", type=int)
    a.add_argument("--hours", type=float, default=11.0)
    a.add_argument("--base", action="store_true")
    a.add_argument("--final", action="store_true", help="the sealed half: once for each version")
    a.add_argument("--limit", type=int, default=200)
    o = a.parse_args()
    settings = json.loads((HERE / "configs" / f"{o.name}.json").read_text(encoding="utf-8"))
    if o.command == "train":
        train(o.name, settings, o.stop_after, o.hours)
    else:
        assess(o.name, settings, o.base, o.limit, o.hours, o.final)
