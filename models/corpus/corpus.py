#!/usr/bin/env python3
"""Educational corpus: fetch, check, split. Standard library only.

    python3 corpus.py fetch     # pinned versions, licence read on disk
    python3 corpus.py build     # checks every example, writes dataset v4 and its report
    python3 corpus.py check     # the rebuilt files must match the frozen fingerprints
    python3 corpus.py register  # writes SOURCES.md from sources.json

Three things are kept apart: knowledge (texts), teaching examples (training) and tests.
Nothing is sent anywhere, and no document of a user is ever read.
"""

import ast
import collections
import hashlib
import json
import os
import pathlib
import re
import resource
import subprocess
import sys
import tempfile
import unicodedata
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from fractions import Fraction

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
RAW = pathlib.Path(os.environ.get("CORPUS_RAW", HERE / "raw"))
OUT = HERE.parent / "datasets" / "generated" / "v4"
MANIFEST = HERE.parent / "datasets" / "manifest_v4.json"
# Whole skills never seen in training, to measure more than new numbers.
UNSEEN_SKILLS = {"equation.fractions", "percent.reverse", "problem.trip"}


def sources():
    return json.loads((HERE / "sources.json").read_text(encoding="utf-8"))["sources"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


# --- Download ---------------------------------------------------------------------

def fetch():
    RAW.mkdir(parents=True, exist_ok=True)
    for s in sources():
        get = s.get("fetch")
        if not get:
            continue
        place = RAW / s["id"]
        if "git" in get:
            if not place.exists():
                run = lambda *a: subprocess.run(["git", "-C", place, *a], check=True, stdout=subprocess.DEVNULL)
                subprocess.run(["git", "init", "-q", place], check=True)
                run("fetch", "-q", "--depth", "1", get["git"], get["commit"])
                run("-c", "advice.detachedHead=false", "checkout", "-q", "FETCH_HEAD")
        elif "url" in get:
            place.mkdir(exist_ok=True)
            file = place / get["url"].rsplit("/", 1)[1]
            if not file.exists():
                file.write_bytes(urllib.request.urlopen(get["url"], timeout=60).read())
            if sha(file.read_bytes()) != get["sha256"]:
                raise SystemExit(f"{s['id']}: the file changed since it was examined")
        words = get.get("licence_words")
        if words:
            text = " ".join((place / get["licence_file"]).read_text(encoding="utf-8", errors="replace").split())
            if words not in text:
                raise SystemExit(f"{s['id']}: the licence is no longer the one examined")
        print("ok", s["id"], s["licence"])


# --- Exact arithmetic, shared with nothing else in DivNova --------------------------

def exact(text):
    """Value of an arithmetic expression as a fraction, None when it is not one."""
    text = re.sub(r"(?<=\d),(?=\d{3}\b)", "", text).replace("$", "").replace("×", "*").replace("÷", "/")
    text = re.sub(r"(\d+(?:\.\d+)?)%", r"(\1/100)", text)
    text = re.sub(r"(?<![\d.])0+(?=\d)", "", text)  # 08 is not Python
    try:
        return _value(ast.parse(text.strip(), mode="eval").body)
    except (SyntaxError, ValueError, ZeroDivisionError, OverflowError, RecursionError):
        return None


def _value(node):
    if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)):
        return Fraction(str(node.value))
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, (ast.USub, ast.UAdd)):
        return _value(node.operand) * (-1 if isinstance(node.op, ast.USub) else 1)
    if isinstance(node, ast.BinOp):
        a, b = _value(node.left), _value(node.right)
        if isinstance(node.op, ast.Add):
            return a + b
        if isinstance(node.op, ast.Sub):
            return a - b
        if isinstance(node.op, ast.Mult):
            return a * b
        if isinstance(node.op, ast.Div):
            return a / b
        if isinstance(node.op, ast.Pow) and b.denominator == 1 and abs(b) <= 20:
            return a ** int(b)
    raise ValueError


def compare(expression, shown):
    """"exact", "rounded" (right to the digits shown), "wrong" or "unread"."""
    a, b = exact(expression), exact(shown)
    if a is None or b is None:
        return "unread"
    if a == b:
        return "exact"
    digits = len(shown.strip().rpartition(".")[2]) if "." in shown else 0
    return "rounded" if abs(a - b) < Fraction(1, 10**digits) and (digits or a.denominator != 1) else "wrong"


def last_number(text):
    found = re.findall(r"-?\d[\d,]*(?:\.\d+)?(?:/\d+)?", text)
    return exact(found[-1].rstrip(",")) if found else None


def runs(program, folder=None, seconds=20):
    """Runs a small program apart, with bounded time, memory and no environment."""
    def bound():
        resource.setrlimit(resource.RLIMIT_CPU, (seconds, seconds))
        resource.setrlimit(resource.RLIMIT_AS, (2 << 30, 2 << 30))
    with tempfile.TemporaryDirectory() as empty:
        try:
            done = subprocess.run(
                [sys.executable, *program], cwd=folder or empty, timeout=2 * seconds, preexec_fn=bound,
                env={"PATH": "/usr/bin:/bin", "HOME": empty, "PYTHONDONTWRITEBYTECODE": "1"},
                stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            )
            return done.returncode == 0
        except (subprocess.TimeoutExpired, ValueError):
            # ValueError: a model can write a null character, that no program may hold.
            return False


# --- One reader for each source ------------------------------------------------------

def example(source, key, **fields):
    base = {"subject": "mathematics", "level": "unstated", "lang": "en", "kind": "problem", "solution": "", "answer": "", "extra": {}}
    return {"id": f"{source}/{key}", "source": source, **base, **fields}


def jsonl(path):
    with open(path, encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def read_gsm8k(tally):
    place = RAW / "gsm8k/grade_school_math/data"
    for split in ("train", "test"):
        for i, row in enumerate(jsonl(place / f"{split}.jsonl")):
            steps, _, final = row["answer"].partition("####")
            marks = re.findall(r"<<([^<>=]*(?:=[^<>=]*)*)=([^<>=]*)>>", steps)
            results = [compare(a, b) for a, b in marks]
            tally.update(f"calculation {r}" for r in results)
            good = "wrong" not in results and exact(final) is not None
            # The answer must come from the calculations, not appear from nowhere.
            shown = {exact(b) for _, b in marks}
            reached = exact(final) in shown or not marks
            tally["answer reached by a calculation" if reached else "answer not reached by a calculation"] += 1
            yield example("gsm8k", f"{split}-{i}", split=split, level="primary/lower secondary", question=row["question"].strip(),
                          solution=re.sub(r"<<[^<>]*>>", "", steps).strip(), answer=final.strip(),
                          extra={"calculations": [f"{a}={b}" for a, b in marks]},
                          ok=good and reached, why="" if good and reached else "answer cannot be followed by calculation")


def read_svamp(tally):
    for row in json.loads((RAW / "svamp/SVAMP.json").read_text(encoding="utf-8")):
        good = exact(row["Equation"]) == Fraction(str(row["Answer"]))
        tally["equation right" if good else "equation wrong"] += 1
        body = row["Body"].strip()
        question = f"{body}{'' if body.endswith(('.', '?', '!')) else '.'} {row['Question'].strip()}"
        yield example("svamp", row["ID"], split="test", level="primary", question=question, solution=row["Equation"].strip("() "),
                      answer=str(Fraction(str(row["Answer"]))), ok=good, why="" if good else "calculation")


def read_mathdial(tally):
    for split in ("train", "test"):
        for i, row in enumerate(jsonl(RAW / f"mathdial/data/{split}.jsonl")):
            right, given = last_number(row["ground_truth"]), last_number(row["student_incorrect_solution"])
            differs = right is not None and given is not None and right != given
            tally["student answer really wrong" if differs else "student answer equal or unreadable"] += 1
            confusion = (row.get("teacher_described_confusion") or "").strip()
            good = differs and len(confusion) >= 15
            yield example("mathdial", f"{split}-{i}", split=split, kind="student error", level="primary/lower secondary",
                          question=row["question"].strip(), solution=row["ground_truth"].strip(), answer=str(right),
                          extra={"student": row["student_incorrect_solution"].strip(), "confusion": confusion},
                          ok=good, why="" if good else "student answer not clearly wrong, or error not described")


def read_mgsm(tally):
    table = {}
    for lang in ("fr", "en"):
        rows = (RAW / f"mgsm/mgsm/mgsm_{lang}.tsv").read_text(encoding="utf-8").splitlines()
        table[lang] = [r.rsplit("\t", 1) for r in rows if r.strip()]
    for i, ((french, a), (english, b)) in enumerate(zip(table["fr"], table["en"], strict=True)):
        good = exact(a) == exact(b) and exact(a) is not None
        tally["same answer in both languages" if good else "answers differ"] += 1
        yield example("mgsm", f"fr-{i}", split="test", lang="fr", level="primary/lower secondary", question=french.strip(" \""), answer=str(exact(a)),
                      extra={"english": english.strip(" \"")}, ok=good, why="" if good else "answers differ")


def read_mbpp(tally):
    rows = jsonl(RAW / "mbpp/mbpp.jsonl")
    def good(row):
        program = "\n".join([row.get("test_setup_code") or "", row["code"], *row["test_list"]])
        return runs(["-I", "-c", program])
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        for row, ok in zip(rows, pool.map(good, rows)):
            tally["tests pass" if ok else "tests fail"] += 1
            # Ids 11 to 510 are the official test.
            split = "test" if 11 <= row["task_id"] <= 510 else "train"
            yield example("mbpp", row["task_id"], split=split, subject="programming", level="first year university", kind="code",
                          question=row["text"].strip(), solution=row["code"].replace("\r\n", "\n").strip(),
                          extra={"tests": row["test_list"]}, ok=ok, why="" if ok else "tests fail")


def read_humaneval(tally):
    import gzip
    with gzip.open(RAW / "humaneval/data/HumanEval.jsonl.gz", "rt", encoding="utf-8") as f:
        rows = [json.loads(line) for line in f]
    def good(r):
        return runs(["-I", "-c", f"{r['prompt']}{r['canonical_solution']}\n{r['test']}\ncheck({r['entry_point']})"])
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        for r, ok in zip(rows, pool.map(good, rows)):
            tally["tests pass" if ok else "tests fail"] += 1
            yield example("humaneval", r["task_id"], split="test", subject="programming", level="first year university", kind="code",
                          question=r["prompt"].strip(), solution=r["canonical_solution"].rstrip(), ok=ok, why="" if ok else "tests fail")


def read_exercism(tally):
    place = RAW / "exercism/exercises/practice"
    folders = sorted(p for p in place.iterdir() if (p / ".meta/example.py").exists())
    def good(folder):
        # The model solution takes the place of the learner's file, next to the tests.
        with tempfile.TemporaryDirectory() as temp:
            temp = pathlib.Path(temp)
            config = json.loads((folder / ".meta/config.json").read_text(encoding="utf-8"))["files"]
            (temp / config["solution"][0]).write_bytes((folder / ".meta/example.py").read_bytes())
            for name in config["test"] + config.get("editor", []):
                (temp / name).write_bytes((folder / name).read_bytes())
            return runs(["-m", "unittest", "-q", *[pathlib.Path(n).stem for n in config["test"]]], folder=temp)
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        for folder, ok in zip(folders, pool.map(good, folders)):
            tally["tests pass" if ok else "tests fail"] += 1
            text = (folder / ".docs/instructions.md").read_text(encoding="utf-8")
            # About one exercise in six is kept for tests, chosen by its name alone.
            split = "test" if int(sha(folder.name.encode())[:8], 16) % 6 == 0 else "train"
            yield example("exercism", folder.name, split=split, subject="programming", level="self-study", kind="code",
                          question=re.sub(r"^#+ Instructions\s*", "", text).strip(),
                          solution=(folder / ".meta/example.py").read_text(encoding="utf-8").strip(), ok=ok, why="" if ok else "tests fail")


def read_theoremqa(tally):
    for row in json.loads((RAW / "theoremqa/theoremqa_test.json").read_text(encoding="utf-8")):
        # Only what the authors wrote: the other questions come from textbooks.
        own = str(row["source"]).strip().lower().startswith("self")
        tally["written by the authors" if own else "taken from a book or a website"] += 1
        subject = {"Math": "mathematics", "Physics": "physics", "EECS": "computer science", "Finance": "finance"}[row["field"]]
        alone = row["Picture"] in (None, "", "None")
        yield example("theoremqa", row["id"], split="test", subject=subject, level="university", question=row["Question"].strip(),
                      answer=str(row["Answer"]), ok=own and alone, why="" if own and alone else "rights unclear, or needs a picture")


def read_uml(tally):
    import csv
    with open(RAW / "uml/labels.csv", encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            good = row["in_english"] == "t" and row["validated"] == "t"
            tally["validated by a second person" if good else "not validated"] += 1
            yield example("uml", row["id"], split="test", subject="uml", level="university", kind="specification",
                          question=row["label"].strip(), answer=row["fragment_id"], ok=good, why="" if good else "not validated")


def read_piaf(tally):
    """Questions that people wrote in French about a passage of Wikipedia."""
    subjects = {"Histoire": "history", "Sciences": "sciences", "Géographie": "geography", "Arts": "arts", "Société": "society",
                "Sport": "sport", "Religion": "religions"}
    words = lambda text: {w for w in plain(text).split() if len(w) >= 4}
    for page in json.loads((RAW / "piaf/piaf-v1.0.json").read_text(encoding="utf-8"))["data"]:
        # A whole page goes to a single set: two questions about one passage never part.
        place = int(sha(page["title"].encode())[:8], 16) % 20
        split = "test" if place < 3 else "validation" if place == 3 else "train"
        for paragraph in page["paragraphs"]:
            passage = paragraph["context"].strip()
            for q in paragraph["qas"]:
                question, answer = " ".join(q["question"].split()), q["answers"][0]
                text = answer["text"].strip()
                why = ("answer not where it is said to be" if paragraph["context"][answer["answer_start"]:][:len(answer["text"])] != answer["text"] or not text
                       else "question too short to stand alone" if len(question.split()) < 6
                       else "question gives its answer" if plain(text) in plain(question)
                       else "question without a word of the passage" if not words(question) & words(passage) else "")
                tally[why or "question about the passage, answer found in it"] += 1
                yield example("piaf", q["id"], split=split, subject=subjects[page["categorie"]], lang="fr", kind="question", question=question,
                              answer=text, extra={"passage": passage, "page": page["title"]}, ok=not why, why=why)


def read_course(tally):
    """Short courses written for DivNova, never shown in training."""
    for row in jsonl(HERE.parent / "benchmarks" / "course_v1.jsonl"):
        tally["written for this test"] += 1
        yield example("course", row["id"], split="test", subject=row["subject"], level=row["level"], lang=row["lang"], kind="course",
                      question=row["passage"], ok=True, why="")


def read_divnova(tally):
    """Exercises of DivNova's own engine, already worked out twice (docs/CALCULATION.md)."""
    levels = {"1": "lower secondary", "2": "lower secondary", "3": "lower secondary", "4": "upper secondary"}
    lessons = json.loads((HERE / "lessons.json").read_text(encoding="utf-8"))
    for split, count, seed in (("train", 24_000, 5_000_001), ("test", 2_240, 9_000_001)):
        out = subprocess.run(
            ["cargo", "run", "-q", "--release", "-p", "math-engine", "--example", "exercises", "--", str(count), str(seed)],
            cwd=ROOT / "rust", check=True, capture_output=True, text=True,
        ).stdout
        for line in out.splitlines():
            e = json.loads(line)
            skill, difficulty, _, lang = e["id"].split(":")
            if split == "train" and skill in UNSEEN_SKILLS:
                continue
            parts = e["parts"]
            question = "\n".join(filter(None, [e["context"], *[" ".join(filter(None, [p["question"], p["formula"]])) for p in parts]]))
            tally["worked out"] += 1
            yield example("divnova", e["id"], split=split, lang=lang, level=levels[difficulty], question=question,
                          solution="\n".join(s for p in parts for s in p["steps"]), answer=" ; ".join(p["answer"] for p in parts),
                          extra={"lesson": lessons[skill][lang == "en"], "skill": skill, "difficulty": int(difficulty), "unseen": skill in UNSEEN_SKILLS,
                                 "formulas": [p["formula"] for p in parts]}, ok=True, why="")


READERS = {
    "gsm8k": read_gsm8k, "svamp": read_svamp, "mathdial": read_mathdial, "mgsm": read_mgsm, "mbpp": read_mbpp,
    "humaneval": read_humaneval, "exercism": read_exercism, "theoremqa": read_theoremqa, "uml": read_uml, "piaf": read_piaf, "course": read_course,
    "divnova": read_divnova,
}


# --- Duplicates and leaks ---------------------------------------------------------------

def plain(text):
    text = unicodedata.normalize("NFKD", text.lower())
    return " ".join(re.findall(r"[a-z]+|\d+|[+\-−×*/÷=()²³]", "".join(c for c in text if not unicodedata.combining(c))))


def shingles(text, size=8):
    words = plain(text).split()
    return {" ".join(words[i:i + size]) for i in range(len(words) - size + 1)}


def separate(rows):
    """Drops duplicates, then every training example that looks like a test example."""
    dropped = collections.Counter()
    kept, seen = [], {}
    # Tests first: when a text is in both, the test keeps it.
    for r in sorted(rows, key=lambda r: r["split"] != "test"):
        key = (r["kind"], plain(r["question"]), plain(r["extra"].get("student", "")))
        if key in seen:
            dropped[f"{r['source']}: same text as {seen[key]}"] += 1
            continue
        seen[key] = r["source"]
        kept.append(r)
    owner = {}
    english = [(r, r["extra"]["english"]) for r in kept if r["source"] == "mgsm"]
    for r, text in [(r, r["question"]) for r in kept if r["split"] == "test" and r["source"] not in ("divnova", "piaf")] + english:
        for s in shingles(text):
            owner.setdefault(s, set()).add(r["source"])
    clean = []
    for r in kept:
        if r["split"] == "train" and r["source"] not in ("divnova", "piaf"):
            mine = shingles(r["question"])
            hit = collections.Counter(o for s in mine for o in owner.get(s, ()))
            if mine and hit and max(hit.values()) >= 0.3 * len(mine):
                dropped[f"{r['source']}: too close to a test of {hit.most_common(1)[0][0]}"] += 1
                continue
        clean.append(r)
    return clean, dropped


# --- Build -------------------------------------------------------------------------------

def build():
    registry = {s["id"]: s for s in sources()}
    report, rows = {"sources": {}, "checks": {}}, []
    for name, reader in READERS.items():
        tally = collections.Counter()
        found = list(reader(tally))
        good = [r for r in found if r["ok"]]
        report["checks"][name] = dict(sorted(tally.items()))
        report["sources"][name] = {"read": len(found), "right": len(good), "refused": dict(collections.Counter(r["why"] for r in found if not r["ok"]))}
        rows += good
        print(name, report["sources"][name], dict(tally), flush=True)
    clean, dropped = separate(rows)
    report["dropped"] = dict(sorted(dropped.items()))
    # A source examined as "test" never trains, whatever its files say.
    for r in clean:
        if registry[r["source"]]["decision"] == "test":
            r["split"] = "test"
        if r["split"] == "train" and r["source"] != "piaf" and int(sha(r["id"].encode())[:8], 16) % 25 == 0:
            r["split"] = "validation"
        r["licence"] = registry[r["source"]]["licence"]
        del r["ok"], r["why"]
    OUT.mkdir(parents=True, exist_ok=True)
    report["files"] = {}
    for split in ("train", "validation", "test"):
        data = "".join(json.dumps(r, ensure_ascii=False, sort_keys=True) + "\n" for r in clean if r["split"] == split).encode()
        (OUT / f"{split}.jsonl").write_bytes(data)
        report["files"][split] = {"examples": data.count(b"\n"), "bytes": len(data), "sha256": sha(data)}
    cells = collections.Counter((r["split"], r["source"], r["subject"], r["level"], r["lang"], r["kind"]) for r in clean)
    report["coverage"] = [dict(zip(("split", "source", "subject", "level", "lang", "kind"), k), examples=n) for k, n in sorted(cells.items())]
    return report


def register():
    data = json.loads((HERE / "sources.json").read_text(encoding="utf-8"))
    lines = ["# Registre des sources · Register of sources", "",
             f"Examiné le {data['checked_on']}. Fabriqué par `python3 corpus.py register` : modifier `sources.json`, pas ce fichier. "
             "« À vérifier » et « — » veulent dire que l'information n'a pas été établie.", ""]
    for key, title in data["decisions"].items():
        lines += [f"## {title.capitalize()}", "", "| Source | Matière | Niveau | Langue | Format | Volume | Licence | Réutilisation | Entraînement | Restrictions | Vérifié dans |", "|---|---|---|---|---|---|---|---|---|---|---|"]
        for s in data["sources"]:
            if s["decision"] == key:
                cells = [f"[{s['name']}]({s['url']})", *[s[k] for k in ("subject", "level", "lang", "format", "volume", "licence", "reuse", "training", "limits", "checked")]]
                lines.append("| " + " | ".join(c.replace("|", "/") for c in cells) + " |")
        lines.append("")
    (HERE / "SOURCES.md").write_text("\n".join(lines).rstrip() + "\n", encoding="utf-8")


def main(command):
    if command == "fetch":
        fetch()
    elif command == "build":
        MANIFEST.write_text(json.dumps(build(), ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    elif command == "register":
        register()
    elif command == "check":
        if build() != json.loads(MANIFEST.read_text(encoding="utf-8")):
            raise SystemExit("the rebuilt corpus differs from the frozen one")
        print("same corpus")
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "")
