"""What a model is asked, and how an answer is marked. No judgement by another model.

Seven tasks, all useful to DivNova:
- solve: work a problem out, step by step;
- context: the engine has chosen the calculations, the model writes a real situation for them;
- error: say where a learner went wrong;
- code: write a program that passes the tests;
- question: ask about a passage so that a given part of it is the answer;
- exercise: make an exercise from a course, with its correction;
- explain: explain a course in other words.
"""

import pathlib
import re
import sys
from fractions import Fraction

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "corpus"))
from corpus import compare, exact, last_number, plain, runs, sha, shingles  # noqa: E402

ASK = {
    "solve": {
        "en": "Solve this exercise step by step. End with a line \"#### \" followed by the answer.\n\n{}",
        "fr": "Résolvez cet exercice étape par étape. Terminez par une ligne « #### » suivie de la réponse.\n\n{}",
    },
    "context": {
        "en": "Write a short, realistic problem whose solution uses exactly these calculations. Do not give the results.\n\n{}",
        "fr": "Écrivez un court problème réaliste dont la solution utilise exactement ces calculs. Ne donnez pas les résultats.\n\n{}",
    },
    "error": {
        "en": "A learner answered this exercise wrongly. Say precisely where the mistake is.\n\nExercise: {}\n\nAnswer of the learner: {}",
        "fr": "Un élève s'est trompé dans cet exercice. Dites précisément où est l'erreur.\n\nExercice : {}\n\nRéponse de l'élève : {}",
    },
    "code": {"en": "Write a Python program for this exercise. Give only the code.\n\n{}", "fr": "Écrivez un programme Python pour cet exercice. Donnez seulement le code.\n\n{}"},
    "question": {
        "en": "Write one question about this passage. Its answer must be: {}. Do not give the answer in the question.\n\n{}",
        "fr": "Écrivez une question sur ce passage. Sa réponse doit être : {}. Ne donnez pas la réponse dans la question.\n\n{}",
    },
    "exercise": {
        "en": "Here is part of a course. Create one exercise that trains what it teaches, then its detailed correction. Use only what the course says and give all the data needed. Answer exactly in this form:\nExercise: ...\nCorrection: ...\nAnswer: ...\n\nCourse: {}",
        "fr": "Voici une partie d'un cours. Créez un exercice qui fait travailler ce qu'elle enseigne, puis son corrigé détaillé. N'utilisez que ce que dit le cours et donnez toutes les données nécessaires. Répondez exactement sous cette forme :\nExercice : ...\nCorrigé : ...\nRéponse : ...\n\nCours : {}",
    },
    "explain": {
        "en": "Explain this part of a course to a learner who did not understand it. Use simple words of your own and one new example. Do not copy the sentences of the course.\n\nCourse: {}",
        "fr": "Expliquez cette partie d'un cours à un élève qui ne l'a pas comprise. Utilisez vos propres mots, simples, et un exemple nouveau. Ne recopiez pas les phrases du cours.\n\nCours : {}",
    },
}
FORM = {"fr": "Exercice : {}\nCorrigé : {}\nRéponse : {}", "en": "Exercise: {}\nCorrection: {}\nAnswer: {}"}


# Numbers that a statement may write in words.
WORDS = {
    "one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "seven": 7, "eight": 8, "nine": 9, "ten": 10, "eleven": 11,
    "twelve": 12, "dozen": 12, "twenty": 20, "half": 2, "twice": 2, "double": 2, "third": 3, "triple": 3, "quarter": 4, "fourth": 4,
    "un": 1, "une": 1, "deux": 2, "trois": 3, "quatre": 4, "cinq": 5, "sept": 7, "huit": 8, "neuf": 9, "dix": 10, "onze": 11, "douze": 12,
    "douzaine": 12, "vingt": 20, "moitié": 2, "demi": 2, "tiers": 3, "quart": 4, "%": 100, "percent": 100, "week": 7, "semaine": 7,
}


def numbers(text):
    """Every number a statement gives, in figures or in words."""
    text = re.sub(r"(?<=\d),(?=\d{3}\b)", "", text.lower())
    shown = {exact(n) for n in re.findall(r"\d+(?:\.\d+)?", text)}
    return shown | {Fraction(WORDS[w.removesuffix("s")]) for w in re.findall(r"[^\W\d_]+|%", text) if w.removesuffix("s") in WORDS}


def shown(answer, lang):
    """A result as a learner writes it: 37/2 is 18.5, 1/3 stays a fraction."""
    value = exact(answer)
    if value is None:
        return {"none": {"fr": "aucune solution", "en": "no solution"}, "every": {"fr": "tous les nombres", "en": "every number"}}[answer][lang]
    if value.denominator == 1:
        return str(value)
    if set(str(value.denominator)) and value.denominator in (2, 4, 5, 8, 10, 20, 25, 50, 100):
        text = f"{float(value):g}"
        return text.replace(".", ",") if lang == "fr" else text
    return str(value)


def given(calculations):
    """Numbers a statement must give: those no earlier calculation has found."""
    found, needed = set(), []
    for line in calculations:
        left, _, result = line.rpartition("=")
        for number in re.findall(r"\d+(?:\.\d+)?|\.\d+", left):
            value = exact(number if number[0] != "." else f"0{number}")
            if value not in found and value not in needed:
                needed.append(value)
        found.add(exact(result))
    return needed


def said(text, lang):
    """Parts of an exercise, or None when the form is not followed."""
    names = ("Exercice", "Corrigé", "Réponse") if lang == "fr" else ("Exercise", "Correction", "Answer")
    found = re.fullmatch(r"\W*{}\W*?:(.+?)\n\W*{}\W*?:(.+)\n\W*{}\W*?:(.+)".format(*names), text.strip(), re.S)
    return [p.strip(" *#\n") for p in found.groups()] if found and all(p.strip(" *#\n") for p in found.groups()) else None


def calculations(text, lang):
    """"right" or "wrong" for each written equality that holds only numbers."""
    for old, new in (("−", "-"), ("–", "-"), ("**", ""), ("\\times", "×"), ("$", ""), ("[", "("), ("]", ")")):
        text = text.replace(old, new)
    text = re.sub(r"(?<=\d)[\u00a0\u202f ](?=\d{3}(?!\d))", "", text)
    if lang == "fr":
        text = re.sub(r"(?<=\d),(?=\d)", ".", text)

    def number(side):
        """The calculation of one side, None when letters or several pieces make it unsure."""
        pieces = [p for p in re.findall(r"[-\d\s.,+×÷*/()%²³]+", side) if re.search(r"\d", p)]
        if len(pieces) != 1 or re.search(r"(?<![^\W\d_])[xyzn](?![^\W\d_])|\^", side):
            return None
        piece = pieces[0].strip(" .,\n").replace("²", "**2").replace("³", "**3").replace(" : ", "/")
        # A bracket opened by a word, as in "(3 pens", is not part of the calculation.
        return piece if piece.count("(") == piece.count(")") else None

    out = []
    for line in re.split(r"[\n;]|\.\s", text):
        sides = re.split(r"=|≈", line)
        for a, b in zip(sides, sides[1:]):
            # "U = 20 volts, so I = 20 / 10": a comma or a colon ends an equality.
            a, b = number(re.split(r"[,:] ", a)[-1]), number(re.split(r"[,:] ", b)[0])
            # "3 kg = 3000 g" is right, and is not a calculation.
            if a and b and re.search(r"[+×÷/*%]|\d\s*-", f"{a};{b}".replace(";-", ";")) and (told := compare(a, b)) != "unread":
                out.append("wrong" if told == "wrong" else "right")
    return out


def language(text):
    """"fr", "en" or None, from the small words."""
    words = re.findall(r"[^\W\d_]+", text.lower())
    french = sum(w in {"le", "la", "les", "des", "est", "une", "un", "et", "que", "pour", "dans", "du", "qui", "sont"} for w in words)
    english = sum(w in {"the", "is", "a", "and", "that", "for", "in", "of", "to", "are", "which", "it"} for w in words)
    return None if french == english else "fr" if french > english else "en"


def tasks(row):
    """(task, request, model answer) for one example of the corpus."""
    lang, kind = row["lang"], row["kind"]
    if kind == "course":
        for task in ("exercise", "explain"):
            yield task, ASK[task][lang].format(row["question"]), ""
    elif kind == "problem" and row["solution"]:
        # A course with an exercise whose correction is surely right. One in four is enough.
        if "lesson" in row["extra"] and (row["extra"]["unseen"] or int(sha(row["id"].encode())[:8], 16) % 4 == 0):
            final = " ; ".join(shown(a, lang) for a in row["answer"].split(" ; "))
            yield "exercise", ASK["exercise"][lang].format(row["extra"]["lesson"]), FORM[lang].format(row["question"], row["solution"], final)
        yield "solve", ASK["solve"][lang].format(row["question"]), f"{row['solution']}\n#### {row['answer']}"
        # Only statements that give all their data: the engine will ask for the same.
        if row["extra"].get("calculations") and mark("context", row, row["question"]):
            yield "context", ASK["context"][lang].format("\n".join(row["extra"]["calculations"])), row["question"]
    elif kind == "problem":
        yield "solve", ASK["solve"][lang].format(row["question"]), f"#### {row['answer']}"
    elif kind == "student error":
        yield "error", ASK["error"][lang].format(row["question"], row["extra"]["student"]), row["extra"]["confusion"]
    elif kind == "question":
        yield "question", ASK["question"][lang].format(row["answer"], row["extra"]["passage"]), row["question"]
    elif kind == "code":
        # The tests call a function by its name: without it, a right program would fail.
        name = re.search(r"assert\s+(?:\w+\()*?(\w+)\(", (row["extra"].get("tests") or [""])[0])
        known = re.search(rf"def {name[1]}\(", row["solution"]) if name else None
        asked = f"{row['question']}\n\nFunction name: {name[1]}" if known else row["question"]
        yield "code", ASK["code"][lang].format(asked), row["solution"]


def mark(task, row, answer):
    """True, False, or None when only a person can tell."""
    if task == "solve":
        wanted = [exact(a) for a in row["answer"].split(" ; ")]
        final = answer.rpartition("####")[2] if "####" in answer else answer
        if None in wanted:
            # "No solution", "every number": said in the same words. The rest needs a reader.
            return final.strip() == row["answer"] if re.search("none|every", row["answer"]) else None
        if len(wanted) > 1:
            return [exact(a) for a in final.strip().split(" ; ")] == wanted
        # French decimals: 2,5 is 2.5, but 1,000 is a thousand in English.
        if row["lang"] == "fr":
            final = re.sub(r"(?<=\d)[\u00a0\u202f ](?=\d{3}\b)", "", final)
            final = re.sub(r"(?<=\d),(?=\d)", ".", final)
        return wanted[0] is not None and last_number(final) == wanted[0]
    if task == "context":
        shown = numbers(answer)
        needed = given(row["extra"]["calculations"])
        return all(n in shown for n in needed) and exact(row["answer"]) not in shown - set(needed) and "?" in answer
    if task in ("exercise", "explain"):
        # Again, only what is surely wrong. The rest is read by a person, without knowing
        # which model wrote it.
        course = row["extra"].get("lesson") or row["question"]
        bad = language(answer) not in (row["lang"], None) or "wrong" in calculations(answer, row["lang"])
        if task == "exercise":
            return False if bad or said(answer, row["lang"]) is None else None
        mine = shingles(answer)
        return False if bad or len(mine) < 20 or len(mine & shingles(course)) > 0.3 * len(mine) else None
    if task == "question":
        # A calculation only sees what is surely wrong. Whether the question is a good one,
        # and has this answer, is for a person to say.
        asked, passage = plain(answer), plain(row["extra"]["passage"]).split()
        known = {w for w in asked.split() if len(w) >= 4} & set(passage)
        bad = plain(row["answer"]) in asked or not known or len(asked.split()) < 5 or len(answer.strip().splitlines()) != 1
        return False if bad else None
    if task == "code" and row["extra"].get("tests"):
        code = re.sub(r"^```\w*\n|\n```$", "", answer.strip())
        return runs(["-I", "-c", "\n".join([code, *row["extra"]["tests"]])], seconds=10)
    return None
