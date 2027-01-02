# Fabriquer des exercices à partir d'un document · Making exercises from a document

[Français](#français) · [English](#english)

**Statut : architecture proposée ; palier 1 expérimental.** · **Status: proposed architecture; milestone 1 experimental.**

## Français

### Ce qui existait déjà

| Brique | Réutilisée pour | Manque |
|---|---|---|
| `worksheet-engine` : exercices et corrigés du document, cités mot pour mot | Mode A, et matière du mode B | Exercices sans mot d'annonce, figures |
| `math-engine` : calcul exact, étapes, erreurs courantes, second calcul | Solutions et contrôle | Géométrie, fonctions, statistiques |
| `diagram-engine`, `chronology-engine` | Modules par discipline | Autres diagrammes, cartes |
| `exercise-engine` : QCM, vrai/faux, textes à trous tirés d'une phrase | Questions de cours | Questions ouvertes, études de cas |
| `activity`, `progress-engine` | Contrat commun, choix, progression | Prérequis manquant reconnu après une erreur |
| Validation continue | Mesure de chaque palier | Corrigés relus par des enseignants |

### Trois modes, jamais confondus à l'écran

| Mode | Ce que l'élève voit | Qui garantit |
|---|---|---|
| **A. Fidèle** | « Corrigé du document », avec la page | La citation exacte |
| **B. Variante** | « Variante fabriquée par DivNova », avec l'exercice et la page d'origine | Deux calculs indépendants |
| **C. Création** | « Créé par DivNova », connaissances ajoutées signalées | Le moteur de la discipline ; sinon rien n'est montré |

### Chemin d'un exercice

document → analyse (matière, niveau, notions, exercices, figures) → module de la discipline → exercice, corrigé, erreurs, source → **contrôle avant affichage** → élève → progression.

Le contrôle relit le texte final, sans rien reprendre de ce qui l'a fabriqué. Ce qu'il ne peut pas vérifier est refusé, ou gardé pour une relecture humaine. Un modèle de langue, quand il y en aura un, écrira seulement ce qu'un moteur peut contrôler.

### Paliers

| | Contenu | Accepté si |
|---|---|---|
| **1** 🔬 | Mode B pour les calculs | Aucune variante fausse, aucune question changée de sens |
| 2 | Exercices du document et variantes dans les séances adaptées | Les sept élèves simulés ne reculent pas |
| 3 | Mode C en mathématiques : compétence du cours → exercice du moteur | Compétence juste sur des cours jamais vus |
| 4 | Physique-chimie (formules et unités), informatique (code exécuté, SQL) | Chaque corrigé recalculé ou exécuté |
| 5 | Questions ouvertes : éléments attendus tirés du document, limites annoncées | Accord avec des corrections humaines |
| 6 | Examens blancs, rapport détaillé | Couverture des chapitres vérifiée |
| 7 | Figures, tableaux, cartes | Après la lecture des figures (étape 7) |

### Palier 1 : mesures du 2 janvier 2027

Deux voies. **Le corrigé du document** : chaque nombre est rattaché à l'énoncé, puis les mêmes étapes sont refaites. **Une consigne de calcul** : le moteur garde les signes et les parenthèses, change les nombres et rédige les étapes.

| Vérification | Résultat |
|---|---|
| Vrais documents où un exercice avait été trouvé, plus nos documents d'essai | 21 exercices avec variantes, dans 14 documents, sur environ 4 670 |
| Parmi eux, vrais documents publics | 17, tous en mathématiques de collège ou lycée, en français ; plusieurs sont trois éditions d'un même manuel |
| Calculs d'origine comparés au corrigé de l'enseignant, quand le même calcul y est écrit | 8 identiques sur 8 |
| Variantes relues une à une | Aucune fausse |
| Validation | 4 variantes sur 6 attendues |

**La couverture est très faible : moins d'un exercice sur deux cents.** La plupart des exercices réels demandent une preuve, une figure, une rédaction, ou un calcul avec des lettres. C'est un choix : mieux vaut refuser que fabriquer un corrigé faux.

Refusés : un nombre venu de nulle part, deux nombres égaux dans l'énoncé, un corrigé faux, une année, un arrondi, « 1,200 » qui a deux sens, le signe sans le calcul, les lignes d'une matrice.

## English

**What each mode shows.** A, faithful: the solution of the document, quoted with its page. B, variant: "Variant made by DivNova", with the original exercise and its page, worked out by two independent calculations. C, creation: "Made by DivNova", with any added knowledge announced, and only when the engine of the subject can check it. They are never mixed on the screen.

**Path of an exercise**: document → analysis → module of the subject → exercise, solution, usual mistakes, source → **check before display** → learner → progression. The check reads the final text again and shares nothing with what made it. What it cannot verify is refused, or kept for a person. A language model, when there is one, will only write what an engine can check.

**Milestones**: 1 variants of calculations (this one) · 2 document exercises in adapted sessions · 3 creation in mathematics · 4 physics, chemistry and computing · 5 open questions · 6 mock exams · 7 figures, tables and maps.

**Milestone 1, 2 January 2027**: 21 exercises with variants in 14 documents, out of about 4,670. Of these, 17 come from real public documents, all school mathematics in French, several of them three editions of one textbook. In 8 cases out of 8, the original calculation gives the result written by the teacher. Every variant read was right. Validation: 4 of the 6 expected.

**Coverage is very low, under one exercise in two hundred.** Most real exercises ask for a proof, a drawing, a text or a calculation with letters. Refusing is preferred to making a wrong solution.
