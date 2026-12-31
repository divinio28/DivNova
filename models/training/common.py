"""Découpage en unités, contrôles et mesures partagés par toutes les étapes."""
import hashlib
import json
import re
import unicodedata
from pathlib import Path

from lexicon import LEMMAS
from lexicon_en import LEMMAS as LEMMAS_EN

ROOT = Path(__file__).resolve().parents[1]
REPO = ROOT.parent
STYLES = ["simple", "etapes", "resume", "vocabulaire"]
UPPER = "<maj>"
WORD = r"\w+(?:-\w+)*"
TOKEN = re.compile(rf"°\w|['’]s\b|aujourd['’]hui|\d+(?:[,.]\d+)*|(?:[^\W\d]|qu|jusqu|lorsqu|puisqu)['’]|{WORD}|[^\w\s]", re.I)
STOP = set("""le la les l un une des du de d au aux et ou à a en dans sur sous par pour avec sans ce cet cette ces c
est sont qui que qu il elle ils elles on se s son sa ses leur leurs y ne n pas plus très car parce comme afin puis enfin
abord mais alors tandis même""".split())
# Mots de liaison que l'évaluation accepte même s'ils ne figurent pas dans la source.
LINKERS = {"pourquoi", "but", "appelle"}
# Tournures qui relient les idées sans en porter : leur disparition n'est pas un oubli.
CONNECTORS = re.compile(r"""est le nom donné à|correspond à|désigne|étant donné qu(?:e|')|puisqu(?:e|')|cependant|toutefois
|ensuite|au début|après cela|pour finir|en vue d(?:e|')|dans l'intention d(?:e|')|à savoir|lesquel(?:le)?s|laquelle
|lequel""".replace("\n", ""), re.I)
NEGATIONS = {"pas", "jamais", "aucun", "aucune", "rien", "ni"}


# Même contrôle en anglais, avec ses propres mots outils.
STOP_EN = set("""the a an of to in on at by for from with into through around about and or is are was were be been it its they
their them this that these those which who as than then first next finally there also very more less not no do does did but
because since while however order so yet""".split())
LINKERS_EN = {"why", "goal"}
CONNECTORS_EN = re.compile(r"is the name given to|refers to|given that|to begin with|after that|lastly|namely|whereas|so as to|in order to", re.I)
NEGATIONS_EN = {"not", "never", "no", "none", "nothing", "nor"}


def language(row):
    return row.get("language", "fr")


def prompt(row):
    """Entrée du modèle : la consigne, avec la langue quand ce n'est pas le français, puis la phrase."""
    code = language(row)
    return [f"<{'' if code == 'fr' else code + ':'}{row['instruction']}>", *tokenize(row["input"])]


def tokenize(text):
    out = []
    for token in TOKEN.findall(text.replace("’", "'")):
        if token[0].isupper() and not (len(token) > 1 and token[1].isupper()):
            out += [UPPER, token[0].lower() + token[1:]]
        else:
            out.append(token)
    return out


def detokenize(tokens, code="fr"):
    text, upper = "", False
    for token in tokens:
        if token == UPPER:
            upper = True
            continue
        if upper:
            token, upper = token[:1].upper() + token[1:], False
        glued = not text or text.endswith(("'", "(")) or token in {",", ".", ")", "'s"} or (code == "en" and token in {":", ";"})
        text += token if glued else " " + token
    return text


def plain(word):
    return "".join(c for c in unicodedata.normalize("NFD", word.lower()) if unicodedata.category(c) != "Mn").rstrip("'")


PLAIN_STOP = {plain(w) for w in STOP}


LEMMA = {plain(k): v for k, v in LEMMAS.items()}
LEMMA_EN = {plain(k): v for k, v in LEMMAS_EN.items()}


def content(tokens, code="fr"):
    ignored = STOP_EN | LINKERS_EN if code == "en" else PLAIN_STOP | LINKERS
    return [plain(t) for t in tokens if t[0].isalpha() and plain(t) not in ignored]


def same_word(a, b, code="fr"):
    """Même mot à une terminaison près : absorbée / absorbe."""
    lemma = LEMMA_EN if code == "en" else LEMMA
    if lemma.get(a, a) == lemma.get(b, b):
        return True
    a, b = a.replace("y", "i"), b.replace("y", "i")  # broyé / broient
    common = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
    return common >= max(3, 0.6 * max(len(a), len(b)) - 0.5)


def strip_list_numbers(tokens):
    """Retire « 1. », « 2. »… quand ils numérotent une liste, dans l'ordre."""
    out, expected, i = [], 1, 0
    while i < len(tokens):
        if tokens[i] == str(expected) and tokens[i + 1 : i + 2] == ["."]:
            expected, i = expected + 1, i + 2
        else:
            out.append(tokens[i])
            i += 1
    return out


def numbers(tokens):
    return sorted(t for t in tokens if t[0].isdigit())


def repeated(tokens):
    grams = [tuple(tokens[i : i + 3]) for i in range(len(tokens) - 2)]
    return len(grams) - len(set(grams))


def check(source, output, style, code="fr"):
    """Liste des atteintes à la fidélité trouvées automatiquement. Une liste vide ne prouve pas que la phrase est juste."""
    src, out = tokenize((CONNECTORS_EN if code == "en" else CONNECTORS).sub(" ", source)), tokenize(output)
    if style == "etapes":
        out = strip_list_numbers(out)
    problems = []
    a, b = content(src, code), content(out, code)
    if not b:
        return ["vide"]
    if any(not any(same_word(x, y, code) for x in a) for y in b):
        problems.append("ajout")
    if style != "resume" and any(not any(same_word(x, y, code) for y in b) for x in a):
        problems.append("oubli")
    if style == "resume" and content(src[:4], code)[:1] != b[:1]:
        problems.append("sujet perdu")
    if (set(numbers(out)) - set(numbers(src))) or (style != "resume" and numbers(src) != numbers(out)):
        problems.append("nombre")
    neg = [sum(t in (NEGATIONS_EN if code == "en" else NEGATIONS) for t in tokens) for tokens in (src, out)]
    if neg[1] > neg[0] or (style != "resume" and neg[1] < neg[0]):
        problems.append("négation")
    if repeated(out) > repeated(src) + 2:
        problems.append("répétition")
    by, be = ("by", ("is", "are")) if code == "en" else ("par", ("est", "sont"))
    if by in src and by not in out and any(t in be for t in src[: src.index(by)]):
        agent = content(src[src.index(by) + 1 :], code)
        if not agent or not same_word(b[0], agent[0], code):
            problems.append("rôles inversés")
    return problems


def sentence_length(text):
    parts = [p for p in re.split(r"[.;:!?](?:\s|$)", text) if re.search(r"[^\W\d]", p)]
    return sum(len(re.findall(WORD, p)) for p in parts) / max(1, len(parts))


def read_jsonl(path):
    return [json.loads(line) for line in Path(path).read_text(encoding="utf-8").splitlines() if line.strip()]


def write_jsonl(path, rows):
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    Path(path).write_text("".join(json.dumps(r, ensure_ascii=False, sort_keys=True) + "\n" for r in rows), encoding="utf-8")


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()
