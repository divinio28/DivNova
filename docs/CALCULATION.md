# Calcul exact · Exact calculation

[Français](#français) · [English](#english)

**Statut : expérimental.** Résultats contrôlés par deux calculs ; pas encore essayé avec de vrais élèves. / **Status: experimental.** Results checked by two calculations; not tried with real learners yet.

## Français

`rust/math-engine` fabrique l'énoncé, la solution et la correction. **Aucun modèle de langage, aucun nombre à virgule flottante** : tout est une fraction exacte.

### Ce que l'on peut travailler

28 compétences, 4 difficultés chacune, en français et en anglais.

| Famille | Compétences |
|---|---|
| Expressions et priorités | Priorités, parenthèses, carrés et cubes, nombres négatifs |
| Fractions | Simplifier, additionner et soustraire, multiplier, diviser |
| Pourcentages et proportions | Proportionnalité, pourcentage d'une quantité, trouver un pourcentage, augmentation et réduction, valeur de départ |
| Unités | Longueurs, masses, contenances, aires, volumes, durées, vitesses, calculs mêlant deux unités |
| Équations du premier degré | Une étape, deux étapes, inconnue des deux côtés, parenthèses, fractions, équations sans solution ou toujours vraies |
| Problèmes par étapes | Achats, recettes, partages, trajets, grandeur inconnue : une question après l'autre |

### Un exercice

- Un énoncé, un indice qui ne donne pas le résultat, une solution ligne par ligne avec la règle utilisée.
- La correction nomme l'erreur quand elle la reconnaît (dénominateurs additionnés, 60 minutes comptées comme 100, facteur 10 au lieu de 100 pour une aire…). Sinon elle dit ce qui est sûr : dans une équation, ce que valent les deux côtés avec votre réponse.
- Une fraction juste mais non simplifiée n'est pas comptée fausse. Une réponse illisible n'est pas comptée du tout.
- « Exercice similaire » garde la compétence et la difficulté, et change les nombres.
- La difficulté suit les réponses, compétence par compétence, avec les [règles de la progression](PROGRESSION.md).

### Pourquoi le second calcul est indépendant

| | Premier calcul | Second, dans l'application | Second, dans les contrôles |
|---|---|---|---|
| Langage | Rust | Rust | Python |
| Part de | La structure de l'exercice | Les lignes affichées, relues caractère par caractère | L'énoncé affiché, phrase comprise |
| Nombres | Fractions exactes | Restes par deux grands nombres premiers | Fractions de Python |
| Équations | Isoler x | Valeurs en 0 et en 1 | Valeurs en 0 et en 1, sans résoudre |
| Unités | Table de facteurs | – | Sens des préfixes (kilo, centi…) |

Un exercice que le second calcul de l'application refuse n'est jamais montré.

### Mesures (1er janvier 2027, serveur Linux)

| Contrôle | Résultat |
|---|---|
| 10 000 exercices : 28 compétences × 4 difficultés × 2 langues, 44 ou 45 de chaque | 14 277 questions, 24 473 lignes de calcul, **0 erreur** |
| Énoncés différents parmi ces 10 000 | 9 437 |
| 200 000 autres exercices | **0 erreur**, 135 148 énoncés différents |
| 10 000 réponses falsifiées | 10 000 repérées |
| 10 000 lignes de solution falsifiées | 9 980 repérées |
| 10 000 énoncés falsifiés | 9 986 repérés |

Les falsifications manquées portent sur un nombre qui ne change pas le résultat, comme un facteur multiplié par zéro ; elles n'ont pas été relues une par une.

**Défauts trouvés par ces tests et corrigés :** une réponse comme « 10 240/3 » lue comme « 10 + 240/3 », et un indice qui donnait le nombre d'heures demandé.

Refaire les mesures :

```bash
cd rust
cargo run --release -p math-engine --example exercises -- 10000 > /tmp/ex.jsonl
python3 ../scripts/math/verify.py --skills < /tmp/ex.jsonl
python3 ../scripts/math/verify.py --sabotage < /tmp/ex.jsonl
cargo run -p math-engine --example show -- 3 fr
```

### Limites

- Le second calcul prouve que le résultat est juste, pas que l'explication est la meilleure pour un élève.
- Les situations des problèmes sont peu nombreuses : cinq familles, qui reviennent avec d'autres nombres.
- Ni géométrie, ni racines, ni systèmes, ni inéquations, ni second degré.
- L'élève écrit le résultat, pas ses étapes : une erreur est reconnue par son résultat.
- Ces exercices ne viennent pas du cours importé. Relier un cours de mathématiques aux compétences reste à faire.

## English

`rust/math-engine` makes the statement, the solution and the correction. **No language model, no floating point number**: everything is an exact fraction.

- 28 skills, 4 difficulties each, in French and English: order of operations, fractions, percentages and proportion, units, linear equations, step-by-step problems.
- Each exercise has a hint that never gives the result, a line-by-line solution with the rule used, and a similar exercise with other numbers.
- The correction names the mistake when it recognises it. Otherwise it says what is certain, for instance what both sides of an equation are worth with your answer. A right fraction that is not simplified is not counted as wrong.
- The difficulty follows the answers, skill by skill, with the [rules of the progression](PROGRESSION.md#english).

**Second calculation.** In the app, the lines shown are read again and worked out with remainders by two large primes; an exercise it refuses is never shown. In the checks, a Python program reads the statement as a learner does, sentences included, and works it out with other methods.

| Check | Result |
|---|---|
| 10,000 exercises, 224 cases of skill, difficulty and language | 14,277 questions, 24,473 lines of working, **0 errors**, 9,437 different statements |
| 200,000 other exercises | **0 errors** |
| Falsified on purpose, 10,000 of each | 10,000 answers, 9,980 lines and 9,986 statements noticed |

**Limits:** the check proves the result, not that the explanation is the best one. Five families of problems only. No geometry, roots, systems, inequalities or quadratics. Learners write the result, not their steps. Exercises do not come from the imported course yet.
