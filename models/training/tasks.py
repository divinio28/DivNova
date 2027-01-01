"""What a model is asked, and how an answer is marked. No judgement by another model.

Four tasks, all useful to DivNova:
- solve: work a problem out, step by step;
- context: the engine has chosen the calculations, the model writes a real situation for them;
- error: say where a learner went wrong;
- code: write a program that passes the tests.
"""

import pathlib
import re
import sys
from fractions import Fraction

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "corpus"))
from corpus import exact, last_number, runs  # noqa: E402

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
}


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


def tasks(row):
    """(task, request, model answer) for one example of the corpus."""
    lang, kind = row["lang"], row["kind"]
    if kind == "problem" and row["solution"]:
        yield "solve", ASK["solve"][lang].format(row["question"]), f"{row['solution']}\n#### {row['answer']}"
        # Only statements that give all their data: the engine will ask for the same.
        if row["extra"].get("calculations") and mark("context", row, row["question"]):
            yield "context", ASK["context"][lang].format("\n".join(row["extra"]["calculations"])), row["question"]
    elif kind == "problem":
        yield "solve", ASK["solve"][lang].format(row["question"]), f"#### {row['answer']}"
    elif kind == "student error":
        yield "error", ASK["error"][lang].format(row["question"], row["extra"]["student"]), row["extra"]["confusion"]
    elif kind == "code":
        yield "code", ASK["code"][lang].format(row["question"]), row["solution"]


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
    if task == "code" and row["extra"].get("tests"):
        code = re.sub(r"^```\w*\n|\n```$", "", answer.strip())
        return runs(["-I", "-c", "\n".join([code, *row["extra"]["tests"]])], seconds=10)
    return None
