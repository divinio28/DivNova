# Progression pédagogique

**Statut : expérimental, tant qu'un essai avec de vrais PDF sur un vrai téléphone n'a pas réussi** ([guide](PHONE_TRIAL.md)). / **Status: experimental until a trial with real PDFs on a real phone succeeds** ([guide](PHONE_TRIAL.md#english)).

[Français](#français) · [English](#english)

## Français

Implémentée dans `rust/progress-engine`, hors ligne et sans modèle d'IA. Tout vient des réponses de l'élève : l'historique est conservé, et l'état est recalculé à partir de lui.

### Ce que voit l'élève

1. **Diagnostic** : 12 questions au plus, réparties entre les chapitres. La suivante est plus difficile après une bonne réponse, plus facile après une erreur. Aucune explication avant la question.
2. **Séance** : 10 exercices au plus, 4 notions nouvelles au plus. L'application dit pourquoi elle pose chaque question : erreur, révision, notion nouvelle, approfondissement.
3. **Progression** : une carte par matière, puis par chapitre et par notion, avec les points à revoir, la prochaine révision et l'historique par jour. **Aucune note globale** : les matières ne sont jamais additionnées.

### Les cinq niveaux

Un niveau est prouvé par la question la plus difficile réussie **et** par le temps pendant lequel la notion devrait rester en mémoire.

| Niveau | Question réussie | Mémoire estimée |
|---|---|---|
| Découverte | Notion rencontrée, pas encore acquise | – |
| Fondamentaux | Reconnaître | 1 jour |
| Intermédiaire | Distinguer de notions proches | 3 jours |
| Avancé | Compléter en contexte | 10 jours |
| Expertise | Retrouver sans aide, réussi sur 3 jours différents | 45 jours |

Un chapitre, un cours ou une matière a le niveau atteint par au moins six notions sur dix, notions jamais vues comprises. Avancé et Expertise demandent donc des jours : répéter dix fois la même question en une minute ne fait pas progresser.

### Difficulté, explications, révisions

- **Exercices**, du plus facile au plus difficile : vrai ou faux et association, choix, texte à compléter, terme à écrire de mémoire. Une petite faute de frappe est acceptée et signalée.
- **Explications** : une notion nouvelle, ou manquée sans avoir jamais été acquise, est présentée d'abord, avec les notions dont elle dépend. Une notion déjà connue puis manquée est d'abord redemandée autrement, puis expliquée en entier. Plus le niveau monte, moins l'aide vient avant la question. Tout est une phrase exacte du cours, avec sa page si le document en a.
- **Erreur** : la notion revient plus loin dans la séance, plus facile.
- **Révision** : après une bonne réponse, l'écart grandit ; après une erreur, il se réduit. Une réponse trouvée par chance compte moins (un vrai ou faux vaut la moitié).

### Limites

- Seules les notions que le cours définit clairement sont évaluées. Un cours sans définition n'a pas de progression, et l'application le dit : c'est le cas de [la moitié des vrais PDF essayés](benchmarks/PROGRESSION_REAL_PDF.md).
- Les seuils et les délais sont des **choix de DivNova**, inspirés des travaux publiés sur la répétition espacée. Ils n'ont pas été réglés ni validés avec de vrais élèves.
- Une bonne réponse prouve que la notion est connue dans ce cours, pas une compétence générale dans la matière.
- La progression par matière dépend de la matière du cours, que vous pouvez corriger. Un cours non identifié a sa propre carte.
- Les exercices sur les diagrammes UML ne comptent pas encore. Le [calcul](CALCULATION.md) et la [chronologie](CHRONOLOGY.md) suivent les mêmes règles, avec leurs propres niveaux, à part des notions du cours.

Essayer avec un élève simulé (14 séances, une erreur toutes les 4 réponses) :

```bash
cd rust && cargo run --release --example session -p progress-engine -- mon-cours.pdf 14 4
```

## English

Implemented in `rust/progress-engine`, offline and without any AI model. Everything comes from the learner's answers: the history is kept and the state is worked out from it.

### What the learner sees

1. **Diagnostic**: 12 questions at most, spread over the chapters. The next one is harder after a right answer, easier after a mistake. Nothing is explained before the question.
2. **Session**: 10 exercises at most, 4 new notions at most. The app says why it asks each question: mistake, review, new notion, going deeper.
3. **Progress**: one card per subject, then per chapter and notion, with what to review, the next review and a day-by-day history. **There is no overall mark**: subjects are never added together.

### The five levels

A level is proved by the hardest question answered **and** by how long the notion should be remembered.

| Level | Question answered | Estimated memory |
|---|---|---|
| Discovery | Met, not mastered yet | – |
| Fundamentals | Recognise it | 1 day |
| Intermediate | Tell it apart from close notions | 3 days |
| Advanced | Complete it in context | 10 days |
| Expertise | Recall it without help, on 3 different days | 45 days |

A chapter, course or subject has the level reached by at least six notions in ten, including those never met. Advanced and Expertise therefore take days: repeating one question ten times in a minute does not raise a level.

### Difficulty, explanations, reviews

- **Exercises**, easiest first: true or false and matching, choice, fill in the blanks, writing the term from memory. A small typing mistake is accepted and pointed out.
- **Explanations**: a new notion, or one missed and never mastered, is shown first, with the notions it relies on. A notion once known and then missed is first asked another way, then fully explained. As the level rises, less help comes before the question. Everything is an exact sentence of the course, with its page when the document has pages.
- **Mistake**: the notion comes back later in the session, easier.
- **Review**: the gap grows after a right answer and shrinks after a mistake. An answer that luck could give counts for less (true or false counts for half).

### Limits

- Only notions that the course clearly defines are checked. A course without definitions has no progress, and the app says so: about half of the real PDFs tried.
- Thresholds and delays are **choices made by DivNova**, inspired by published work on spaced repetition. They have not been tuned or validated with real learners.
- A right answer shows that the notion is known in this course, not a general skill in the subject.
- Progress by subject depends on the subject of the course, which you can correct. An unidentified course has its own card.
- UML diagram exercises do not count yet. [Calculation](CALCULATION.md#english) and the [timeline](CHRONOLOGY.md#english) follow the same rules with their own levels, apart from the notions of the course.

The command above also works with an English course.
