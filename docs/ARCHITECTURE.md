# Architecture

```
Écrans Compose → ViewModel (StateFlow) → CourseRepository → Room, fichiers privés
                                              ↓
                                    CourseEngine (coroutines)
                                              ↓ UniFFI
      android-bridge → document-parser → divcore → text-engine
```

## Rust

| Crate | Rôle |
|---|---|
| `text-engine` | Normalisation, découpage en mots et phrases, TF-IDF, cosinus, TextRank |
| `divcore` | Modèle de document, provenance, connaissances, matière du cours, recherche, point d'extension des modèles |
| `document-parser` | Fichier → document : caractères positionnés, lignes, colonnes, blocs |
| `activity` | Contrat commun de tout exercice : compétences, difficulté, façon de répondre, preuve ; ce qu'une réponse laisse en mémoire |
| `exercise-engine` | Exercices tirés du document et vérificateur indépendant |
| `lesson-engine` | Leçons progressives |
| `progress-engine` | Niveaux, révisions et choix de l'exercice suivant, à partir des seules réponses ([règles](PROGRESSION.md)) |
| `math-engine` | Exercices de calcul exacts, solution, correction, second calcul ([règles](CALCULATION.md)) |
| `chronology-engine` | Dates, événements, frise et exercices d'ordre ([règles](CHRONOLOGY.md)) |
| `diagram-engine` | Diagrammes UML : structure, contrôle, dessin, correction. Exercices bilingues et explications |
| `worksheet-engine` | Exercices et corrigés déjà écrits dans un document : retrouvés et associés, jamais réécrits ([règles](WORKSHEETS.md)) |
| `android-bridge` | Conversion de types pour Kotlin ; choisit encore l'exemple résolu du calcul, à déplacer |
| `model-policy` | **Prototype, non relié à l'application** : quel modèle local ce téléphone peut porter maintenant, ou aucun ([étude](research/DEVICE_TIERS.md)) |
| `validation` | Outil de contrôle, jamais livré : interroge le moteur et joue des élèves simulés ([méthode](VALIDATION.md)) |

## Règles qui ne se négocient pas

1. **Un texte unique par page.** Blocs, phrases, termes et mentions sont des plages de ce texte. Rien n'est recopié, donc rien ne peut diverger.
2. **Trois origines séparées par les types** : `Extracted` (écrit dans le cours, à cet endroit), `Inferred` (déduit, avec la méthode et les passages), `Generated` (réservé à un texte que DivCore écrirait lui-même ; pas utilisé, car les exercices masquent un mot d'une phrase exacte). Une déduction sans preuve ne peut pas être construite.
3. **Vérification systématique.** À la fin de chaque analyse, `KnowledgeBase::verify` relit chaque extrait à l'endroit annoncé. En cas d'écart, le résultat est retenu et une erreur est renvoyée.
4. **Aucune confiance inventée.** Une règle n'a pas de probabilité : `confidence` vaut `None`.
5. **Résultats reproductibles** : même document, même analyse.
6. **IA locale, ou pas d'IA.** Aucun modèle distant ou payant, même en secours. Sans modèle compatible, les moteurs Rust travaillent seuls. [Règle, audit et contrôles](LOCAL_AI.md).

## Lecture d'un PDF

Caractères → lignes de base strictes → suites de lettres dans l'ordre du fichier, triées par leur début (les largeurs déclarées sont parfois fausses) → exposants rattachés au caractère voisin → segments → gouttières de colonnes → lignes → blocs. Les seuils dépendent de la taille des caractères. Une page illisible ne bloque pas les autres et porte un `PageIssue`, que l'application affiche.

**Mémoire.** Un PDF est mesuré avant d'être décompressé, et une page de caractères à la fois est en mémoire : [limites et mesures](PDF_LIMITS.md). `Watch` arrête la lecture et l'analyse, sur demande ou quand le temps est écoulé.

## Plan d'un document

Les indices, du plus sûr au moins sûr : signets du PDF, série numérotée (« PROBLEME 1 », « 2.1 »), taille des caractères, ligne isolée en capitales. Tous les membres d'une série ont le même niveau, même tapés dans une autre taille. Un numéro manquant est signalé, jamais inventé.

## Exercices : pourquoi la réponse est certaine

1. La question est une phrase exacte du document dont un terme est masqué. Seules servent les définitions et les relations établies ; une phrase générale peut accepter plusieurs réponses.
2. La phrase doit se comprendre seule : pas de « il », « cette », « ci-dessous », ni d'affirmation présentée comme fausse.
3. Une mauvaise réponse est une autre notion du cours. Elle est écartée si le cours la relie à la bonne, les cite ensemble, ou leur donne une définition proche.
4. `Auditor`, écrit séparément du générateur, reconstruit chaque phrase, vérifie la réponse et élimine tout ce qui ne concorde pas.

S'il reste trop peu, l'application propose moins d'exercices, ou aucun.

## Diagrammes UML

Un diagramme est une **structure**, jamais une image. `validate` applique les règles d'UML (héritage circulaire, partie partagée entre deux touts, multiplicité impossible…) et un diagramme faux n'est jamais dessiné. `layout` place les parents au-dessus des enfants et les touts au-dessus des parties, puis fait passer les liens entre les rangées, donc jamais à travers une classe. Le résultat est une `Scene` de formes simples, que Compose dessinera et que `to_svg` exporte.

L'énoncé est écrit à partir de la même structure que la correction : ils ne peuvent pas se contredire. `compare` nomme chaque erreur d'une réponse, et `Highlights` la situe sur le dessin. `introduce_mistake` ne garde une erreur volontaire que si le correcteur la retrouve seule.

## Progression

Room conserve chaque réponse : c'est la seule source. Une réponse renvoie au numéro d'une notion, jamais à son seul nom ([données de l'élève](LEARNER_DATA.md)). `progress-engine` en déduit les niveaux et l'exercice suivant ; mêmes réponses et même moment donnent toujours la même suite. La table `skills` n'est qu'une copie calculée, pour afficher les matières sans rouvrir chaque cours. La table `training` garde les réponses au calcul (sans cours) et à la chronologie (par cours) ; `next_topic` y applique les mêmes règles à une liste de compétences.

## Le contrat « Activité »

Une question de cours, un calcul, une frise et un diagramme n'ont rien de commun à l'écran. Chacun répond pourtant aux mêmes cinq questions (`activity::Activity`) : son nom stable, les compétences qu'il travaille, sa difficulté de 1 à 4, la façon de répondre, et ce qui prouve la réponse attendue. `defects` liste ce qui manque ; chaque moteur est testé avec.

- **Une réponse** devient une trace par une seule fonction, `remember`. Kotlin la range sans rien décider. Une erreur peut nommer une faiblesse que l'exercice ne visait pas.
- **Une seule règle de choix**, `progress_engine::choose` : erreurs, puis ce qui va être oublié, puis une nouveauté dont les bases sont connues, puis plus difficile. Un cours et un catalogue de compétences ne diffèrent que par `Supply`. La chronologie compose ses exercices à partir de plusieurs événements : elle partage l'ordre d'urgence et le pas de difficulté, pas tout le choix.
- **Ajouter une discipline** : implémenter `Activity`, décrire ses compétences, leurs bases et leur difficulté la plus haute, puis passer les tests du contrat.

## Calcul et chronologie

Un exercice de calcul est retrouvé à partir de son identifiant (compétence, difficulté, tirage, langue) : rien d'autre n'est stocké. `audit` relit les lignes affichées et les recalcule autrement ; il refuse l'exercice en cas d'écart.

Une date est un intervalle de jours. Un événement en précède un autre seulement si les deux intervalles ne se touchent pas. Ce qui n'est pas fixé par le texte devient un `Doubt`, jamais une valeur par défaut.

## Accueillir la suite

| Besoin | Point d'entrée prévu |
|---|---|
| OCR | Produire des `Glyph` ou des `Line` avec position ; `LikelyScanned` désigne déjà les pages concernées |
| Tableaux | `TableCandidate` garde les lignes et les cellules (tabulations) ; il reste à en tirer des faits, y compris pour la chronologie |
| Formules | `FormulaCandidate` isole le texte sans rien calculer ; il faudra les lire avant que `math-engine` puisse s'en servir |
| Images | `ImagesNotAnalyzed` les compte ; il reste à extraire leur position et leur contenu ([étude](research/VISUAL_ARCHITECTURE.md)) |
| Colonnes | Traitées ; `MultiColumn` invite à vérifier l'ordre |
| Modèle neuronal | `SentenceClassifier`, voir [models/README.md](../models/README.md) |

## Android

`app` (navigation, assemblage) · `core:engine` (accès au moteur, leçons) · `core:data` (Room, fichiers, préférences) · `core:design` (thème, composants, textes) · `feature:*` (écrans : bibliothèque, cours, calcul, diagrammes, réglages, accueil).

- L'analyse est refaite à l'ouverture au lieu d'être stockée : elle est rapide, et une nouvelle version du moteur profite aussitôt aux anciens cours. À revoir si les mesures sur téléphone le demandent.
- Pas de bibliothèque d'injection : trois objets suffisent.
- Les positions passent en unités UTF-16 à la frontière Kotlin.
