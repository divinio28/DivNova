"""Entraîne une expérience. Reprend au dernier checkpoint s'il existe, avec le même résultat qu'un entraînement continu."""
import argparse
import json
import math
import os
import random
import time
from collections import Counter

import torch

from common import ROOT, STYLES, content, prompt, read_jsonl, sha256, tokenize
from model import BOS, EOS, SPECIAL, UNK, Codec, Reformulator, generate, known, pad



def data_folder(config):
    return ROOT / "datasets" / "generated" / config.get("dataset", "v1")


def load_config(name):
    return json.loads((ROOT / "training" / "configs" / f"{name}.json").read_text(encoding="utf-8"))


def encode_rows(rows):
    return [(prompt(r), tokenize(r["output"])) for r in rows]


def build_vocab(pairs):
    counts = Counter(t for s, o in pairs for t in s + o)
    return SPECIAL + sorted({f"<{s}>" for s in STYLES} | {w for w, n in counts.items() if n > 1})


def hide_words(src, tgt, rate, rng):
    """Remplace des mots présents des deux côtés par des mots inconnus : le modèle doit les copier au lieu de les réciter."""
    code = "en" if src[0].startswith("<en:") else "fr"
    shared = sorted(set(tgt) & {t for t in src if t[0].isalpha() and content([t], code)})
    names = {w: f"\0{i}" for i, w in enumerate(shared) if rng.random() < rate}
    return [names.get(t, t) for t in src], [names.get(t, t) for t in tgt]


def batch_loss(model, codec, batch):
    sources, targets = zip(*batch)
    pairs = [codec.source(s) for s in sources]
    ext = pad([p[0] for p in pairs])
    gold = pad([codec.target(t, p[1]) + [EOS] for t, p in zip(targets, pairs)])
    src, size = known(ext, model.vocab), model.vocab + max(len(p[1]) for p in pairs)
    inputs = known(torch.cat([torch.full((len(batch), 1), BOS), gold[:, :-1]], 1), model.vocab)
    out = model.decode(model.encode(src), src, ext, inputs, size)
    picked = out.gather(2, gold[..., None])[..., 0].clamp_min(1e-9).log()
    use = (gold != 0) & (gold != UNK)
    return -(picked * use).sum() / use.sum()


def validate(model, codec, pairs):
    model.eval()
    with torch.inference_mode():
        loss = sum(batch_loss(model, codec, pairs[i : i + 100]).item() for i in range(0, len(pairs), 100)) / math.ceil(len(pairs) / 100)
    sample, exact = pairs[:300], 0
    for i in range(0, len(sample), 100):
        part = sample[i : i + 100]
        exact += sum(o == t for o, (_, t) in zip(generate(model, codec, [s for s, _ in part], 100), part))
    model.train()
    return loss, exact / len(sample)


def save(path, state):
    torch.save(state, path.with_suffix(".tmp"))
    os.replace(path.with_suffix(".tmp"), path)


def main(argv=None):
    args = argparse.ArgumentParser()
    args.add_argument("experiment")
    args.add_argument("--stop-after", type=int, help="s'arrête proprement à ce pas ; relancer pour reprendre")
    args.add_argument("--max-minutes", type=float, default=300)
    args = args.parse_args(argv)
    config, started = load_config(args.experiment), time.time()
    hyper, folder = config["training"], ROOT / "checkpoints" / args.experiment
    folder.mkdir(parents=True, exist_ok=True)
    torch.set_num_threads(os.cpu_count())
    torch.manual_seed(config["seed"])

    data = data_folder(config)
    train, valid = (encode_rows(read_jsonl(data / f"{n}.jsonl")) for n in ("train", "validation"))
    vocab = build_vocab(train)
    codec, model = Codec(vocab), Reformulator(len(vocab), **config["model"])
    optimizer = torch.optim.AdamW(model.parameters(), hyper["learning_rate"], betas=(0.9, 0.98), weight_decay=0.01)
    steps, warmup, size = hyper["steps"], hyper["warmup"], hyper["batch"]
    per_epoch, last = len(train) // size, folder / "last.pt"
    step, best, log, sessions = 0, -1.0, [], []
    digest = sha256(data / "train.jsonl")
    if last.exists():
        state = torch.load(last, weights_only=True)
        if state["dataset"] != digest or state["config"] != config:
            raise SystemExit("Le checkpoint vient d'une autre configuration ou d'un autre dataset.")
        model.load_state_dict(state["model"])
        optimizer.load_state_dict(state["optimizer"])
        torch.set_rng_state(state["rng"])
        step, best, log, sessions = state["step"], state["best"], state["log"], state["sessions"]
        print(f"Reprise au pas {step}")
    begin, total = step, 0.0
    model.train()

    def checkpoint():
        session = {"from": begin, "to": step, "seconds": round(time.time() - started, 1), "cpus": os.cpu_count()}
        save(last, {"model": model.state_dict(), "optimizer": optimizer.state_dict(), "rng": torch.get_rng_state(), "step": step,
                    "best": best, "log": log, "sessions": sessions + [session], "config": config, "dataset": digest})
        return sessions + [session]

    while step < steps:
        epoch, index = divmod(step, per_epoch)
        if step == begin or index == 0:
            order = list(range(len(train)))
            random.Random(config["seed"] * 1000 + epoch).shuffle(order)
        rng = random.Random(config["seed"] * 10_000_019 + step)
        batch = [train[i] for i in order[index * size : (index + 1) * size]]
        if hyper["hide_rate"]:
            batch = [hide_words(s, t, hyper["hide_rate"], rng) for s, t in batch]
        rate = min((step + 1) / warmup, 0.5 * (1 + math.cos(math.pi * step / steps)))
        for group in optimizer.param_groups:
            group["lr"] = hyper["learning_rate"] * rate
        loss = batch_loss(model, codec, batch)
        optimizer.zero_grad()
        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        optimizer.step()
        step, total = step + 1, total + loss.item()
        stop = step == args.stop_after or (time.time() - started) / 60 > args.max_minutes
        if step % hyper["validate_every"] == 0 or step == steps:
            rng_state = torch.get_rng_state()
            valid_loss, exact = validate(model, codec, valid)
            torch.set_rng_state(rng_state)
            log.append({"step": step, "loss": round(loss.item(), 4), "validation_loss": round(valid_loss, 4), "validation_exact": round(exact, 4)})
            print(json.dumps(log[-1]), flush=True)
            if exact - valid_loss / 100 > best:
                best = exact - valid_loss / 100
                save(folder / "best.pt", {"model": model.state_dict(), "vocab": vocab, "config": config, "step": step, "dataset": digest})
            checkpoint()
        if stop and step < steps:
            checkpoint()
            print(f"Arrêt propre au pas {step} sur {steps}")
            return
    if begin < steps:
        sessions = checkpoint()
    (folder / "training.json").write_text(json.dumps(
        {"log": log, "sessions": sessions, "steps": steps, "vocab": len(vocab), "parameters": sum(p.numel() for p in model.parameters())},
        ensure_ascii=False, indent=1), encoding="utf-8")
    print("Entraînement terminé")


if __name__ == "__main__":
    main()
