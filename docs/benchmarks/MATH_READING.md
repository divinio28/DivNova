# Lire les fractions et les décimaux d'un PDF · Reading the fractions and decimals of a PDF

[Français](#français) · [English](#english)

Mesures du 1er janvier 2027. Statut : **expérimental, objectif de 95 % non atteint**.
Measured on 1 January 2027. Status: **experimental, 95% target not reached**.

## Français

### Ce qui change

Un PDF ne dit pas « trois quarts » : il dessine un 3, un trait et un 4. Ces morceaux partaient sur trois lignes. DivNova cherche maintenant le trait, lit ce qui est au-dessus et au-dessous, et remet la fraction dans sa phrase : `3/4`, `(2x + 1)/(x − 3)`, `(−b + √∆)/(2a)`.

| Sur le cours de 6e fourni (82 pages) | Avant | Après |
|---|---|---|
| Mots de 4 lettres ou plus retrouvés par `pdftotext` | 96,2 % | 99,0 % |
| Mots collés | 261 | 34 |
| Virgules décimales lues « ; » | 253 | 1 |
| Symbole € | Lu « AC » | Lu « € » |

L'[étude](../research/EXERCISE_FORMATS.md) donnait 90,2 % et 78 mots collés avec un autre comptage : les deux mesures ne se comparent pas.

### Mesure sur des pages jamais vues

Pages tirées au hasard dans des cours publics : mathématiques, physique, électricité, mécanique, statistiques, économie, du lycée au master, en français et en anglais. Le programme est figé, lit une fois, puis chaque fraction est comparée à l'image de la page. Après chaque tirage les défauts sont corrigés et un nouveau tirage est fait : **seule la première lecture compte**.

| Tirage | Fractions justes et à leur place | Décimaux justes | Fausses fractions |
|---|---|---|---|
| 1 | 38 sur 44 (86 %) | 35 sur 37 | non comptées |
| 2, niveau master | 80 sur 99 (81 %) | 4 sur 5 | non comptées |
| 3 | 83 sur 93 (89 %) | 15 sur 17 | 1 |
| 4 | 67 sur 77 (87 %) | aucun hors tableau | 3 |
| 5 | 61 sur 68 (90 %) | 20 sur 20 | 0 |

- **L'objectif était 95 %. Il n'est pas atteint.**
- Au tirage 5, les 7 fractions manquées viennent toutes d'une page faite avec Word, dont les formules n'ont aucun texte lisible. `pdftotext` ne les lit pas non plus. Les 61 autres sont justes.
- Le tirage 5 est petit, et une de ses pages reprend en partie les exercices d'une page du tirage 4. Son résultat est donc plutôt favorable.
- Un tableau de 600 décimaux est lu exactement comme par `pdftotext`. Il n'est pas compté dans les décimaux, car il écraserait le reste.
- Après ce tirage, seuls les espaces des lignes serrées ont été corrigés ; les fractions des cinq tirages n'ont pas changé.
- Une fraction est comptée juste même si l'exposant posé sur ses parenthèses est perdu (voir les limites).

### Le reste n'a pas reculé

| 136 vrais PDF | Avant | Après |
|---|---|---|
| Mots identiques à ceux de `pdftotext` | 99,30 % | 99,34 % |
| Notions trouvées (fr / en) | 223 / 241 | 227 / 241 |
| Exercices proposés (fr / en) | 524 / 453 | 535 / 453 |
| Phrases citées retrouvées exactement à la page (fr / en) | 313 sur 328 / 495 sur 508 | 324 sur 335 / 495 sur 508 |
| Temps de lecture, serveur | environ 6 ms par page | environ 6 ms par page |

Quatre cours gagnent de 0,7 à 17 points de mots bien lus, grâce aux accents. Deux perdent 0,4 et 1 point, dans leurs formules.

### Limites

- **Un exposant posé sur de grandes parenthèses se détache** : (2/3)ⁿ devient « (2/3) », avec le n sur une autre ligne. Le sens change. Une formule lue ne doit donc pas encore servir à fabriquer un exercice sans contrôle.
- Exposants en lettres aplatis (eˣ lu « ex »), matrices, coefficients du binôme, bornes des sommes et intégrales.
- Formules Word sans texte, et scans : rien n'est lu, et l'application ne le dit pas encore.
- « 10, 200 » peut être un nombre ou une liste : laissé tel quel.

### Refaire

`cargo test -p document-parser` lit deux cours écrits pour DivNova, un par langue ([sources](../../rust/document-parser/tests/fixtures/src)), et compare chaque formule. Les pages tirées au hasard ne sont pas dans le dépôt : leurs droits ne le permettent pas toujours.

## English

### What changes

A PDF does not say "three quarters": it draws a 3, a line and a 4. These pieces used to end up on three lines. DivNova now looks for the bar, reads what is above and below it, and puts the fraction back in its sentence: `3/4`, `(2x + 1)/(x − 3)`, `(−b + √∆)/(2a)`.

On the supplied sixth-grade course (82 pages), words of 4 letters or more that `pdftotext` also finds go from 96.2% to 99.0%, glued words from 261 to 34, decimal commas read as ";" from 253 to 1, and € is read as €. The [study](../research/EXERCISE_FORMATS.md#english) gave 90.2% and 78 glued words with another count: the two cannot be compared.

### Measured on unseen pages

Pages are drawn at random from public courses: mathematics, physics, electricity, mechanics, statistics, economics, from upper secondary to master level, in French and English. The program is frozen, reads once, and every fraction is compared with the picture of the page. Defects are then fixed and new pages drawn: **only the first reading counts**.

| Draw | Fractions right and in place | Decimals right | False fractions |
|---|---|---|---|
| 1 | 38 of 44 (86%) | 35 of 37 | not counted |
| 2, master level | 80 of 99 (81%) | 4 of 5 | not counted |
| 3 | 83 of 93 (89%) | 15 of 17 | 1 |
| 4 | 67 of 77 (87%) | none outside a table | 3 |
| 5 | 61 of 68 (90%) | 20 of 20 | 0 |

- **The target was 95%. It is not reached.**
- In draw 5 the 7 missed fractions all come from one page made with Word, whose formulas hold no readable text. `pdftotext` cannot read them either. The other 61 are right.
- Draw 5 is small, and one of its pages shares some exercises with a page of draw 4, so its result is on the kind side.
- A table of 600 decimals is read exactly as by `pdftotext`. It is left out of the decimals, since it would drown the rest.
- After this draw only the spaces of squeezed lines were fixed; the fractions of the five draws did not change.
- A fraction counts as right even when the power set on its brackets is lost (see the limits).

### Nothing else went backwards

| 136 real PDFs | Before | After |
|---|---|---|
| Words identical to those of `pdftotext` | 99.30% | 99.34% |
| Concepts found (fr / en) | 223 / 241 | 227 / 241 |
| Exercises offered (fr / en) | 524 / 453 | 535 / 453 |
| Quoted sentences found exactly on the page (fr / en) | 313 of 328 / 495 of 508 | 324 of 335 / 495 of 508 |
| Reading time, server | about 6 ms per page | about 6 ms per page |

Four courses gain 0.7 to 17 points of words read well, thanks to accents. Two lose 0.4 and 1 point, inside their formulas.

### Limits

- **A power set on large brackets comes off**: (2/3)ⁿ becomes "(2/3)", with the n on another line. The meaning changes, so a formula read this way must not yet make an exercise without a check.
- Letter powers are flattened (eˣ read "ex"); matrices, binomial coefficients, bounds of sums and integrals.
- Word formulas without text, and scans: nothing is read, and the app does not say so yet.
- "10, 200" may be one number or a list: left as it is.

### Do it again

`cargo test -p document-parser` reads two courses written for DivNova, one per language ([sources](../../rust/document-parser/tests/fixtures/src)), and compares every formula. The pages drawn at random are not in the repository: their rights do not always allow it.
