# De vrais exercices, tirés du cours · Real exercises, drawn from the course

[Français](#français) · [English](#english)

**Statut : étude.** Rien de ce qui suit n'est encore dans l'application, sauf mention contraire. / **Status: study.** Nothing below is in the app yet, unless stated.

## Français

### Ce que montre un vrai cours

Document étudié : un cours complet de 6e de 82 pages, fourni par le mainteneur (M. Lenzen, 2022-2023, CC BY-NC-ND). Son texte n'est pas dans le dépôt.

| Ce que le cours demande | Exercices | Pages |
|---|---:|---|
| Calculer un nombre, souvent avec une unité et une phrase | 13 | 16, 41, 46, 47, 48, 50, 62, 78, 79 |
| Compléter un tableau ou une suite d'égalités | 5 | 15, 43, 47, 63, 66 |
| Construire, compléter ou lire une figure | 5 | 25, 51, 56, 69, 75 |
| Ranger ou intercaler des nombres | 4 | 9, 32 |
| Lire ou placer sur une demi-droite graduée | 3 | 8, 22 |
| Lire un graphique | 2 | 64, 65 |
| Suivre ou écrire un programme de déplacement | 2 | 36, 38 |
| Trouver toutes les écritures d'un nombre | 1 | 30 |
| **QCM ou vocabulaire** | **0** | |
| **Total** | **35** | |

Ce que DivNova tire aujourd'hui de ce même cours : 7 notions et 17 exercices, **tous** des QCM, associations ou vrai/faux. L'écart est donc complet. Le moteur de calcul sait faire 7 des 35 types (pages 16, 43, 47 deux fois, 48, 50 deux fois), mais il n'est pas relié au cours et n'accepte qu'un nombre.

### Ce qui bloque, mesuré

| Obstacle | Mesure sur ce cours |
|---|---|
| Titres et exercices retrouvés | 35 exercices sur 35 |
| Mots bien lus | 90,2 % (99,3 % en moyenne sur 136 autres PDF) |
| Mots collés, à cause d'espaces très serrés | 78 |
| Virgule décimale lue « ; » (police mathématique) | 253 nombres |
| Fractions | Numérateur et dénominateur séparés de la phrase |
| Symbole € | Lu « AC » |
| Pied de page pris pour un événement de la chronologie | Corrigé : 50 « événements » avant, 9 après |

*Mesures d'avant l'étape A. Après : 1 virgule fausse, € bien lu, fractions dans leur phrase, sept fois moins de mots collés ([mesures](../benchmarks/MATH_READING.md)).*

**Sans lecture juste des fractions et des virgules, aucun exercice ne peut respecter le cours.** C'est la première étape.

### Un cours peut se tromper

Quatre erreurs trouvées dans ce cours : 38/100 écrit pour 3,8 (p. 20) ; 98 765 cg donnés pour 9,8765 dag au lieu de 98,765 (p. 43) ; le mètre noté « g » (p. 43) ; le dividende et le diviseur tous deux appelés « quotient » (p. 13). Les deux premières sont refusées par le moteur (`rust/math-engine/tests/real_course.rs`), les deux autres ne seraient pas vues. Règles :

- un résultat est toujours recalculé, jamais recopié ;
- quand le cours et le calcul se contredisent, l'élève voit les deux, avec la page ;
- une définition ne peut pas être vérifiée par un calcul : elle est citée, pas garantie.

### Adaptations proposées

```text
PDF → lecture mathématique → compétences du cours (page, méthode, nombres permis)
    → exercice nouveau → réponse de l'élève → correction ligne par ligne → exercice similaire
```

| Partie | Aujourd'hui | À ajouter |
|---|---|---|
| `document-parser` | Texte et repérage des formules | Fractions, exposants, virgules des polices mathématiques, encadrés « Définition », « Méthode », « Exercice » |
| `math-engine` | 28 compétences, réponse en un nombre | Compétences de ce cours ; profil du cours : nombres entiers ou décimaux, taille, négatifs ou non, méthode enseignée |
| Nouveau lien cours → compétences | Absent | Compétence retenue seulement si le cours en donne un titre **et** un exemple ou une méthode ; sinon rien |
| Réponses | Nombre | Expression, étapes, tableau, ordre, demi-droite, graphique, construction |
| Nouveau moteur de géométrie | Absent | Figures en coordonnées, contraintes vérifiées avec une tolérance affichée |
| Application | Champ de nombre | Un écran par format ; clavier mathématique ; photo d'une construction conservée, **non notée** |

### Ce que chaque format permet de vérifier

| Format | Vérification | Limite |
|---|---|---|
| Nombre, expression | Égalité exacte, unité, forme demandée | – |
| Étapes | Chaque ligne doit valoir la précédente ; la première qui ne la vaut pas est montrée | Une étape juste mais inutile est acceptée |
| Équation | Même solution d'une ligne à l'autre | Premier degré d'abord |
| Tableau, ordre, demi-droite | Case par case, place par place | – |
| Graphique à tracer | Points et droite, avec tolérance | – |
| Construction | Longueurs, angles, parallèles, milieux | Le choix des instruments n'est pas jugé |
| Démonstration guidée | Données, propriété du cours, conclusion : chaque lien est vérifié | Propriétés connues du moteur seulement |
| Texte libre, photo | **Aucune note automatique** : solution complète et grille pour se corriger | Dit clairement à l'élève |

### Étapes et critères

Chaque étape : français et anglais, Android 8 et 14, résultats présentés avant la suivante.

| | Étape | Accepté si |
|---|---|---|
| A | Lecture mathématique | Sur 5 cours jamais vus, 95 % des fractions et décimaux relus à la main sont justes. **Non terminée : 97 % puis 81 % des fractions aux deux derniers tirages ([mesures](../benchmarks/MATH_READING.md))** |
| B | Compétences du cours | Aucune compétence absente du cours n'est proposée ; page juste pour toutes |
| C | Expression, étapes, tableau, ordre, demi-droite | Une erreur glissée à une ligne au hasard est située à la bonne ligne, 10 000 fois sur 10 000 |
| D | Graphiques et statistiques | Chaque valeur tracée est relue par un second programme |
| E | Géométrie | 1 000 figures : mesures recalculées à part ; constructions fausses refusées |
| F | Devoir complet | Difficulté croissante, barème, durée ; corrigé entier vérifié |

Les exercices de ce PDF servent de test : aujourd'hui, 20 questions et 3 recherches de chiffres y sont corrigées par le moteur avec les mêmes réponses que l'enseignant.

### Autres matières

| Matière | Exercice propre à la matière | Vérification | État |
|---|---|---|---|
| UML | Trouver, compléter, construire un diagramme | Structure du diagramme | Dans l'application, sujets fournis par DivNova |
| Histoire | Remettre dans l'ordre, dater | Dates du cours | Dans l'application, expérimental |
| Programmation | Écrire un programme | Tests exécutés | À étudier : exécuter du code sur le téléphone est délicat |
| Bases de données | Écrire une requête | Résultat comparé sur une base d'essai | Planifié |
| Physique, chimie | Problème avec unités, équation à équilibrer | Calcul exact, unités, atomes comptés | Planifié |
| Géographie, SVT | Légender une carte ou un schéma | Zones du document | Planifié |
| Droit, philosophie, langues | Cas, plan, texte argumenté | Pas de note automatique : plan, citations et grille | Planifié |

## English

### What a real course shows

Document studied: a complete 82-page course for 11-year-olds, supplied by the maintainer (M. Lenzen, CC BY-NC-ND). Its text is not in the repository. Its 35 exercises ask for: a number, often with a unit and a sentence (13); a table or equalities to complete (5); a figure to draw, complete or read (5); numbers to order (4); a number line (3); a chart to read (2); a movement program (2); every way to write a number (1). **None is a multiple choice or vocabulary question.**

From the same course DivNova draws 7 notions and 17 exercises today, **all** multiple choice, matching or true/false. The calculation engine knows 7 of the 35 types, but it is not linked to the course and accepts only a number.

### What stands in the way, measured

All 35 exercises are found. Only 90.2% of words are read well (99.3% on average on 136 other PDFs): 78 glued words, 253 numbers whose decimal comma is read as a semicolon, fractions cut from their sentence, € read as "AC". (After step A: 1 wrong comma, € right, fractions back in place, seven times fewer glued words, [figures](../benchmarks/MATH_READING.md#english).) **Until fractions and decimals are read properly, no exercise can follow the course.** One defect is fixed: the page footer was taken for events of the timeline (50 before, 9 after).

### A course can be wrong

Four mistakes were found in this one (pages 13, 20, 43 twice). The engine refuses the two that are calculations. So results are always worked out again, never copied; when course and calculation disagree the learner sees both, with the page; a definition cannot be proved by a calculation, so it is quoted, not guaranteed.

### Proposed changes

- **Parser**: fractions, powers, commas of mathematical fonts, "Definition", "Method" and "Exercise" boxes.
- **Course to skills**: a skill is kept only if the course has a heading **and** an example or a method for it. The course also gives the limits: whole or decimal numbers, their size, negatives or not, the method taught.
- **Answers**: expression, steps, table, order, number line, graph, construction, as well as a number.
- **Geometry engine**: figures held as coordinates, constraints checked with a tolerance that is shown.
- **Steps**: each line must equal the one before; the first that does not is shown.
- **Guided proof**: data, property of the course, conclusion, each link checked. **Free text and photos get no automatic mark**: a full solution and a checklist instead.

### Steps and criteria

| | Step | Accepted if |
|---|---|---|
| A | Reading mathematics | On 5 unseen courses, 95% of the fractions and decimals read by hand are right. **Not finished: 97% then 81% of fractions in the last two draws ([figures](../benchmarks/MATH_READING.md#english))** |
| B | Skills of the course | No skill absent from the course; right page for all |
| C | Expression, steps, table, order, number line | A mistake put on a random line is located on that line, 10,000 times out of 10,000 |
| D | Graphs and statistics | Every value drawn is read back by a second program |
| E | Geometry | 1,000 figures measured again separately; wrong constructions refused |
| F | Full homework | Growing difficulty, marks, duration; the whole solution checked |

Today 20 questions and 3 digit searches of this PDF are corrected by the engine with the teacher's own answers (`rust/math-engine/tests/real_course.rs`).
