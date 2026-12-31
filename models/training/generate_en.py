"""English half of dataset v2. Written for English, not translated: same transformations, English turns of phrase."""
import random

import lexicon_en as lexicon
from lexicon_en import VERBS

COUNT = {2: "two", 3: "three", 4: "four"}


def split_nouns(seed):
    """A noun, singular or plural, belongs to one part only. Words used by the templates stay in training."""
    rng, parts = random.Random(seed), {"train": [], "validation": [], "test": []}
    fixed = {*lexicon.CATEGORIES, *lexicon.UNITS, *lexicon.PARTS}
    for entry in lexicon.NOUNS:
        one, _, many = entry.partition("/")
        many = many or one + "s"
        part = "train" if {one, many} & fixed else rng.choices(["train", "validation", "test"], [0.68, 0.13, 0.19])[0]
        parts[part].append((one, many))
    return parts


def cap(text):
    return text[0].upper() + text[1:]


def a(word):
    return ("an " if word[0] in "aeiou" and not word.startswith(("uni", "use")) else "a ") + word


class Maker:
    def __init__(self, nouns, rng, held_out):
        self.nouns, self.rng, self.held_out = nouns, rng, held_out

    def form(self, usual, unseen):
        return self.rng.choice(unseen if self.held_out else usual)

    def np(self, plural=None, long=0.35):
        plural = self.rng.random() < 0.5 if plural is None else plural
        word = self.rng.choice(self.nouns)[plural]
        text = "the " + word
        if self.rng.random() < long:
            if self.rng.random() < 0.6:
                text += " of the " + self.rng.choice(self.nouns)[self.rng.random() < 0.5]
            else:
                text = f"the {self.rng.choice(lexicon.ADJECTIVES)} {word}"
        return plural, text

    def vp(self, plural):
        r = self.rng.random()
        if r < 0.08:
            return f"{'measure' if plural else 'measures'} {self.rng.randint(2, 990)} {self.rng.choice(lexicon.UNITS)}"
        if r < 0.16:
            return ("are " if plural else "is ") + self.rng.choice(["", "very "]) + self.rng.choice(lexicon.ADJECTIVES)
        verb, target = self.rng.choice(VERBS), self.np()[1]
        if r < 0.32:
            return f"{'do' if plural else 'does'} not {verb[0]} {target}"
        form = verb[0 if plural else 1]
        if r < 0.42:
            return f"{self.rng.choice(lexicon.ADVERBS)} {form} {target}"
        if r < 0.5:
            return f"{form} {target} {self.rng.choice(lexicon.PLACES)}"
        return f"{form} {target}"

    def clause(self):
        plural, subject = self.np()
        return f"{subject} {self.vp(plural)}"

    def passif(self):
        (px, x), (py, y), v = self.np(), self.np(), self.rng.choice(VERBS)
        be, active = "are" if px else "is", v[0 if py else 1]
        adverb = self.rng.choice(lexicon.ADVERBS) + " " if self.rng.random() < 0.25 else ""
        place = " " + self.rng.choice(lexicon.PLACES) if not adverb and self.rng.random() < 0.2 else ""
        src = self.form([f"{cap(x)} {be} {adverb}{v[2]} by {y}{place}."], [f"It is by {y} that {x} {be} {adverb}{v[2]}{place}."])
        return "simple", src, f"{cap(y)} {adverb}{active} {x}{place}."

    def definition(self):
        x, c = self.np(plural=False, long=0.25)[1], self.rng.choice(lexicon.CATEGORIES)
        vp = self.vp(False)
        src = self.form(
            [f"{cap(x)} is {a(c)} that {vp}.", f"{cap(x)} refers to {a(c)} that {vp}.", f"{cap(x)} is {a(c)} which {vp}."],
            [f"{cap(x)} is the name given to {a(c)} that {vp}."],
        )
        if self.rng.random() < 0.4:
            return "vocabulaire", src, f"{cap(x[4:])}: {c} {'which' if ' which ' in src else 'that'} {vp}."
        return "simple", src, f"{cap(x)} is {a(c)}. This {c} {vp}."

    def cause(self):
        p, q = self.clause(), self.clause()
        src = self.form(
            [f"{cap(p)} because {q}.", f"Since {q}, {p}.", f"Because {q}, {p}.", f"{cap(p)}, since {q}."],
            [f"Given that {q}, {p}.", f"{cap(p)}, given that {q}."],
        )
        return "simple", src, f"{cap(q)}. That is why {p}."

    def incise(self):
        plural, x = self.np()
        p, q = self.vp(plural), self.vp(plural)
        pronoun = "they" if plural else "it"
        src = self.form([f"{cap(x)}, which {p}, {q}."], [f"{cap(x)} ({pronoun} {p}) {q}."])
        if self.rng.random() < 0.5:
            return "resume", src, f"{cap(x)} {q}."
        return "simple", src, f"{cap(x)} {p}. {cap(pronoun)} {q}."

    def enumeration(self):
        plural, x = self.np()
        n, items = self.rng.choice([2, 3, 3, 4]), []
        while len(items) < n:
            item = self.np(long=0.2)[1]
            if item not in items:
                items.append(item)
        verb = self.rng.choice(["has/have", "includes/include", "contains/contain"]).split("/")[plural]
        head = f"{cap(x)} {verb} {COUNT[n]} {self.rng.choice(lexicon.PARTS)}"
        tail = ", ".join(items[:-1]) + self.rng.choice([" and ", ", and "] if n > 2 else [" and "]) + items[-1]
        src = self.form([f"{head}: {tail}."], [f"{head}, namely {tail}.", f"{head} ({tail})."])
        return "etapes", src, f"{head}: " + " ".join(f"{i + 1}. {item}" for i, item in enumerate(items))

    def sequence(self):
        p, q, r = self.clause(), self.clause(), self.clause()
        src = self.form(
            [f"First {p}, then {q}, and finally {r}.", f"{cap(p)}, then {q}, and finally {r}.", f"First, {p}, next {q}, finally {r}."],
            [f"To begin with, {p}, after that {q}, lastly {r}.", f"{cap(p)}; {q}; {r}."],
        )
        return "etapes", src, f"1. {cap(p)}. 2. {cap(q)}. 3. {cap(r)}."

    def but(self):
        p, v, target = self.clause(), self.rng.choice(VERBS)[0], self.np()[1]
        src = self.form(
            [f"{cap(p)} to {v} {target}.", f"{cap(p)} in order to {v} {target}.", f"To {v} {target}, {p}."],
            [f"{cap(p)} so as to {v} {target}."],
        )
        return "simple", src, f"{cap(p)}. The goal is to {v} {target}."

    def opposition(self):
        p, q = self.clause(), self.clause()
        src = self.form(
            [f"{cap(p)}, but {q}.", f"{cap(p)}, while {q}.", f"{cap(p)}; however, {q}."],
            [f"{cap(p)}, whereas {q}.", f"{cap(p)}, yet {q}."],
        )
        return "simple", src, f"{cap(p)}. But {q}."

    def retenue(self):
        p = f"{cap(self.clause())}."
        return "simple", p, p

    def pair(self):
        names = ["passif", "definition", "cause", "incise", "enumeration", "sequence", "but", "opposition"]
        weights = [4, 3, 2, 3, 2, 2, 2, 2]
        if not self.held_out:
            names, weights = names + ["retenue"], weights + [1]
        family = self.rng.choices(names, weights)[0]
        instruction, src, target = getattr(self, family)()
        return {"language": "en", "family": family, "instruction": instruction, "input": src, "output": target}
