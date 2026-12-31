# Reconnaissance de la matière

31 décembre 2026. Quinze matières, français et anglais, sans modèle d'IA : `rust/divcore/src/subject.rs`.

## Comment ça marche

Chaque matière a une liste de mots caractéristiques dans chaque langue (`subject_fr.txt`, `subject_en.txt`). Un mot courant compte peu, le nom de la matière compte beaucoup, un mot partagé par plusieurs matières est divisé entre elles. Les dates passées soutiennent l'histoire. Le titre du cours tranche un doute, à condition que le texte le confirme.

La réponse est **« Matière non identifiée »** quand trop peu de mots parlent, ou quand la deuxième matière est trop proche. Sinon, la confiance est « moyenne » ou « élevée ». L'application montre les mots repérés, propose les trois matières les plus probables et laisse l'élève choisir. Son choix l'emporte toujours.

## Mesure

De vrais cours libres, écrits par d'autres, sont découpés par `scripts/subjects/extract.py`. Le dépôt garde leur adresse et leur version, pas leurs textes. Le titre n'est **pas** donné au moteur, ce qui rend la mesure plus sévère que l'usage réel.

### Résultat à retenir : cours jamais vus, vocabulaire figé (série 3)

| | Français | Anglais |
|---|---|---|
| **Cours entiers** : justes | 15 sur 17 (88 %) | 6 sur 7 (86 %) |
| non identifiés / faux | 1 / 1 | 1 / 0 |
| **Chapitres isolés** : justes | 42 sur 61 (69 %) | 43 sur 67 (64 %) |
| non identifiés / faux | 13 / 6 | 14 / 10 |

**L'objectif de 90 % de réponses justes et moins de 5 % d'erreurs n'est pas atteint.** Les cours entiers s'en approchent, sur un petit échantillon. Un chapitre isolé reste difficile.

Le seuil d'écart entre les deux premières matières a été relevé de 1,3 à 1,5 **après** cette mesure, pour réduire les erreurs. Avec l'ancien seuil : cours entiers 15 justes et 2 faux en français, 6 justes et 0 faux en anglais ; chapitres 44 justes et 8 faux, 43 justes et 14 faux.

### Toutes les séries, à leur première mesure

| Série, chapitres | Français : justes / non identifiés / faux | Anglais : justes / non identifiés / faux |
|---|---|---|
| 1, premier vocabulaire | 51 / 11 / 9 sur 71 | 71 / 11 / 6 sur 88 |
| 2, vocabulaire élargi | 94 / 40 / 4 sur 138 | 152 / 18 / 13 sur 183 |
| 3, vocabulaire figé | 44 / 9 / 8 sur 61 | 43 / 10 / 14 sur 67 |

Après chaque série, ses erreurs ont servi à corriger le vocabulaire : elle n'est plus « jamais vue ». La série suivante vient d'autres cours. Les séries n'ont pas la même difficulté et ne se comparent pas entre elles.

### Autres mesures

| Vérification | Français | Anglais |
|---|---|---|
| Cours entiers des séries 1 et 2 (**optimiste** : ils ont servi à corriger) | 12 justes, 1 non identifié sur 13 | 31 justes, 2 non identifiés sur 33 |
| Bonne matière parmi les trois proposées, chapitres des trois séries (même réserve) | 95 % de 270 | 98 % de 338 |
| Textes courts écrits avant le vocabulaire | 8 sur 8 | 4 sur 4 |
| Recette, lettre, règlement : non identifiés | 3 sur 3 | 3 sur 3 |

## Où cela échoue

- **Matières voisines** : neurosciences et psychologie, gestion des équipes et psychologie, finance et comptabilité, électronique et physique.
- **Un outil prend la place du sujet** : un cours de statistiques pour sociologues est classé en mathématiques, un cours de droit de l'informatique en informatique.
- **Un chapitre qui parle d'autre chose** : l'agriculture dans un manuel de sociologie.
- **École primaire** : vocabulaire simple, donc souvent « non identifiée ».

## Limites de la mesure

- Littérature, agriculture et langue anglaise écrite par d'autres auteurs : trop peu ou pas de cours libres trouvés. Ces matières ne sont vérifiées que par des textes courts.
- Les cours anglais viennent surtout d'un seul éditeur, OpenStax.
- Certains cours portent une étiquette discutable : dans la série 1, un cours d'« histoire-géographie » contenait des chapitres de géographie comptés comme de l'histoire. Ils ont été laissés comme des erreurs.
- Aucun essai avec les cours réels d'un élève.

## Refaire la mesure

Cloner les dépôts de `scripts/subjects/sources*.tsv` à la version indiquée, dans des dossiers `auteur_depot`, puis :

```bash
python3 scripts/subjects/extract.py CLONES SORTIE scripts/subjects/sources_3.tsv --scripts
cd rust && cargo run --release -p divcore --example subjects -- SORTIE/test/documents --errors
```

`SORTIE/tuning` et `SORTIE/test` s'additionnent pour les séries 2 et 3. La série 1 utilise seulement `test`.
