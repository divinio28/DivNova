# Interface Kotlin ↔ Rust

Version : `apiVersion()` = 6. Elle augmente à chaque changement incompatible. Le code Kotlin est généré par `scripts/generate-bindings.sh` et n'est pas versionné ; la référence est `rust/android-bridge/src/lib.rs`.

| Fonction | Rôle |
|---|---|
| `openCourse(path, language?)` | Lit et analyse un fichier privé |
| `Opening.open(path, language?)`, `Opening.stop()` | Même lecture, qu'un autre fil peut arrêter. Passer par `CourseEngine.open`, qui le fait quand la coroutine est annulée |
| `analyzeText(text, language?)` | Analyse un texte saisi |
| `Course.info()` | Langue, pages, nombre de phrases et de définitions |
| `Course.subject(titre)`, `subjects()` | Matière reconnue ou rien, confiance, trois propositions, mots repérés ; liste des matières |
| `Course.page(n)`, `pageText(n)` | Blocs et problèmes de lecture ; texte brut |
| `Course.chapters()`, `chapterSentences(i)` | Plan ; phrases d'un chapitre |
| `Course.summary(chapitre?, max)` | Phrases centrales |
| `Course.definitions()`, `concepts(max)`, `concept(i)` | Définitions, notions, fiche |
| `Course.recogniseNotions(connues)`, `conceptNamed(nom)` | Notions retrouvées parmi celles déjà connues ; notion d'un ancien nom. Passer par `notionsAfter` |
| `Course.ask(question, max)` | Passages, couverture des mots, mots absents |
| `Course.lesson(chapitre, graine)` | Leçon par étapes |
| `Course.practice(demande)` | Exercices choisis, et nombre disponible |
| `Course.progress(réponses)` | Niveau de chaque notion, chapitre et du cours ; points à revoir |
| `Course.nextStep(réponses, …)` | Exercice suivant, sa raison, et l'explication à montrer avant ou après ; rien quand la séance est finie |
| `checkRecall(…)`, `overallLevel(…)` | Terme écrit de mémoire ; niveau d'un groupe de notions |
| `Course.timeline()`, `timeLevels(réponses)` | Événements datés, liens, dates à lire dans le texte, étapes ; niveau de chacun |
| `Course.timeExercise(réponses, …)`, `checkTime(…)` | Exercice d'ordre suivant, ou rien ; correction avec les paires inversées |
| `trainingSkills(domaine, réponses, langue)` | Compétences d'un entraînement sans cours, calcul ou diagrammes, et leur niveau |
| `remember(activité, juste, manquées, diagnostic, moment)` | Trace à ranger après une réponse, pour tout type d'exercice |
| `mathNext(…)`, `mathSimilar(id)`, `mathCheck(id, question, réponse)` | Exercice suivant et exemple résolu, exercice similaire, correction. Passer par `MathEngine` |
| `Course.worksheet()`, `sameNumber(attendu, donné)` | Exercices écrits dans le document, avec leur corrigé ou rien ; même nombre, ou rien de prouvé |
| `Course.regions(source)` | Rectangles à surligner (fractions de page) |

**Activité.** `MathExercise`, `TimeExercise` et `DiagramExercise.activity()` donnent un `ActivityInfo` : nom, compétences, type, difficulté, preuve. Le passer tel quel à `remember`.

**Diagrammes.** `diagramNext(…)` rend l'exercice suivant d'une séance, sa raison et la courte leçon à lire d'abord ; `diagramLesson(compétence, langue)` donne cette leçon seule. `DiagramVerdict.missed` nomme les compétences à revoir. `diagramExercise(tâche, langue, graine)` rend un `DiagramExercise` : `statement()`, `scene()`, `holes()`, `classNames()`, `linkNames()`, puis `checkTarget`, `checkChoices` ou `checkLinks` selon la tâche. `preview(liens)` dessine une réponse en cours ou explique pourquoi un lien est impossible. Le dessin est une `DiagramScene` de formes simples ; `wrong` marque ce qui est à revoir. Passer par `DiagramEngine`.

- **Les appels bloquent.** Passer par `CourseEngine`, qui les exécute hors du fil de l'interface.
- `Course` est immuable et utilisable depuis plusieurs coroutines.
- `Source.start` et `Source.end` sont des positions dans la chaîne Kotlin de `pageText`.
- Quand `info().paginated` est faux, ne pas afficher de numéro de page.
- Erreurs : `CoreException.TooLarge`, `TooComplex` (trop de mémoire ou de temps), `Cancelled`, `UnsupportedFormat`, `Malformed`, `PasswordProtected`, `NoText`, `Io`, `Internal`. Les champs `detail` sont techniques et ne s'affichent pas.
