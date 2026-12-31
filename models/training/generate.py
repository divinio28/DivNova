"""Fabrique les datasets : v1 (français) et v2 (les mêmes phrases françaises, plus autant en anglais). Des paires (phrase, reformulation) construites par des gabarits.

Les phrases apprennent une FORME, pas des connaissances : elles sont grammaticales mais souvent fausses
(« Le volcan absorbe le poème »). Elles ne doivent jamais être montrées à un élève.
Le résultat ne dépend que de la graine : les fichiers ne sont pas stockés dans Git, seule leur empreinte l'est.
"""
import argparse
import json
import random
from collections import Counter

import generate_en
import lexicon
from common import ROOT, sha256, write_jsonl
from lexicon import VERBS, participle

SEED = 20261231
SIZES = {"train": 24000, "validation": 1000, "test_mots_inedits": 1000, "test_gabarits_inedits": 1000}
VERSIONS = ("v1", "v2")
VOWELS = "aeiouyéèêëàâîïôùûœh"
PRONOUN = {"ms": "il", "fs": "elle", "mp": "ils", "fp": "elles"}
COUNT = {2: "deux", 3: "trois", 4: "quatre"}


def split_nouns():
    """Un mot (au singulier comme au pluriel) n'appartient qu'à une seule partie."""
    rng, parts = random.Random(SEED), {"train": {}, "validation": {}, "test": {}}
    # Les mots qui servent aussi à construire les gabarits restent du côté de l'entraînement.
    fixed = " ".join([*lexicon.CATEGORIES.values(), *lexicon.UNITS, *lexicon.PARTS["f"], *lexicon.PARTS["m"]]).split()
    where = {w.replace("aux", "al").rstrip("sx"): "train" for w in fixed}
    for kind, words in lexicon.NOUNS.items():
        for word in words.split():
            stem = word.replace("aux", "al").rstrip("sx")
            if stem not in where:
                where[stem] = rng.choices(["train", "validation", "test"], [0.68, 0.13, 0.19])[0]
            parts[where[stem]].setdefault(kind, []).append(word.replace("*", " "))
    return parts


def article(kind, word):
    if kind[1] == "p":
        return "les " + word
    if word[0] in VOWELS:
        return "l'" + word
    return ("le " if kind[0] == "m" else "la ") + word


def of(phrase):
    if phrase.startswith("le "):
        return "du " + phrase[3:]
    if phrase.startswith("les "):
        return "des " + phrase[4:]
    return "de " + phrase


def de(infinitive):
    return ("d'" if infinitive[0] in VOWELS else "de ") + infinitive


def cap(text):
    return text[0].upper() + text[1:]


class Maker:
    def __init__(self, nouns, rng, held_out):
        self.nouns, self.rng, self.held_out = nouns, rng, held_out

    def form(self, usual, unseen):
        """Gabarits de la source : les formes « unseen » n'apparaissent que dans test_gabarits_inedits."""
        return self.rng.choice(unseen if self.held_out else usual)

    def noun(self, kinds=("ms", "fs", "mp", "fp")):
        kind = self.rng.choice([k for k in kinds if self.nouns.get(k)])
        return kind, self.rng.choice(self.nouns[kind])

    def np(self, kinds=("ms", "fs", "mp", "fp"), long=0.35):
        kind, word = self.noun(kinds)
        text = article(kind, word)
        if self.rng.random() < long:
            if self.rng.random() < 0.6:
                text += " " + of(article(*self.noun()))
            else:
                m = self.rng.choice(sorted(lexicon.ADJECTIVES))
                adjective = lexicon.ADJECTIVES[m] if kind[0] == "f" else m
                text += " " + adjective + ("s" if kind[1] == "p" else "")
        return kind, text

    def vp(self, kind):
        plural, r = kind[1] == "p", self.rng.random()
        if r < 0.08:
            return f"{'mesurent' if plural else 'mesure'} {self.rng.randint(2, 990)} {self.rng.choice(lexicon.UNITS)}"
        if r < 0.16:
            m = self.rng.choice(sorted(lexicon.ADJECTIVES))
            adjective = (lexicon.ADJECTIVES[m] if kind[0] == "f" else m) + ("s" if plural else "")
            return ("sont " if plural else "est ") + self.rng.choice(["", "très ", "plus "]) + adjective
        verb = self.rng.choice(VERBS)
        verb, target = verb[2 if plural else 1], self.np()[1]
        if r < 0.32:
            return f"{chr(110) + chr(39) if verb[0] in VOWELS else 'ne '}{verb} pas {target}"
        if r < 0.42:
            return f"{verb} {self.rng.choice(lexicon.ADVERBS)} {target}"
        if r < 0.5:
            return f"{verb} {target} {self.rng.choice(lexicon.PLACES)}"
        return f"{verb} {target}"

    def clause(self):
        kind, subject = self.np()
        return f"{subject} {self.vp(kind)}"

    # Chaque famille rend (instruction, source, cible).
    def passif(self):
        (kx, x), (ky, y), v = self.np(), self.np(), self.rng.choice(VERBS)
        done = participle(v, kx)
        be, active = "sont" if kx[1] == "p" else "est", v[2 if ky[1] == "p" else 1]
        adverb = self.rng.choice(lexicon.ADVERBS) if self.rng.random() < 0.25 else ""
        place = " " + self.rng.choice(lexicon.PLACES) if not adverb and self.rng.random() < 0.2 else ""
        a = adverb and adverb + " "
        src = self.form(
            [f"{cap(x)} {be} {a}{done} par {y}{place}."],
            [f"C'est par {y} que {x} {be} {a}{done}{place}.", f"Par {y}, {x} {be} {a}{done}{place}."],
        )
        return "simple", src, f"{cap(y)} {active} {a}{x}{place}."

    def definition(self):
        kind, x = self.np(("ms", "fs"), long=0.25)
        kc = self.rng.choice(["ms", "fs"])
        c = self.rng.choice(lexicon.CATEGORIES[kc].split())
        one, vp = ("un " if kc == "ms" else "une ") + c, self.vp(kc)
        this = ("cette " if kc == "fs" else "cet " if c[0] in VOWELS else "ce ") + c
        that = "qui " + vp
        src = self.form(
            [f"{cap(x)} est {one} {that}.", f"On appelle {x} {one} {that}.", f"{cap(x)} désigne {one} {that}."],
            [f"{cap(x)} est le nom donné à {one} {that}.", f"{cap(x)} correspond à {one} {that}."],
        )
        if self.rng.random() < 0.4:
            bare = x[2:] if x.startswith("l'") else x.split(" ", 1)[1]
            return "vocabulaire", src, f"{cap(bare)} : {c} {that}."
        return "simple", src, f"{cap(x)} est {one}. {cap(this)} {vp}."

    def cause(self):
        a, b = self.clause(), self.clause()
        src = self.form(
            [f"{cap(a)} car {b}.", f"{cap(a)} parce que {b}.", f"Comme {b}, {a}.", f"{cap(a)} puisque {b}."],
            [f"Étant donné que {b}, {a}.", f"{cap(a)}, étant donné que {b}."],
        )
        return "simple", src, f"{cap(b)}. C'est pourquoi {a}."

    def incise(self):
        kind, x = self.np()
        a, b = self.vp(kind), self.vp(kind)
        which = {"ms": "lequel", "fs": "laquelle", "mp": "lesquels", "fp": "lesquelles"}[kind]
        src = self.form([f"{cap(x)}, qui {a}, {b}."], [f"{cap(x)} ({PRONOUN[kind]} {a}) {b}.", f"{cap(x)}, {which} {a}, {b}."])
        if self.rng.random() < 0.5:
            return "resume", src, f"{cap(x)} {b}."
        return "simple", src, f"{cap(x)} {a}. {cap(PRONOUN[kind])} {b}."

    def enumeration(self):
        kind, x = self.np()
        n, g = self.rng.choice([2, 3, 3, 4]), self.rng.choice("fm")
        items, part = [], self.rng.choice(lexicon.PARTS[g])
        while len(items) < n:
            item = self.np(long=0.2)[1]
            if item not in items:
                items.append(item)
        v = self.rng.choice(["comprend/comprennent", "comporte/comportent", "contient/contiennent", "possède/possèdent"])
        v = v.split("/")[kind[1] == "p"]
        head, tail = f"{cap(x)} {v} {COUNT[n]} {part}", ", ".join(items[:-1]) + " et " + items[-1]
        src = self.form([f"{head} : {tail}."], [f"{head}, à savoir {tail}.", f"{head} ({tail})."])
        return "etapes", src, f"{head} : " + " ".join(f"{i + 1}. {item}" for i, item in enumerate(items))

    def sequence(self):
        a, b, c = self.clause(), self.clause(), self.clause()
        src = self.form(
            [f"D'abord {a}, puis {b}, enfin {c}.", f"{cap(a)}, puis {b}, et enfin {c}.", f"D'abord, {a}, ensuite {b}, enfin {c}."],
            [f"Au début, {a}, après cela {b}, pour finir {c}.", f"{cap(a)} ; {b} ; {c}."],
        )
        return "etapes", src, f"1. {cap(a)}. 2. {cap(b)}. 3. {cap(c)}."

    def but(self):
        a, v, target = self.clause(), self.rng.choice(VERBS)[0], self.np()[1]
        src = self.form(
            [f"{cap(a)} pour {v} {target}.", f"{cap(a)} afin {de(v)} {target}.", f"Pour {v} {target}, {a}."],
            [f"{cap(a)} en vue {de(v)} {target}.", f"{cap(a)} dans l'intention {de(v)} {target}."],
        )
        return "simple", src, f"{cap(a)}. Le but est {de(v)} {target}."

    def opposition(self):
        a, b = self.clause(), self.clause()
        src = self.form(
            [f"{cap(a)}, mais {b}.", f"{cap(a)}, alors que {b}.", f"{cap(a)}, cependant {b}."],
            [f"{cap(a)}, tandis que {b}.", f"{cap(a)} ; toutefois {b}."],
        )
        return "simple", src, f"{cap(a)}. Mais {b}."

    def retenue(self):
        """Une phrase déjà simple doit rester telle quelle."""
        a = f"{cap(self.clause())}."
        return "simple", a, a

    def pair(self):
        names = ["passif", "definition", "cause", "incise", "enumeration", "sequence", "but", "opposition"]
        weights = [4, 3, 2, 3, 2, 2, 2, 2]
        if not self.held_out:
            names, weights = names + ["retenue"], weights + [1]
        family = self.rng.choices(names, weights)[0]
        instruction, src, target = getattr(self, family)()
        return {"family": family, "instruction": instruction, "input": src, "output": target}


def rows_for(maker, size, seen):
    rows = []
    while len(rows) < size:
        row = maker.pair()
        if row["input"] not in seen:
            seen.add(row["input"])
            rows.append(row)
    return rows


def build(out, version):
    sizes, nouns, seen = SIZES, split_nouns(), set()
    english = generate_en.split_nouns(SEED)
    manifest = {"version": version, "seed": SEED, "files": {}}

    def write(name, rows):
        write_jsonl(out / f"{name}.jsonl", rows)
        manifest["files"][name] = {
            "examples": len(rows),
            "sha256": sha256(out / f"{name}.jsonl"),
            "families": dict(sorted(Counter(r["family"] for r in rows).items())),
        }
        if version != "v1":
            manifest["files"][name]["languages"] = dict(sorted(Counter(r.get("language", "fr") for r in rows).items()))

    for i, (name, size) in enumerate(sizes.items()):
        part = {"train": "train", "validation": "validation", "test_mots_inedits": "test"}.get(name, "train")
        held_out = name == "test_gabarits_inedits"
        rows = rows_for(Maker(nouns[part], random.Random(SEED + i), held_out), size, seen)
        if version == "v1":
            write(name, rows)
            continue
        rng = random.Random(SEED + 100 + i)
        other = rows_for(generate_en.Maker(english[part], rng, held_out), size, seen)
        if name in ("train", "validation"):
            rng.shuffle(mixed := rows + other)
            write(name, mixed)
        else:
            write(name, rows)
            write(name.replace("test_", "test_en_"), other)
    manifest["nouns"] = {k: sum(map(len, v.values())) for k, v in nouns.items()}
    manifest["verbs"] = len(VERBS)
    if version != "v1":
        manifest["english_nouns"] = {k: len(v) for k, v in english.items()}
        manifest["english_verbs"] = len(generate_en.VERBS)
    return manifest


if __name__ == "__main__":
    args = argparse.ArgumentParser()
    args.add_argument("versions", nargs="*", default=VERSIONS)
    args.add_argument("--freeze", action="store_true", help="écrit le manifeste d'une NOUVELLE version")
    args = args.parse_args()
    for version in args.versions:
        manifest = build(ROOT / "datasets" / "generated" / version, version)
        path = ROOT / "datasets" / f"manifest_{version}.json"
        if args.freeze and not path.exists():
            path.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        if json.loads(path.read_text(encoding="utf-8")) != manifest:
            raise SystemExit(f"Le dataset {version} régénéré ne correspond pas à son manifeste figé.")
        print(version, json.dumps({k: v["examples"] for k, v in manifest["files"].items()}, ensure_ascii=False))
