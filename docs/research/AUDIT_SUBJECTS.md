# Audit : DivNova comme professeur multidisciplinaire

31 décembre 2026. Audit demandé avant toute modification majeure. Coût des étapes proposées : 0 €. Mis à jour après les étapes 1 et 2.

## Ce que DivNova fait aujourd'hui, par matière

Mesure : 24 petits cours écrits pour le projet, 12 matières, en français et en anglais, avec les définitions attendues notées d'avance. Test reproductible : `cargo test -p exercise-engine --test subjects -- --nocapture`.

| Matière | Définitions trouvées, fr / en | Exercices proposés, fr / en | Ce qui manque pour la matière |
|---|---|---|---|
| Mathématiques | 3/3 · 3/3 | 0 · 0 | Tout le calcul : fractions, équations, démarche |
| Physique | 3/3 · 3/3 | 2 · 8 | Formules, unités, problèmes |
| Biologie | 3/3 · 3/3 | 8 · 4 | Schémas à légender |
| Informatique | 3/3 · 3/3 | 2 · 2 | Lecture et exécution de code |
| Réseaux | 3/3 · 3/3 | 4 · 8 | Adressage, schémas |
| Histoire | 2/2 · 2/2 | 2 · 2 | Chronologie, causes : les dates du texte ne servent pas |
| Géographie | 3/3 · 3/3 | 8 · 8 | Cartes, données |
| Langue | 2/2 · 2/2 | 0 · 2 | Accords, conjugaison, transformation de phrases |
| Philosophie | 2/2 · 2/2 | 0 · 0 | Thèses, arguments |
| Économie | 3/3 · 3/3 | 2 · 8 | Lecture de données |
| Comptabilité | 3/3 · 3/3 | 8 · 2 | Écritures, équilibre du bilan |
| Droit | 3/3 · 3/3 | 5 · 5 | Cas pratiques |

**Conclusion : DivNova sait déjà travailler le vocabulaire de toutes ces matières, mais aucune n'est prise en charge pour elle-même.** Les exercices sont partout du même type : reconnaître une notion par sa définition.

**Prudence :** ces textes sont courts et bien rédigés. De vrais cours donneront de moins bons résultats. Un score de 100 % ici ne vaut pas 100 % en classe.

**Défaut trouvé par l'audit.** À la première mesure, seulement 21 définitions sur 33 étaient justes dans chaque langue : un titre écrit juste au-dessus du texte se collait à la première phrase (« Fractions une fraction »). Corrigé, puis mesuré à 33 sur 33. Ce second chiffre est donc optimiste : la correction vient de ces mêmes textes.

## Les huit étapes du parcours

| Étape | État |
|---|---|
| Découvrir | Plan, chapitres et notions : terminé. Matière : reconnue et corrigeable. Niveau et objectifs : absents. Prérequis : ordre des notions seulement |
| Comprendre | Leçon par étapes avec les phrases du cours. Ni reformulation, ni analogie |
| Observer | Diagrammes de classes dessinés, avec zoom, sur des sujets fournis. Les images d'un cours sont signalées, pas comprises |
| Pratiquer | QCM, vrai ou faux, texte à compléter, associations, diagrammes de classes |
| Corriger | Explication par la phrase du cours et sa page. Pas de réponse libre |
| Évaluer | Résultat d'une série seulement. Ni examen blanc, ni note par compétence |
| Consolider | Les exercices manqués reviennent. Ni fiche, ni carte mémoire, ni révision espacée |
| Appliquer | Construire un diagramme de classes à partir d'un énoncé ; rien pour les autres matières |

| Autre besoin | État |
|---|---|
| Profil par matière, cinq niveaux, difficulté adaptative | Absents. L'application enregistre déjà les réponses, ce qui servira de base |
| Trois langues indépendantes | Interface et document : oui. Réponse : seulement pour les diagrammes |
| Apprentissage libre, sans document | Six sujets UML embarqués, rien d'autre |
| Hors ligne | Oui, sans exception |

## Réutilisable

`text-engine`, `document-parser`, `divcore` (sources et preuves), `exercise-engine` avec son contrôleur séparé, `lesson-engine`, `diagram-engine`, l'historique des réponses et tous les écrans. Rien n'est à reconstruire.

## Architecture proposée

Une matière n'est pas un moteur. C'est un **profil** qui choisit des outils communs :

```
cours → divcore → profil de matière → outils utiles
                                       ├ définitions   (toutes)                 existe
                                       ├ diagrammes    (informatique)           existe
                                       ├ calcul exact  (maths, physique, compta)
                                       ├ chronologie   (histoire, littérature)
                                       ├ phrases       (langues)
                                       ├ graphiques    (sciences, économie, géographie)
                                       └ images        (biologie, géographie, technique)
```

Chaque outil suit la même règle : `repérer dans le cours → proposer un exercice → vérifier par un second calcul → corriger en citant la page`. Il a ses tests en français et en anglais. S'il n'est pas sûr, il ne propose rien.

La matière est reconnue par des mots caractéristiques, avec un degré de certitude, et l'utilisateur peut la corriger ([mesures](../benchmarks/SUBJECT_RECOGNITION.md)). Elle ne choisit pas encore les outils. Aucun modèle par matière.

## Feuille de route

**État :** étape 1 faite (parcours réussi sur Android 8 et 14, deux langues). Limites : les sujets viennent de DivNova, les réponses ne comptent pas dans la progression, l'aspect de l'écran n'a pas été relu à l'œil. Étape 2 faite dans l'application, mais **son critère de 90 % n'est pas atteint**. Étape 3 implémentée, sans fiches ([règles](../PROGRESSION.md)). Étapes 4 et 5, [calcul](../CALCULATION.md) et [chronologie](../CHRONOLOGY.md), à l'état expérimental depuis le 1er janvier 2027 ; le tableau ci-dessous date d'avant. Ordre validé ensuite : 3, puis 4 et 5 ; les étapes 7 et 8 restent prioritaires.

| Étape | Contenu | Critère d'acceptation |
|---|---|---|
| 1 | Diagrammes de classes dans l'application | Parcours complet sur Android 8 et 14, deux langues |
| 2 | Reconnaître la matière, corrigeable par l'utilisateur | Au moins 90 % sur des textes jamais vus, dans **chaque** langue ; « je ne sais pas » plutôt qu'une erreur |
| 3 | Progression par matière, chapitre et notion ; cinq niveaux ; révisions espacées ; fiches et cartes mémoire | Tirés des réponses réelles ; aucune note globale unique |
| 4 | Calcul exact : fractions, équations du premier degré, pourcentages, unités | Chaque réponse vérifiée par un second calcul ; aucune erreur sur 10 000 exercices tirés au hasard |
| 5 | Chronologie | Dates et ordre conformes au texte, page citée |
| 6 | Examen blanc par chapitre | Mélange des outils, durée, correction complète |
| 7 | Graphiques : créer, lire, questionner | Valeurs exactes par construction |
| 8 | Images des PDF : extraire, situer, légender | Uniquement les légendes écrites dans le PDF |
| 9 | Autres diagrammes UML | Mêmes critères que l'étape 1 |
| 10 | Langues : accords, conjugaison | Listes vérifiées par un enseignant |
| 11 | Comptabilité, puis code | Équilibre vérifié ; résultat calculé, pas deviné |
| 12 | Reformulation et explication entre langues, avec un modèle ouvert adapté | Seuils de [l'évaluation](../benchmarks/EVALUATION_METHOD.md), relecture humaine |
| 13 | Apprentissage libre, études de cas, projets | Contenus relus, licences claires |

Les étapes 2 à 6 ne demandent aucun modèle d'IA ni GPU.

## Risques

| Risque | Réponse |
|---|---|
| Trop de chantiers à la fois | Une étape terminée et testée avant la suivante |
| Matière mal reconnue, donc exercices inadaptés | Seuil de certitude, choix de l'utilisateur |
| Contenus embarqués faux ou sans droits | Relecture humaine, source et licence pour chacun |
| Taille de l'application | Modèles en téléchargement facultatif |
| Mémoire des téléphones modestes | Mesure sur un vrai téléphone avant tout modèle |
| Droit, santé, comptabilité : une erreur peut nuire | Contenu présenté comme un apprentissage, jamais comme un conseil |
| Relecture humaine indisponible | La fonction reste « expérimentale » |
