# Lire les fractions et les décimaux d'un PDF · Reading the fractions and decimals of a PDF

[Français](#français) · [English](#english)

Mesures du 1er janvier 2027. Statut : **expérimental, étape non terminée**.
Measured on 1 January 2027. Status: **experimental, step not finished**.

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
| 6, sources élargies | 116 sur 145 (80 %) | 17 sur 18 | 0 |
| 7, sources élargies | 91 sur 94 (97 %) | 24 sur 26 | 0 |
| 8, Word, fractions longues, exposants | 141 sur 175 (81 %) | non comptés | 1 |

- **L'étape n'est pas terminée.** Un seul tirage sur huit dépasse 95 %, et l'objectif doit être tenu plusieurs fois de suite.
- Les tirages 6 et 7 viennent de 48 dépôts jamais ouverts auparavant : chimie, physique, optique, statistiques, finance, comptabilité, économie, électronique, informatique, collège, lycée, prépa, université. Les pages en allemand, en espagnol et en chinois ont été écartées du compte.
- Le tirage 6 a montré que **toutes les barres de fraction de Word étaient invisibles** pour la bibliothèque PDF. Corrigé après le tirage : sur ces pages déjà vues, la formule de Bayes et 1/√n sont maintenant justes. Mesuré sur d'autres documents au tirage 8.
- Au tirage 5, les 7 fractions manquées viennent toutes d'une page faite avec Word, dont les formules n'ont aucun texte lisible. `pdftotext` ne les lit pas non plus. Les 61 autres sont justes.
- Le tirage 5 est petit, et une de ses pages reprend en partie les exercices d'une page du tirage 4. Son résultat est donc plutôt favorable.
- Un tableau de 600 décimaux est lu exactement comme par `pdftotext`. Il n'est pas compté dans les décimaux, car il écraserait le reste.
- Après ce tirage, seuls les espaces des lignes serrées ont été corrigés ; les fractions des cinq tirages n'ont pas changé.
- Une fraction est comptée juste même si l'exposant posé sur ses parenthèses est perdu (voir les limites).

### Tirage 8 en détail : Word, fractions longues, exposants

35 pages choisies pour leur difficulté dans des dépôts jamais utilisés, lues une fois avec le commit `bbbf3cb`.

| | Fractions justes |
|---|---|
| Documents Word dont les formules ont un texte | 83 sur 87 (95 %) |
| Documents LaTeX | 58 sur 61 (95 %) |
| Une page LaTeX dont la lecture s'est arrêtée au début | 0 sur 27 |

- **Word : trois pages sur dix-neuf n'ont aucun texte dans leurs formules** (un même auteur). Rien n'y est lisible. Elles sont marquées et montrées en image, et ne sont pas dans le taux. 39 des 87 fractions viennent d'une seule page de corrigé, et 72 d'un même auteur : ce résultat doit être confirmé sur d'autres.
- **Fractions longues** (plusieurs signes en haut ou en bas) : environ 70 rencontrées dans les pages lues, 3 fausses. Deux viennent d'une police qui donne « ´ » pour le signe moins, la troisième d'une somme au dénominateur.
- **Page perdue :** un seul signe inconnu arrête toute la page. L'application l'annonce. Cela touche 58 pages sur 6 577 (0,9 %) dans 350 documents tirés au hasard.

Exposants, comptés par programme sur 104 documents, 3 257 exposants en français et en anglais, face à MuPDF :

| Exposant | Écrit en exposant |
|---|---|
| Chiffres, comme x² | 1 177 sur 1 227 (96 %) |
| Signe et chiffres, comme 10⁻³ | 303 sur 305 (99 %) |
| **Sur une parenthèse**, comme (a + b)² | **202 sur 342 (59 %)** |
| **Lettres ou calcul**, comme eˣ ou 2ⁿ⁺¹ | **72 sur 1 383 (5 %)** |

**Les exposants en lettres et ceux posés sur des parenthèses sont donc le premier défaut à corriger.** En attendant, leurs lignes sont marquées douteuses.

### Ce que DivNova fait d'une lecture incertaine

Une ligne est marquée **douteuse** dès qu'elle contient une fraction ou une racine reconstruite, un exposant ou un indice en lettres, une somme, une intégrale, une matrice, un signe sans texte, ou deux morceaux trop proches pour être du texte. Une puissance simple comme x² ne l'est pas.

- **Aucun exercice** ne s'appuie sur une ligne douteuse. Le générateur les écarte, puis une seconde vérification indépendante les refuse.
- **L'image d'origine reste visible.** Partout où le cours est cité, la partie de la page est dessinée depuis le PDF gardé sur l'appareil, sous la phrase, avec « Formule peut-être mal lue ». Dans le lecteur, le texte de la page prévient et l'image complète est à une touche.
- Les formules de Word sans texte, auparavant oubliées en silence, laissent une marque « � » et leur image.

| Première lecture, tirages 6 et 7 | |
|---|---|
| Fractions fausses situées sur une ligne marquée | 31 sur 32 |
| Lignes mal lues **sans** marque | 16 sur 1 645 |
| Cause | Angles et négations surmontés d'un trait, signe ⊕ lu « + », indices perdus |

Après ces tirages, les traits au-dessus des lettres et les indices signalés en blanc sont marqués aussi. L'accent circonflexe d'un angle et le signe ⊕ ne le sont toujours pas.

**Le prix :** sur les 136 vrais PDF, 23 % des lignes des cours français (surtout des mathématiques) et 3 % des lignes anglaises sont marquées. Les exercices passent de 535 à 476 en français et de 453 à 451 en anglais.

### Le reste n'a pas reculé

Mesuré avant la règle ci-dessus.

| 136 vrais PDF | Avant | Après |
|---|---|---|
| Mots identiques à ceux de `pdftotext` | 99,30 % | 99,34 % |
| Notions trouvées (fr / en) | 223 / 241 | 227 / 241 |
| Exercices proposés (fr / en) | 524 / 453 | 535 / 453 |
| Phrases citées retrouvées exactement à la page (fr / en) | 313 sur 328 / 495 sur 508 | 324 sur 335 / 495 sur 508 |
| Temps de lecture, serveur | environ 6 ms par page | environ 6 ms par page |

Quatre cours gagnent de 0,7 à 17 points de mots bien lus, grâce aux accents. Deux perdent 0,4 et 1 point, dans leurs formules.

### Limites

- **Un exposant posé sur de grandes parenthèses se détache** : (2/3)ⁿ devient « (2/3) », avec le n sur une autre ligne. **Le sens change.** Ce défaut n'est pas corrigé. La ligne est marquée douteuse : aucun exercice n'en est tiré et l'image d'origine est montrée.
- Exposants en lettres aplatis (eˣ lu « ex »), matrices, coefficients du binôme, bornes des sommes et intégrales.
- Formules Word sans texte : rien n'est lu, la place est marquée et l'image montrée. Un scan n'est toujours pas lu ; l'application le signale.
- « 10, 200 » peut être un nombre ou une liste : laissé tel quel.

### Refaire

`cargo test -p document-parser` lit cinq documents écrits pour DivNova, en français et en anglais, dont un construit comme ceux de Word ([sources](../../rust/document-parser/tests/fixtures/src)), et compare chaque formule. Les pages tirées au hasard ne sont pas dans le dépôt : leurs droits ne le permettent pas toujours.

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
| 6, wider sources | 116 of 145 (80%) | 17 of 18 | 0 |
| 7, wider sources | 91 of 94 (97%) | 24 of 26 | 0 |
| 8, Word, long fractions, powers | 141 of 175 (81%) | not counted | 1 |

- **The step is not finished.** Only one draw of eight is above 95%, and the target must be held several times in a row.
- Draws 6 and 7 come from 48 repositories never opened before: chemistry, physics, optics, statistics, finance, accounting, economics, electronics, computing, lower and upper secondary, university. Pages in German, Spanish and Chinese were left out of the count.
- Draw 6 showed that **every fraction bar of Word was invisible** to the PDF library. Fixed after the draw: on those pages, now known, Bayes' formula and 1/√n are right. Measured on other documents in draw 8.
- In draw 5 the 7 missed fractions all come from one page made with Word, whose formulas hold no readable text. `pdftotext` cannot read them either. The other 61 are right.
- Draw 5 is small, and one of its pages shares some exercises with a page of draw 4, so its result is on the kind side.
- A table of 600 decimals is read exactly as by `pdftotext`. It is left out of the decimals, since it would drown the rest.
- After this draw only the spaces of squeezed lines were fixed; the fractions of the five draws did not change.
- A fraction counts as right even when the power set on its brackets is lost (see the limits).

### Draw 8 in detail: Word, long fractions, powers

35 pages chosen for their difficulty in repositories never used before, read once with commit `bbbf3cb`.

| | Fractions right |
|---|---|
| Word documents whose formulas have a text | 83 of 87 (95%) |
| LaTeX documents | 58 of 61 (95%) |
| One LaTeX page whose reading stopped at the start | 0 of 27 |

- **Word: three pages of nineteen have no text in their formulas** (one author). Nothing can be read there. They are marked and shown as pictures, and are not in the rate. 39 of the 87 fractions come from a single page of solutions, and 72 from one author: this result needs others to confirm it.
- **Long fractions** (several signs above or below): about 70 met in the pages read, 3 wrong. Two come from a font that gives "´" for the minus sign, the third from a sum in the denominator.
- **Lost page:** a single unknown sign stops the whole page. The app says so. It touches 58 pages of 6,577 (0.9%) in 350 documents drawn at random.

Powers, counted by a program on 104 documents, 3,257 powers in French and English, against MuPDF:

| Power | Written as a power |
|---|---|
| Digits, such as x² | 1,177 of 1,227 (96%) |
| Sign and digits, such as 10⁻³ | 303 of 305 (99%) |
| **On a bracket**, such as (a + b)² | **202 of 342 (59%)** |
| **Letters or a calculation**, such as eˣ or 2ⁿ⁺¹ | **72 of 1,383 (5%)** |

**Powers in letters and powers on brackets are therefore the first defect to fix.** Until then their lines are marked doubtful.

### What DivNova does with an uncertain reading

A line is marked **doubtful** as soon as it holds a rebuilt fraction or root, a power or an index in letters, a sum, an integral, a matrix, a sign without text, or two pieces too close to be text. A plain power such as x² is not.

- **No exercise** rests on a doubtful line. The generator leaves them out, then a second, independent check refuses them.
- **The original picture stays visible.** Wherever the course is quoted, that part of the page is drawn from the PDF kept on the device, under the sentence, with "This formula may be misread". In the reader, the text of the page gives a warning and the whole picture is one tap away.
- Word formulas without text, silently forgotten before, leave a "�" mark and their picture.

| First reading, draws 6 and 7 | |
|---|---|
| Wrong fractions on a marked line | 31 of 32 |
| Misread lines **without** a mark | 16 of 1,645 |
| Cause | Angles and negations with a line above, the sign ⊕ read "+", lost indices |

After these draws, lines above letters and indices given as blanks are marked too. The hat of an angle and the sign ⊕ are still not.

**The price:** on the 136 real PDFs, 23% of the lines of the French courses (mostly mathematics) and 3% of the English lines are marked. Exercises go from 535 to 476 in French and from 453 to 451 in English.

### Nothing else went backwards

Measured before the rule above.

| 136 real PDFs | Before | After |
|---|---|---|
| Words identical to those of `pdftotext` | 99.30% | 99.34% |
| Concepts found (fr / en) | 223 / 241 | 227 / 241 |
| Exercises offered (fr / en) | 524 / 453 | 535 / 453 |
| Quoted sentences found exactly on the page (fr / en) | 313 of 328 / 495 of 508 | 324 of 335 / 495 of 508 |
| Reading time, server | about 6 ms per page | about 6 ms per page |

Four courses gain 0.7 to 17 points of words read well, thanks to accents. Two lose 0.4 and 1 point, inside their formulas.

### Limits

- **A power set on large brackets comes off**: (2/3)ⁿ becomes "(2/3)", with the n on another line. **The meaning changes.** This defect is not fixed. The line is marked doubtful: no exercise is drawn from it and the original picture is shown.
- Letter powers are flattened (eˣ read "ex"); matrices, binomial coefficients, bounds of sums and integrals.
- Word formulas without text: nothing is read, the place is marked and the picture shown. A scan is still not read; the app says so.
- "10, 200" may be one number or a list: left as it is.

### Do it again

`cargo test -p document-parser` reads five documents written for DivNova, in French and English, one of them built the way Word does ([sources](../../rust/document-parser/tests/fixtures/src)), and compares every formula. The pages drawn at random are not in the repository: their rights do not always allow it.
