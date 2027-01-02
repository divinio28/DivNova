# Tests et limites

Mesures du 30 décembre 2026, sur un serveur Linux x86-64 (2 cœurs), Rust 1.100.1. Complété le 31 décembre. Les essais Android ont été faits par la CI sur émulateur. **Aucune mesure de temps ou de mémoire n'a été faite sur un vrai téléphone.**

## Résultats

| Vérification | Résultat |
|---|---|
| `cargo fmt --check`, `cargo clippy -D warnings` | Aucun défaut |
| Tests Rust | 197 réussis sur 197 (1er janvier 2027), dont 17 avec des fichiers hostiles |
| Tests Kotlin sur la vraie bibliothèque Rust (JVM) | 34 réussis sur 34 |
| Tests Kotlin des données : historique, identités, fichiers après interruption | 13 réussis sur 13 |
| PDF piégés de l'audit, 47 et 237 Ko | Refusés, moins de 50 Mo de mémoire ([mesures](PDF_LIMITS.md)) |
| 3 232 vrais PDF relus avant et après les limites | Aucun refusé, 3 224 identiques, 8 presque tous mieux lus |
| Tests Python : corpus, barème, reprise LoRA à blanc, verrou de l'entraînement, petit modèle | 17 réussis sur 17 |
| Leçon ou exercices d'un cours de 600 définitions | 0,06 s |
| 300 PDF abîmés volontairement | Aucun plantage ; 91 lus, 209 refusés avec une erreur |
| Cours texte de 300 pages (6 000 phrases) | Lecture 4 ms, analyse 225 ms |
| Lecture d'un PDF simple | Environ 6 ms par page |
| Fractions lues sur des pages jamais vues | 97 % puis 81 % aux deux derniers tirages, **étape non terminée** ([huit tirages](benchmarks/MATH_READING.md)) |
| Bibliothèque Rust (x86-64, optimisée) | 2,7 Mo |
| `cargo audit` | Aucune vulnérabilité connue, 2 dépendances indirectes non maintenues |
| Contraste des couleurs | 6,7:1 au minimum parmi les paires contrôlées (4,5:1 exigé par WCAG AA) |

### Exercices des documents (2 janvier 2027)

Code testé : `b68fa58`, [exécution 53217568858](https://github.com/divinio28/DivNova/actions/runs/53217568858), réussie sur Android 14 et Android 8 : 37 parcours, 8 essais des données et 6 étapes de redémarrage sur chacun.

**Un échec conservé** : [53214951419](https://github.com/divinio28/DivNova/actions/runs/53214951419), `d89f6c0`, Android 14. Deux parcours touchaient « Vérifier » pendant que le clavier s'ouvrait et déplaçait la page. Les essais ferment maintenant le clavier avant, comme un élève ; l'application n'a pas changé.

Variantes calculées, `f1c2155`, [exécution 53225245701](https://github.com/divinio28/DivNova/actions/runs/53225245701) : réussie sur Android 14 et 8, français et anglais. 235 tests Rust et 38 tests Kotlin du moteur réussis.

### Contrat commun et UML (2 janvier 2027)

Code testé : `983557d`, [exécution 53211375770](https://github.com/divinio28/DivNova/actions/runs/53211375770).

| Vérification | Android 14 | Android 8 |
|---|---|---|
| Parcours de l'application, français et anglais | 31 réussis sur 31 | 31 réussis sur 31 |
| Données | 8 réussis sur 8 | 8 réussis sur 8 |
| Arrêt complet puis réouverture, réponses UML comprises | 8 étapes sur 8 | 8 étapes sur 8 |

 Six écrans UML relus à l'œil : aucun défaut vu. 211 tests Rust, 36 tests Kotlin du moteur et 15 des données réussis.

**Un échec conservé** : [53208700005](https://github.com/divinio28/DivNova/actions/runs/53208700005), `fe51539`. L'essai de redémarrage supposait qu'un exercice UML ne travaille qu'une compétence ; le deuxième en travaillait trois. Les données étaient bien gardées. L'essai compare maintenant tout ce qui était enregistré.

**Fichiers abîmés** : 6 400 fichiers modifiés au hasard, aucun arrêt, 1,3 s et 23 Mo au plus. **Règle de choix unique** : sur 414 vrais PDF, autant de cours suivis (91), de révisions (611) et d'anomalies (0) qu'avec l'ancienne.

### Fondations : fichiers hostiles et données de l'élève (1er janvier 2027)

Code testé : `a8cbf64`, [exécution 53163932349](https://github.com/divinio28/DivNova/actions/runs/53163932349).

| Vérification | Android 14 | Android 8 |
|---|---|---|
| Parcours de l'application, français et anglais | 33 réussis sur 33 | 33 réussis sur 33 |
| Données : mises à jour, changement de nom, suppression, interruption | 8 réussis sur 8 | 8 réussis sur 8 |
| Arrêt complet puis réouverture : réponses, document, image des formules | 8 étapes sur 8 | 8 étapes sur 8 |
| Installation et démarrage de l'APK debug | Réussi | Réussi |

- **PDF piégés** : les deux fichiers de l'audit sont refusés avec un message clair, rien ne reste, et un cours s'importe ensuite normalement.
- **Import long annulé** : la bibliothèque revient, sans cours ni fichier restant.
- **Base version 5** : anciennes réponses, niveau et matière choisie conservés, même pour une notion écrite sous une autre forme ou disparue du cours.
- **Notions toutes renommées** : même progression, même historique, mêmes révisions.
- **Suppression qui échoue en chemin** : rien n'est perdu. Reprise après interruption : bibliothèque remise en ordre.
- **Relecture à l'œil** de six écrans : refus, import, formules avant et après redémarrage, progression. Aucun défaut vu.

L'APK debug (20,8 Mo) est gardé dans cette exécution jusqu'au 8 janvier 2027. APK release non signés, jamais exécutés : 6,7 Mo (arm64), 6,3 (armv7), 15,8 (universel).

### Calcul, chronologie et progression sur émulateur (1er janvier 2027)

| Vérification | Android 14 | Android 8 |
|---|---|---|
| Tous les parcours, français et anglais, [exécution 53117653913](https://github.com/divinio28/DivNova/actions/runs/53117653913) | 23 réussis sur 23 | 23 réussis sur 23 |
| Arrêt complet puis réouverture, réponses de calcul et de chronologie gardées, français et anglais | Réussi | Réussi |
| Installation et démarrage de l'APK debug | Réussi | Réussi |

Code testé : `9d6174f`, avec la lecture des fractions. L'APK debug de cette exécution (20,5 Mo) est gardé comme artefact GitHub Actions jusqu'au 8 janvier 2027. L'exécution précédente ([53063325241](https://github.com/divinio28/DivNova/actions/runs/53063325241), `1b13365`) avait réussi aussi, après trois échecs conservés plus bas.

**Formules douteuses et image d'origine :** premiers parcours réussis sur Android 14 et 8, en français et en anglais, 25 tests sur chaque version ([exécution 53147559987](https://github.com/divinio28/DivNova/actions/runs/53147559987), `bbbf3cb`).

**Deux échecs conservés.** Les tests plus stricts ajoutés ensuite ne compilaient pas, donc aucun test d'écran n'a tourné :
- [53150550842](https://github.com/divinio28/DivNova/actions/runs/53150550842), `5c080b8` : type d'une liste non déduit ;
- [53152311561](https://github.com/divinio28/DivNova/actions/runs/53152311561), `7e3e273` : `FormulaFlowTest.kt` utilisait `proof`, une extension de `core:engine`, sans l'importer. L'import manquant est ajouté ; aucun contrôle n'est retiré. Le corps de ce test est désormais compilé aussi hors de la CI avant l'envoi.

**Relecture à l'œil** de ces écrans dans les deux langues. Elle a trouvé quatre défauts, corrigés : un écart de 4,4 milliards d'années affiché « 88 532 704 ans », la question suivante cachée par l'ancienne position de défilement, l'exemple résolu identique à l'exercice similaire, la correction cachée par le clavier.

### Android (CI, 31 décembre 2026)

| Vérification | Résultat |
|---|---|
| Compilation Rust pour arm64, armv7 et x86-64, alignement 16 Ko | Réussie |
| `testDebugUnitTest`, `lintDebug`, `assembleDebug`, `assembleRelease` | Réussis |
| Tests sur émulateur Android 14 et Android 8 | 16 sur 16 pour chacun ([exécution 53021820681](https://github.com/divinio28/DivNova/actions/runs/53021820681)) |
| Arrêt complet de l'application puis réouverture, en français et en anglais | Langue, matière corrigée et réponse conservées sur les deux versions |
| APK release non signé, arm64 / armv7 / universel | 4,8 / 4,0 / 10,1 Mo |

Ils suivent un élève avec de vrais PDF : import, plan, leçon, réponse à une question, page citée, cinq exercices, résultat, erreurs retrouvées, notions, recherche, renommage, suppression. Un autre vérifie que la mise à jour conserve les cours. Trois suivent la matière : reconnue en français et en anglais, mise en doute, corrigée, gardée après une nouvelle analyse. Deux suivent la progression, avec l'interface en français puis en anglais : diagnostic, résultat, séance, historique, une matière qui avance sans l'autre. Les autres parcours utilisent l'interface en anglais.

**Relecture à l'œil** des captures d'écran de la matière et de la progression, dans les deux langues et sur les deux versions. Elle a trouvé ce que les tests ne voyaient pas : une séance qui annonçait une explication sans la montrer, une couleur presque invisible, des accords et des guillemets fautifs, un intitulé trompeur. Tout est corrigé.

L'essai sur Android 8 a révélé un plantage du moteur, corrigé par l'option `java_8_compatible` d'UniFFI.

### Exercices

| Vérification | Résultat |
|---|---|
| Tous les exercices de 6 cours, avec 25 tirages chacun | Phrase exacte, page existante, aucune anomalie |
| Exercices falsifiés volontairement (plus de 60) | Tous détectés |
| Sujet d'examen sans définition | Aucun exercice inventé |
| 2 cours jamais vus par le moteur, 58 exercices relus à la main | Aucune mauvaise réponse, aucune question à double sens |

La relecture a été faite sur des cours courts et bien écrits. Un cours confus ou mal extrait donnera moins d'exercices et peut encore produire une question maladroite.

### Progression

| Vérification | Résultat |
|---|---|
| Tests du moteur, élèves simulés en français et en anglais | Réussis : diagnostic réparti, difficulté qui suit, notion nouvelle expliquée d'abord, erreur qui revient plus facile, révision à temps |
| Même question répétée dix fois en une minute | Aucun niveau gagné |
| Choix de l'exercice suivant, long cours de 134 notions, sur serveur | 47 ms |
| Mise à jour de la base, versions 1 à 6 | Réponses conservées |

**Les élèves sont simulés.** Le moteur a été essayé sur [136 vrais PDF](benchmarks/PROGRESSION_REAL_PDF.md), l'application sur deux, dans les émulateurs. Rien ne prouve encore que ces règles font mieux apprendre : il faut des essais avec de vrais élèves.

### Diagrammes de classes

| Vérification | Résultat |
|---|---|
| Tests du moteur | 16 réussis sur 16 |
| 323 diagrammes valides tirés au hasard, 12 classes au plus | 310 dessinés, 13 refusés car leurs textes se seraient recouverts |
| Géométrie de chaque dessin | Aucune classe ne se recouvre, aucun lien ne traverse une classe, aucun texte n'en cache un autre |
| 60 erreurs introduites exprès | Toutes retrouvées, et montrées sur le dessin |
| 6 sujets dans les deux langues | Valides, dessinables, même structure en français et en anglais |
| « Trouver l'erreur », 240 exercices | Un seul élément faux chacun, toujours expliqué |
| « Compléter », 240 exercices et 15 360 combinaisons | Une seule combinaison acceptée par exercice |
| « Construire », 12 exercices | Bonne réponse acceptée dans tous les ordres, chaque lien oublié signalé |
| Lecture de l'export par un outil extérieur, Mermaid 13.0.0 | Diagramme d'exemple accepté, version abîmée refusée |
| Relecture à l'œil | 2 dessins |
| Parcours dans l'application, français puis anglais, Android 8 et 14 | Trouver (six exercices de suite), compléter, construire, lien refusé, correction, bon diagramme : réussi |

La largeur des textes est estimée, car la police du téléphone n'est pas connue du moteur. **L'aspect de l'écran n'a pas été relu à l'œil**, et le toucher n'a été essayé que par des tests automatiques. Les réponses à ces exercices ne sont pas encore enregistrées dans la progression.

### Matières

24 petits cours, 12 matières, deux langues : 21 définitions attendues sur 33 trouvées dans chaque langue à la première mesure, 33 sur 33 après correction. Détail et prudence : [audit](research/AUDIT_SUBJECTS.md).

### Matière du cours

Sur des livres et cours entiers jamais vus : 17 justes sur 31 en français, 64 sur 81 en anglais. L'objectif de 90 % n'est pas atteint. Méthode, comparaison avant et après, cas difficiles : [SUBJECT_RECOGNITION.md](benchmarks/SUBJECT_RECOGNITION.md).

### Essai à la main sur un téléphone (31 décembre 2026)

Bonnes réponses, corrections, résultat et numéros de page affichés. Un dictionnaire n'a donné aucun exercice, comme prévu. **Échec constaté :** dans un livret d'examens, « Texte Marthe : Samedi prochain… » et « Infirmier : Pour lutter contre… » étaient pris pour des définitions. Corrigé et testé ; la correction n'a pas encore été vérifiée sur ce livret.

### Échecs conservés

| Date | Échec | Suite |
|---|---|---|
| 31 décembre 2026 | Expérience 001 : pas mieux que recopier la source sur les phrases réelles scellées | [Analyse](reports/ERROR_ANALYSIS.md), puis 002 |
| 31 décembre 2026 | Test Android 14 `aLearnerUnderstandsAndPractises`, [exécution 52868715042](https://github.com/divinio28/DivNova/actions/runs/52868715042) : l'écran était construit hors du fil principal quand les préférences arrivaient d'un fil du disque | Défaut intermittent, corrigé dans `MainActivity` |
| 31 décembre 2026 | Test Android 14 `aLearnerCorrectsTheSubjectAndItIsKept`, trois exécutions, dont [52944012382](https://github.com/divinio28/DivNova/actions/runs/52944012382) : le geste du test touchait la matière au lieu du titre du cours | Test corrigé, application inchangée |
| 31 décembre 2026 | [Exécution 52946151835](https://github.com/divinio28/DivNova/actions/runs/52946151835) : l'émulateur Android 8 n'a jamais démarré | Attente limitée à 15 minutes, puis relance réussie |
| 1er janvier 2027 | Exécutions [53049783235](https://github.com/divinio28/DivNova/actions/runs/53049783235) et [53050875530](https://github.com/divinio28/DivNova/actions/runs/53050875530) : l'application ne compilait pas après le déplacement de la base de données | Corrigé |
| 1er janvier 2027 | [Exécution 53052728753](https://github.com/divinio28/DivNova/actions/runs/53052728753), Android 14 : quatre tests touchaient la matière au lieu du titre du cours | Tests corrigés |
| 1er janvier 2027 | [Exécution 53055285086](https://github.com/divinio28/DivNova/actions/runs/53055285086), Android 14 : la question suivante de la chronologie restait hors de l'écran | Vrai défaut, corrigé |
| 1er janvier 2027 | [Exécution 53057515896](https://github.com/divinio28/DivNova/actions/runs/53057515896), Android 8 : le quatrième événement était sous l'écran, le test ne le remplissait pas | Test corrigé, réussi dans l'[exécution 53063325241](https://github.com/divinio28/DivNova/actions/runs/53063325241) |

Les campagnes sur le modèle sont dans [reports/TEST_HISTORY.md](reports/TEST_HISTORY.md).

### Définitions

Petit corpus de phrases étiquetées à la main (`rust/divcore/tests/data`), écrit avant la mesure.

| | Première mesure | Après correction |
|---|---|---|
| Français (16 définitions, 16 pièges) | précision 0,83 ; rappel 0,94 | précision 1,00 ; rappel 0,94 |
| Anglais (12 définitions, 12 pièges) | précision 0,83 ; rappel 0,83 | précision 1,00 ; rappel 0,83 |

La seconde colonne est **optimiste** : les règles ont été corrigées à partir des erreurs de ce même corpus. La première colonne est la plus honnête. Ni l'une ni l'autre ne prédit la qualité sur de vrais cours.

## Jamais vérifié

- **Usage à la main** des leçons sur un vrai téléphone. L'import, la bibliothèque et les exercices l'ont été.
- **Position du surlignage** sur l'image de la page : affichée, mais pas contrôlée automatiquement.
- **APK release en fonctionnement.** Il est assemblé et réduit par R8, mais seul l'APK debug a été exécuté.
- **Contrôle « IA locale »** ([règle](LOCAL_AI.md)) : le script réussit sur le dépôt et attrape 7 infractions fabriquées (2 janvier 2027). L'application compilée et l'application installée sur émulateurs Android 8 et 14 réussissent aussi ([exécution 53301647145](https://github.com/divinio28/DivNova/actions/runs/53301647145)).
- Vrai téléphone : mémoire, fluidité, TalkBack, processeurs ARM.
- Cours réels **dans l'application** : deux seulement, sur émulateur. Le moteur seul en a lu 3 232 ([détail](PDF_LIMITS.md)), sans relecture humaine de chacun.

## Limites connues

**Documents**
- Pas de DOCX, pas d'OCR : un scan est signalé, pas lu.
- Les images sont comptées, pas analysées. Le texte pivoté est ignoré et signalé.
- Une fraction ou une racine simple est lue dans sa phrase. **Un exposant posé sur de grandes parenthèses se détache** : (2/3)ⁿ est lu « (2/3) ». Une matrice ou une somme perdent leur structure ([mesures](benchmarks/MATH_READING.md)). Ces lignes sont marquées douteuses : elles ne donnent aucun exercice.
- Un tableau à longues cellules peut être pris pour des colonnes, et l'inverse. Un titre en gras de même taille que le texte, sans numéro ni capitales, n'est pas reconnu.
- Une phrase coupée entre deux pages donne deux fragments. Un mot composé coupé à son trait d'union (« peut-/être ») perd ce trait.
- Langues écrites de droite à gauche non prises en charge.

**Connaissances**
- La matière est reconnue par le vocabulaire : deux matières voisines se confondent, et un renommage ne relance pas l'analyse.
- Les exercices et les explications dépendent surtout des définitions. Un recueil de problèmes n'en contient presque pas : il a un plan, mais pas d'exercices.
- Les explications organisent et relient les phrases du cours ; elles ne les reformulent pas.
- Les définitions sont trouvées par tournures (« X est un… », « On appelle X… »). Les autres sont manquées.
- Les notions sont choisies sans analyse grammaticale : un verbe peut passer pour un nom.
- Une relation n'est retenue que si ses deux extrémités sont en tête de groupe : peu de relations, mais plus sûres. Une condition écrite ailleurs dans la phrase n'est pas prise en compte, d'où l'affichage de la phrase entière.
- La recherche compare les mots, sans synonymes.
- Le résumé est un choix de phrases, pas une réécriture.

## Relancer

```bash
cd rust && cargo test --workspace
cargo test --release -p document-parser -- --ignored --nocapture   # temps
KOTLINC=… JNA_JAR=… JUNIT_JARS=… scripts/test-bindings-jvm.sh       # pont, sans SDK Android
cd android && ./gradlew testDebugUnitTest lintDebug connectedDebugAndroidTest
```
