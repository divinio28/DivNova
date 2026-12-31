# Reconnaissance de la matière

31 décembre 2026, version 2. Quinze matières, français et anglais, sans modèle d'IA : `rust/divcore/src/subject.rs`. La première version et ses résultats sont dans [l'historique](#première-version).

**L'objectif de 90 % de réponses justes n'est pas atteint.** Celui de moins de 5 % d'erreurs l'est sur les cours et chapitres récents (déjà vus pendant la mise au point), pas sur les livres anciens. Le nombre d'erreurs a nettement baissé, en échange de plus de « Matière non identifiée ».

## Comment ça marche

Chaque matière a une liste de mots caractéristiques dans chaque langue (`subject_fr.txt`, `subject_en.txt`). Un mot courant compte peu, le nom de la matière compte beaucoup, un mot partagé par plusieurs matières est divisé entre elles. Les dates passées soutiennent l'histoire. Le titre du cours tranche un doute, à condition que le texte le confirme.

La réponse est **« Matière non identifiée »** quand trop peu de mots parlent, ou quand la deuxième matière est trop proche. Sinon, la confiance est « moyenne » ou « élevée ». L'application montre les mots repérés, propose les trois matières les plus probables et laisse l'élève choisir. Son choix l'emporte toujours.

## Ce qui a changé dans la version 2

1. **Matières voisines.** Quand les deux premières matières sont souvent confondues (psychologie et biologie, finance et comptabilité, électronique et physique…), l'écart exigé passe de 1,5 à 2,2. En dessous, l'application demande.
2. **Vocabulaire corrigé** à partir des erreurs : neurosciences en biologie, états financiers partagés entre gestion et comptabilité, plus de mots pour l'agriculture, la littérature et la technique.
3. **Cours longs lus partie par partie.** Un livre entier rencontre les mots de toutes les matières. Chaque partie de 1 500 mots parle maintenant pour la matière qu'elle soutient le mieux.
4. **« Confiance élevée »** demande un écart de 2,5 au lieu de 1,8.

Une pondération apprise automatiquement a aussi été essayée, chaque source étant jugée sans avoir été vue. Elle faisait **moins bien** que le vocabulaire écrit à la main : 55 % contre 82 % de bonnes premières réponses sur les chapitres français, 61 % contre 80 % en anglais. Elle n'a pas été gardée.

## Résultats

Justes / non identifiés / faux. Les textes sont de vrais cours libres et des livres du domaine public. Le titre n'est **pas** donné au moteur, sauf dans la dernière ligne.

### Textes jamais vus

Mesures faites une seule fois, vocabulaire figé.

| | Français | Anglais |
|---|---|---|
| **Série 4**, toutes matières, livres surtout anciens. Cours entiers | 14 / 4 / 5 sur 23 | 47 / 9 / 3 sur 59 |
| Chapitres de 1 500 mots | 45 / 37 / 6 sur 88 | 104 / 113 / 13 sur 230 |
| Passages de 250 mots | 24 / 53 / 12 sur 89 | 79 / 146 / 11 sur 236 |
| **Série 5**, matières peu vérifiées. Cours entiers | 3 / 3 / 2 sur 8 | 17 / 1 / 4 sur 22 |
| Chapitres de 1 500 mots | 6 / 20 / 5 sur 31 | 50 / 29 / 9 sur 88 |
| Passages de 250 mots | 4 / 25 / 3 sur 32 | 29 / 52 / 7 sur 88 |

Après la série 4, le vocabulaire a été élargi. Après la série 5, l'écart de 2,2 a été étendu aux cours longs. Les résultats finaux sont dans le tableau suivant ; ils sont donc un peu optimistes.

### Avant et après, sur les mêmes textes

| Textes | Français : avant → après | Anglais : avant → après |
|---|---|---|
| Cours entiers récents (séries 1 à 3) | 27 / 2 / 1 → **27 / 2 / 1** sur 30 | 37 / 3 / 0 → **39 / 1 / 0** sur 40 |
| Chapitres récents (séries 1 à 3) | 212 / 41 / 17 → **202 / 55 / 13** sur 270 | 262 / 52 / 24 → **241 / 84 / 13** sur 338 |
| Livres entiers (séries 4 et 5) | 16 / 11 / 4 → **17 / 10 / 4** sur 31 | 41 / 32 / 8 → **62 / 15 / 4** sur 81 |
| Chapitres de livres | 60 / 42 / 17 → **50 / 62 / 7** sur 119 | 164 / 114 / 40 → **164 / 133 / 21** sur 318 |
| Passages de 250 mots | 30 / 75 / 16 → **31 / 78 / 12** sur 121 | 112 / 180 / 32 → **120 / 185 / 19** sur 324 |
| Recettes de cuisine prises à tort pour un cours | (non mesuré) | 3 → **7** sur 441 |

### Les matières proches demandées

Soixante chapitres de chaque livre, déjà vus pendant la correction.

| Confusion affirmée | Avant | Après |
|---|---|---|
| Neurosciences ↔ psychologie | 8 sur 120 | 5 sur 120 |
| Finance ↔ comptabilité | 15 sur 120 | 11 sur 120 |

La finance et la comptabilité restent difficiles : un chapitre de finance qui explique le bilan parle vraiment de comptabilité.

### Avec le titre, comme dans l'application

Livres entiers des séries 4 et 5, titre donné : 19 justes, 8 non identifiés, 4 faux sur 31 en français ; 68 justes, 8 non identifiés, 5 faux sur 81 en anglais.

### Littérature et agriculture

| Cours entiers des séries 4 et 5, version finale | Français | Anglais |
|---|---|---|
| Agriculture | 2 / 2 / 1 sur 5 | 16 / 0 / 0 sur 16 |
| Littérature | 4 / 5 / 1 sur 10 | 13 / 3 / 0 sur 16 |

## Cas difficiles

- **Un sujet raconté par son histoire** : l'histoire des légumes, une vie de Corneille, l'économie du Japon impérial. L'histoire l'emporte.
- **Un outil prend la place du sujet** : dessin industriel classé en mathématiques, statistiques pour sociologues aussi, droit de l'informatique en informatique.
- **Psychologie française ancienne** : son vocabulaire est celui de la philosophie.
- **Passages de 250 mots** : environ un quart sont reconnus en français, un tiers en anglais. Une page isolée parle souvent d'autre chose que de sa matière.
- **École primaire** : vocabulaire simple, donc souvent « non identifiée ».

## Limites de la mesure

- Agriculture en français : cinq textes seulement, dont quatre livres anciens.
- Les livres des séries 4 et 5 sont surtout anciens. Leur langue diffère de celle d'un cours actuel.
- Ils ont été choisis d'après leur titre. Quelques étiquettes sont discutables : une « théorie mécanique des tempêtes », comptée en technologie, parle de physique. Elles ont été laissées.
- Les cours anglais récents viennent surtout d'un seul éditeur, OpenStax.
- Aucun essai avec les cours réels d'un élève.

## Refaire la mesure

Cloner les dépôts de `scripts/subjects/sources*.tsv` à la version indiquée, dans des dossiers `auteur_depot`, puis :

```bash
python3 scripts/subjects/extract.py CLONES SORTIE scripts/subjects/sources_3.tsv --scripts
python3 scripts/subjects/passages.py CLONES SORTIE scripts/subjects/sources_4.tsv --scripts
cd rust && cargo run --release -p divcore --example subjects -- SORTIE/courses --errors
```

`extract.py` sert aux séries 1 à 3 : `SORTIE/tuning` et `SORTIE/test` s'additionnent pour les séries 2 et 3, la série 1 utilise seulement `test`. `passages.py` sert aux séries 4 et 5. L'option `--titles` donne le nom du fichier comme titre.

## Première version

Mesures du matin du 31 décembre, à la première lecture de chaque série de chapitres :

| Série | Français | Anglais |
|---|---|---|
| 1, premier vocabulaire | 51 / 11 / 9 sur 71 | 71 / 11 / 6 sur 88 |
| 2, vocabulaire élargi | 94 / 40 / 4 sur 138 | 152 / 18 / 13 sur 183 |
| 3, vocabulaire figé | 44 / 9 / 8 sur 61 | 43 / 10 / 14 sur 67 |

Cours entiers de la série 3, écart ramené à 1,5 ensuite : 15 / 1 / 1 sur 17 en français, 6 / 1 / 0 sur 7 en anglais.
