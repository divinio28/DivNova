#!/usr/bin/env python3
"""Second calculation of the exercises, sharing nothing with the engine.

    cd rust
    cargo run --release -p math-engine --example exercises -- 10000 | python3 ../scripts/math/verify.py

Reads only what the learner reads: the statement, the formula and the lines of the
solution. It works the statement out again with other methods than the engine:

- expressions: rewritten for Python, which applies its own order of operations;
- equations: never solved, the root comes from the values of both sides at 0 and 1;
- conversions: from the definition of the prefixes, not from a table of factors;
- word problems: understood from their sentences, in French and in English, with
  shorter formulas than those of the solution.

A statement that no rule below understands is a failure, never a success.

`--sabotage` checks the checker: it falsifies one thing in each exercise, the answer,
a line of the solution or a number of the statement, and counts what is caught.
"""

import collections
import json
import re
import sys
from fractions import Fraction as F

NUMBER = r"−?\d[\d\u00a0]*(?:[.,]\d+)?"
N = f"({NUMBER})"


def number(text):
    return F(text.replace("\u00a0", "").replace("−", "-").replace(",", "."))


def python(text, x=None):
    """Value of a formula, worked out by Python itself with exact fractions."""
    text = text.replace("\u00a0", "").replace("−", "-").replace("²", "**2").replace("³", "**3")
    text = re.sub(r"(?<=\d),(?=\d)", ".", text)
    # A fraction bar holds tighter than × and ÷.
    text = re.sub(r"(\d+|x)/(\d+)", r"(\1/\2)", text)
    text = re.sub(r"(?<=[\d)]) ?(?=[x(])", "*", text)
    text = re.sub(r"\d+(?:\.\d+)?(?!\d*\()", lambda m: m[0] if text[: m.start()].endswith("**") else f"F('{m[0]}')", text)
    text = text.replace("×", "*").replace("÷", "/")
    if not re.fullmatch(r"(?:F\('[\d.]+'\)|[-+*/() x]|\*\*[23])*", text):
        raise ValueError(text)
    return F(eval(text, {"__builtins__": {}}, {"F": F, "x": x}))  # noqa: S307 - checked just above


def root(equation):
    left, right = equation.split(" = ")
    gap = lambda x: python(left, F(x)) - python(right, F(x))
    at0, at1 = gap(0), gap(1)
    if at0 == at1:
        return "every" if at0 == 0 else "none"
    return at0 / (at0 - at1)


PREFIX = {"k": 3, "h": 2, "da": 1, "": 0, "d": -1, "c": -2, "m": -3}
BASE = {"m": 1, "g": 1, "L": 1}


def size(unit):
    """Size of a unit, from its prefix."""
    special = {"t": F(10) ** 6, "ha": F(10) ** 4, "s": F(1), "min": F(60), "h": F(3600), "jours": F(86400), "days": F(86400)}
    if unit in special:
        return special[unit]
    if unit == "km/h":
        return F(1000) / 3600
    if unit == "m/s":
        return F(1)
    power = {"²": 2, "³": 3}.get(unit[-1], 1)
    body = unit.rstrip("²³")
    prefix, base = body[:-1], body[-1]
    assert base in BASE
    return (F(10) ** PREFIX[prefix]) ** power


# Two sentences for each rule, then what they mean.
RULES = []


def rule(french, english):
    def keep(f):
        RULES.append((re.compile(french), re.compile(english), f))
        return f

    return keep


UNIT = r"([a-zA-Zµ/²³]+)"


@rule(f"Convertissez {N} h {N} min en minutes\\.", f"Convert {N} h {N} min to minutes\\.")
def duration(h, m):
    return number(h) * 60 + number(m)


@rule(f"Convertissez {N} {UNIT} en minutes\\.", f"Convert {N} {UNIT} to minutes\\.")
def to_minutes(v, unit):
    return number(v) * size(unit) / 60


@rule(f"Convertissez {N} {UNIT} en {UNIT}\\.", f"Convert {N} {UNIT} to {UNIT}\\.")
def convert(v, a, b):
    return number(v) * size(a) / size(b)


@rule(
    f"Un travail dure {N} h {N} min, un autre {N} h {N} min\\. Combien de minutes durent-ils en tout \\?",
    f"One job takes {N} h {N} min, another {N} h {N} min\\. How many minutes do they take in all\\?",
)
def two_jobs(a, b, c, d):
    return (number(a) + number(c)) * 60 + number(b) + number(d)


@rule(
    f"On avance à {N} km/h pendant {N} h\\. Quelle distance parcourt-on \\?",
    f"Something moves at {N} km/h for {N} h\\. What distance does it cover\\?",
)
def distance(v, t):
    return number(v) * number(t)


@rule(
    f"On avance à {N} km/h pendant {N} minutes\\. Quelle distance parcourt-on \\?",
    f"Something moves at {N} km/h for {N} minutes\\. What distance does it cover\\?",
)
def distance_minutes(v, t):
    return number(v) / 60 * number(t)


@rule(
    f"On parcourt {N} km en {N} h\\. Quelle est la vitesse moyenne \\?",
    f"{N} km are covered in {N} h\\. What is the average speed\\?",
)
def average(d, t):
    return number(d) / number(t)


@rule(f"Calculez {N} % de {N}\\.", f"Work out {N}% of {N}\\.")
def percent_of(p, n):
    return number(n) * number(p) / 100


@rule(
    f"Sur {N} [^,]+, {N} [^.]+\\. Quel pourcentage cela représente-t-il \\?",
    f"Out of {N} [^,]+, {N} [^.]+\\. What percentage is that\\?",
)
def percent_rate(total, some):
    return 100 * number(some) / number(total)


def way(verb):
    return 1 if verb in ("augmente", "goes up", "augmentation", "increase") else -1


@rule(
    f"Une valeur de {N} (augmente|baisse) de {N} %\\. Combien vaut-elle maintenant \\?",
    f"A value of {N} (goes up|goes down) by {N}%\\. What is it now\\?",
)
def percent_change(n, verb, p):
    return number(n) + way(verb) * number(n) * number(p) / 100


@rule(
    f"Une valeur de {N} (augmente|baisse) de {N} %, puis (augmente|baisse) de {N} %\\. Combien vaut-elle à la fin \\?",
    f"A value of {N} (goes up|goes down) by {N}%, then (goes up|goes down) by {N}%\\. What is it in the end\\?",
)
def two_changes(n, one, p, two, q):
    return number(n) * (100 + way(one) * number(p)) * (100 + way(two) * number(q)) / 10000


@rule(
    f"Après une (augmentation|réduction) de {N} %, une valeur est de {N}\\. Combien valait-elle avant \\?",
    f"After an? (increase|reduction) of {N}%, a value is {N}\\. What was it before\\?",
)
def original(kind, p, now):
    return number(now) * 100 / (100 + way(kind) * number(p))


def fourth(a, b, c):
    """The first two go together; so do the third and the answer."""
    return number(b) * number(c) / number(a)


rule(
    f"{N} sacs identiques pèsent {N} kg\\. Combien pèsent {N} de ces sacs \\?",
    f"{N} identical bags weigh {N} kg\\. How much do {N} of these bags weigh\\?",
)(fourth)
rule(
    f"Une machine fabrique {N} mètres de fil en {N} minutes, à vitesse constante\\. Combien en {N} minutes \\?",
    f"A machine makes {N} metres of wire in {N} minutes, at a steady speed\\. How much in {N} minutes\\?",
)(lambda a, b, c: fourth(b, a, c))
rule(
    f"Sur un plan, {N} cm représentent {N} m\\. Combien de mètres représentent {N} cm \\?",
    f"On a plan, {N} cm stand for {N} m\\. How many metres do {N} cm stand for\\?",
)(fourth)
rule(
    f"{N} litres de peinture couvrent {N} m²\\. Combien de m² couvrent {N} litres \\?",
    f"{N} litres of paint cover {N} m²\\. How many m² do {N} litres cover\\?",
)(fourth)


# Problems: the situation gives the answers to all the questions, in order.
PROBLEMS = []


def problem(french, english):
    def keep(f):
        PROBLEMS.append((re.compile(french), re.compile(english), f))
        return f

    return keep


@problem(
    f"On achète {N} cahiers à {N} € l'un et un sac à {N} €\\."
    f"(?: Le magasin accorde une réduction de {N} % sur le total\\.)?(?: On paie avec {N} €\\.)?",
    f"Someone buys {N} notebooks at €{N} each and a bag at €{N}\\."
    f"(?: The shop takes {N}% off the total\\.)?(?: They pay with €{N}\\.)?",
)
def shopping(count, price, bag, off, note):
    total = number(count) * number(price) + number(bag)
    out = [total - number(bag), total]
    if off:
        out += [total * number(off) / 100, total * (100 - number(off)) / 100]
    if note:
        out.append(number(note) - out[-1])
    return out


@problem(
    f"Une recette pour {N} personnes demande {N} g de farine et {N} mL de lait\\. On la prépare pour {N} personnes\\.",
    f"A recipe for {N} people needs {N} g of flour and {N} mL of milk\\. It is prepared for {N} people\\.",
)
def recipe(people, flour, milk, guests):
    scale = number(guests) / number(people)
    flour, milk = number(flour), number(milk)
    return [flour / number(people), flour * scale, milk * scale, flour * scale / 1000]


FRACTION = r"(\d+/\d+)"


@problem(
    f"Un jardin mesure {N} m²\\. On en consacre {FRACTION} aux légumes\\."
    f"(?: Puis on plante des fleurs sur {FRACTION} de ce qui reste\\.)?",
    f"A garden covers {N} m²\\. {FRACTION} of it is used for vegetables\\."
    f"(?: Then flowers are planted on {FRACTION} of what is left\\.)?",
)
def sharing(area, a, b):
    area, a = number(area), F(a)
    out = [area * a, area * (1 - a)]
    if b:
        out += [area * (F(b) - a * F(b)), F(b) - a * F(b)]
    return out


@problem(
    f"Un bus parcourt {N} km à {N} km/h de moyenne\\.(?: Il s'arrête ensuite {N} minutes\\.)?",
    f"A bus covers {N} km at {N} km/h on average\\.(?: It then stops for {N} minutes\\.)?",
)
def trip(d, v, stop):
    drive = number(d) * 60 / number(v)
    out = [drive]
    if stop:
        hours, minutes = divmod(drive + number(stop), 60)
        out += [drive + number(stop), F(hours), minutes, 3 * drive]
    return out


@problem(
    f"Le périmètre d'un rectangle est de {N} cm\\. Sa longueur dépasse sa largeur de {N} cm\\.",
    f"The perimeter of a rectangle is {N} cm\\. Its length is {N} cm more than its width\\.",
)
def rectangle(around, more):
    around, more = number(around), number(more)
    # Sum and difference of the two sides.
    length, width = (around / 2 + more) / 2, (around / 2 - more) / 2
    return [length + width, width, length, length * width]


@problem(
    f"Trois équipes ont planté {N} arbres\\. La deuxième en a planté {N} fois plus que la première, "
    f"et la troisième {N} de plus que la première\\.",
    f"Three teams planted {N} trees\\. The second one planted {N} times as many as the first, "
    f"and the third one {N} more than the first\\.",
)
def teams(total, times, more):
    total, times, more = number(total), number(times), number(more)
    # Tried one after the other: no equation.
    first = next(n for n in range(1, int(total)) if n + n * times + n + more == total)
    return [times + 2, F(first), first * times, first + more]


def expected(exercise, i, french):
    part = exercise["parts"][i]
    context, question, formula = exercise["context"], part["question"], part["formula"]
    if context:
        for fr, en, solve in PROBLEMS:
            m = (fr if french else en).fullmatch(context)
            if m:
                values = solve(*m.groups())
                # `trip` and others give all they can; the shortest versions ask less.
                assert len(exercise["parts"]) <= len(values)
                if formula:
                    assert root(formula) == values[i], "the equation does not fit the situation"
                return values[i]
        raise LookupError(context)
    if formula and re.search(r"[a-zA-Z]", formula) and "x" not in formula:
        # Units: each number goes with its unit.
        value = sum_units(formula)
        return value / size(part["unit"])
    if formula:
        return root(formula) if "x" in formula else python(formula)
    for fr, en, solve in RULES:
        m = (fr if french else en).fullmatch(question)
        if m:
            return solve(*m.groups())
    raise LookupError(question)


def sum_units(formula):
    m = re.fullmatch(rf"(?:(\d+) × \()?{N} {UNIT} ([+−]) {N} {UNIT}\)?", formula)
    times, a, ua, sign, b, ub = m.groups()
    b = number(b) * size(ub)
    return (number(a) * size(ua) + (b if sign == "+" else -b)) * F(times or 1)


def verify(exercise, i, french):
    """Checks one question. Returns its answer and its number of lines."""
    part, skill = exercise["parts"][i], exercise["id"].split(":")[0]
    wanted = expected(exercise, i, french)
    given = part["answer"] if part["answer"] in ("none", "every") else F(part["answer"])
    assert given == wanted, f"{given} instead of {wanted}"
    works = [w for w in part["steps"] if w]
    for work in works:
        if "x" in work:
            assert root(work) == wanted, work
        elif skill.startswith("equation"):
            # The unknown has gone: `13 = 7`, or `5 = 5`.
            left, right = work.split(" = ")
            assert wanted == ("every" if python(left) == python(right) else "none"), work
        else:
            assert len({python(side) for side in work.split(" = ")}) == 1, work
    return given, len(works)


def bump(text, chosen):
    """Adds one to a number of a text."""
    found = list(re.finditer(NUMBER, text))
    if not found:
        return None
    m = found[chosen % len(found)]
    return text[: m.start()] + str(int(number(m[0])) + 1) + text[m.end() :]


def sabotage(exercises):
    """Falsifies one thing at a time and counts what the checks above notice."""
    caught, tried = collections.Counter(), collections.Counter()
    for n, exercise in enumerate(exercises):
        french = exercise["id"].endswith("fr")
        i = n % len(exercise["parts"])
        for kind in ("answer", "working", "statement"):
            copy = json.loads(json.dumps(exercise))
            part = copy["parts"][i]
            if kind == "answer":
                same = part["answer"] in ("none", "every")
                part["answer"] = "0/1" if same else str(F(part["answer"]) + 1)
            elif kind == "working":
                lines = [k for k, w in enumerate(part["steps"]) if w]
                k = lines[n % len(lines)]
                part["steps"][k] = bump(part["steps"][k], n)
            elif copy["context"]:
                copy["context"] = bump(copy["context"], n)
            elif part["formula"]:
                part["formula"] = bump(part["formula"], n)
            else:
                part["question"] = bump(part["question"], n)
            tried[kind] += 1
            try:
                for j in range(len(copy["parts"])):
                    verify(copy, j, french)
            except Exception:  # noqa: BLE001 - any refusal counts as noticed
                caught[kind] += 1
    for kind, total in tried.items():
        print(f"falsified {kind:10} caught {caught[kind]} of {total}")
    sys.exit(0 if caught["answer"] == tried["answer"] else 1)


def main():
    if "--sabotage" in sys.argv:
        sabotage(json.loads(line) for line in sys.stdin)
    seen, kinds, answers = set(), collections.Counter(), set()
    lines = failures = questions = works = 0
    per_skill = collections.defaultdict(set)
    for line in sys.stdin:
        exercise = json.loads(line)
        lines += 1
        skill, difficulty, _, language = exercise["id"].split(":")
        kinds[(skill, difficulty, language)] += 1
        text = (language, exercise["context"], tuple((p["question"], p["formula"]) for p in exercise["parts"]))
        seen.add(text)
        per_skill[skill].add(text)
        for i, part in enumerate(exercise["parts"]):
            questions += 1
            try:
                given, count = verify(exercise, i, language == "fr")
                answers.add((skill, str(given)))
                works += count
            except Exception as error:  # noqa: BLE001 - every failure is reported
                failures += 1
                if failures <= 20:
                    print(f"FAILED {exercise['id']} question {i + 1}: {type(error).__name__} {error}", file=sys.stderr)
    print(f"exercises            {lines}")
    print(f"questions            {questions}")
    print(f"lines of working     {works}")
    print(f"different statements {len(seen)}")
    print(f"different answers    {len(answers)} (skill and value)")
    print(f"skill × difficulty × language {len(kinds)} cases, {min(kinds.values(), default=0)} to {max(kinds.values(), default=0)} exercises each")
    print(f"failures             {failures}")
    if "--skills" in sys.argv:
        for skill, texts in sorted(per_skill.items()):
            total = sum(n for (s, _, _), n in kinds.items() if s == skill)
            print(f"  {skill:22} {len(texts):5} different out of {total}")
    sys.exit(1 if failures or not lines else 0)


if __name__ == "__main__":
    main()
