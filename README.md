# DivNova

*Learn smarter. Grow further.*

[Français](#français) · [English](#english) · [Avancement](PROGRESS.md) · [Changements](CHANGELOG.md)

> **0.1.0, en développement : aucune version publiée.** / **0.1.0, under development: no released version.**

## Français

DivNova est une application Android éducative, libre et **entièrement hors ligne**. Elle transforme vos propres cours, quelle que soit la matière, en plan, notions reliées, leçons par étapes et exercices de vocabulaire et de compréhension. Chaque élément montre le passage et la page dont il vient. Son moteur, **DivCore**, est écrit en Rust.

La vision : un professeur personnel multidisciplinaire, bilingue et hors ligne, qui fait d'un PDF un véritable environnement d'apprentissage, avec ses textes, ses images, ses graphiques et ses diagrammes.

### Où en est le projet

| Fonction | État |
|---|---|
| Lire les PDF qui contiennent du texte et les fichiers TXT : pages, titres, colonnes, listes | Terminé et testé |
| Lire les fractions, racines et décimaux d'un PDF dans leur phrase | **Expérimental, étape non terminée** : 97 % puis 81 % de fractions justes aux deux derniers tirages de pages jamais vues, et un exposant posé sur des parenthèses se perd encore ([mesures et limites](docs/benchmarks/MATH_READING.md)) |
| Formule peut-être mal lue : aucun exercice n'en est tiré, et son image d'origine est montrée à côté du texte | Implémenté, testé sur émulateurs Android 8 et 14, pas encore sur un téléphone |
| Refuser un PDF piégé avant qu'il n'épuise la mémoire, annuler un import | Implémenté, testé sur émulateurs Android 8 et 14 : 17 tests de fichiers hostiles, 3 232 vrais PDF sans refus ([limites](docs/PDF_LIMITS.md)) |
| Extraire définitions, notions et relations, avec la phrase qui les justifie | Terminé et testé |
| Résumer avec des phrases du cours, retrouver un passage | Terminé et testé |
| QCM, vrai ou faux, textes à compléter, associations, page à l'appui | Terminé et testé sur émulateur ; essayé sur un téléphone, qui a révélé un défaut corrigé depuis |
| Leçons par étapes, lecteur avec surlignage, renommage | Implémenté, essais sur téléphone incomplets |
| Reconnaître la matière d'un cours parmi 15, avec un degré de confiance ; vous pouvez la corriger, et le doute s'affiche « Matière non identifiée » | Implémenté et testé sur émulateurs Android 8 et 14, **objectif de 90 % pas encore atteint** : sur des livres et cours jamais vus, 17 entiers sur 31 en français et 64 sur 81 en anglais, moins sur un chapitre isolé ([mesures](docs/benchmarks/SUBJECT_RECOGNITION.md)) |
| Exercices sur les diagrammes de classes UML : trouver l'erreur, compléter, construire, avec correction visuelle, séances adaptées, niveaux et courtes leçons, en français et en anglais. 12 sujets fournis par DivNova, pas tirés du cours | Implémenté, testé sur émulateurs Android 8 et 14, pas encore sur un téléphone |
| Même suivi pour tous les exercices : cours, calcul, chronologie et UML partagent un contrat et une règle de choix | Implémenté, testé sur émulateurs Android 8 et 14 |
| Validation continue : 13 documents et 7 élèves simulés dont les réponses sont connues d'avance | En place : **158 contrôles réussis sur 217**, les échecs sont publiés ([rapport](docs/reports/validation/LATEST.md), [méthode](docs/VALIDATION.md)) |
| Français et anglais : interface au choix, et cours analysé dans sa propre langue | Implémenté, tests incomplets |
| Expliquer un cours dans une autre langue que la sienne | Planifié |
| Petit modèle de reformulation, français et anglais | Expérimental, **pas prêt et pas dans l'application** : 32 % de réponses exactes en français et 12 % en anglais sur 25 phrases réelles |
| Calcul exact : fractions, priorités, pourcentages, unités, équations du premier degré, problèmes par étapes. Solution détaillée, erreur expliquée, exercice similaire | **Expérimental**, parcours réussis sur émulateurs, pas sur un téléphone : 10 000 exercices recalculés par un programme indépendant, 0 erreur ([mesures et limites](docs/CALCULATION.md)) |
| Chronologie : dates et événements du cours, frise, étapes, exercices d'ordre. Une date absente ou ambiguë n'est jamais complétée | **Expérimental**, parcours réussis sur émulateurs Android 8 et 14, pas sur un téléphone : 98 dates justes sur 100 en français et 107 sur 110 en anglais à la première lecture de cours jamais vus ([mesures et limites](docs/CHRONOLOGY.md)) |
| Exercices et corrigés déjà écrits dans le document : retrouvés, cités sans changement, comparés avec votre réponse | **Expérimental**, parcours réussis sur émulateurs Android 8 et 14, pas encore sur téléphone. Aucun corrigé n'est inventé : sans corrigé sûr, l'application le dit ([mesures](docs/WORKSHEETS.md)) |
| Le même exercice avec d'autres nombres, corrigé recalculé deux fois | **Expérimental**, parcours réussis sur émulateurs Android 8 et 14, pas encore sur téléphone. Calculs seulement : moins d'un exercice réel sur deux cents ([mesures](docs/EXERCISE_GENERATION.md)) |
| Exercices nouveaux sur le modèle du cours : étapes, tableaux, graphiques, géométrie | Planifié, **étude faite** sur un cours de 82 pages : 35 exercices, aucun QCM, alors que DivNova n'en tire que des QCM ([constats et étapes](docs/research/EXERCISE_FORMATS.md)) |
| Corpus pédagogique et modèle adapté | Expérimental : corpus vérifié de 33 511 exemples, surtout des mathématiques et du code. **Aucun modèle entraîné dessus** ([sources, couverture, plan](docs/research/EDUCATIONAL_DATA.md), [vingt sources comparées](docs/research/CORPUS_SOURCES.md)) |
| Autres outils propres à une matière : cartes, langues… | Planifié : [audit et feuille de route](docs/research/AUDIT_SUBJECTS.md). La matière est reconnue, mais ne change pas encore les exercices |
| Progression : diagnostic, cinq niveaux par matière, chapitre et notion, difficulté qui suit les réponses, révisions espacées, historique. Aucune note globale | **Expérimental** tant qu'un essai sur un vrai téléphone n'a pas réussi ([guide](docs/PHONE_TRIAL.md)). Testé sur émulateurs et, avec un élève simulé, sur 51 vrais PDF ([règles](docs/PROGRESSION.md), [résultats](docs/benchmarks/PROGRESSION_REAL_PDF.md)) |
| Progression gardée quand une notion change de nom, suppression entière ou nulle, réparation après interruption | Implémenté, testé sur émulateurs Android 8 et 14 ([règles et limites](docs/LEARNER_DATA.md)) |
| Examens blancs, fiches | Planifié |
| Images, graphiques, courbes, tableaux, cartes et schémas des PDF, exercices visuels interactifs, autres diagrammes UML | Planifié, **prochaine priorité** : [étude](docs/research/VISUAL_ARCHITECTURE.md) |
| DOCX, OCR | Planifié |

**Aujourd'hui, l'application n'utilise aucun modèle d'IA.** DivCore repose sur des règles et des statistiques : il ne reformule pas et n'invente pas.

**Règle permanente : l'IA de DivNova sera locale, ou ne sera pas.** Aucun service distant, aucun paiement, aucun envoi de document. Un téléphone trop modeste pour un modèle garde les moteurs Rust : lecture, notions, calcul vérifié, exercices et progression. [Règle et contrôles](docs/LOCAL_AI.md) · [Étude par catégorie de téléphone](docs/research/DEVICE_TIERS.md)

### Limites principales

- Les images et graphiques d'un PDF sont signalés, mais pas compris. Un scan n'est pas lu.
- Les exercices tirés du cours viennent surtout des définitions : environ la moitié des vrais PDF essayés n'en donne aucun. Le calcul et la chronologie ne changent pas cela.
- La recherche compare les mots, sans synonymes.

Liste complète et résultats des tests, échecs compris : [docs/TESTING.md](docs/TESTING.md).

### Architecture

Kotlin et Jetpack Compose pour les écrans, Rust pour toute l'analyse, UniFFI entre les deux. Rien n'est envoyé : l'application ne déclare même pas la permission Internet. [Architecture](docs/ARCHITECTURE.md) · [Vie privée](docs/PRIVACY.md)

### Compiler

Moteur seul (Rust 1.88 ou plus) :

```bash
cd rust
cargo test --workspace
cargo run --example inspect -p document-parser -- mon-cours.pdf "Qu'est-ce que l'osmose ?"
cargo run --example draw -p diagram-engine -- .
cargo run --example show -p math-engine -- 3 fr
cargo run --example timeline -p chronology-engine -- mon-cours.pdf
```

Application (JDK 17, SDK et NDK Android, `cargo install cargo-ndk`) :

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
scripts/generate-bindings.sh
ANDROID_NDK_HOME=/chemin/du/ndk scripts/build-android-libs.sh
cd android && ./gradlew assembleDebug
```

L'APK se trouve dans `android/app/build/outputs/apk/debug`. Pour l'utiliser : importer un PDF, ouvrir un chapitre dans **Comprendre**, puis s'exercer dans **Pratiquer** ou suivre les séances de **Progression**. **Chronologie** montre les dates du cours ; **S'entraîner au calcul**, dans la bibliothèque, ne demande aucun cours.

### Modèle et entraînement

L'entraînement se fait dans le cloud, sans frais, avec des données écrites pour le projet. Aucun PDF d'utilisateur n'est utilisé. Chaque expérience, réussie ou non, a son rapport : [index](docs/experiments/EXPERIMENTS_INDEX.md) · [modèle](docs/MODEL.md) · [entraînement](docs/TRAINING.md) · [dataset](models/datasets/README.md)

### Contribuer

[Contribuer](CONTRIBUTING.md#français) · [Feuille de route](docs/ROADMAP.md) · [Interface Kotlin](docs/API.md) · [Sécurité](SECURITY.md)

## English

DivNova is a free, open-source and **fully offline** Android learning app. It turns your own courses, whatever the subject, into an outline, linked concepts, step-by-step lessons and vocabulary and comprehension exercises. Every item shows the passage and page it comes from. Its engine, **DivCore**, is written in Rust.

The vision: a personal, multidisciplinary, bilingual and offline teacher that makes a PDF a real learning environment, with its text, pictures, charts and diagrams.

### Project status

| Feature | Status |
|---|---|
| Read text PDFs and TXT files: pages, headings, columns, lists | Done and tested |
| Read the fractions, roots and decimals of a PDF inside their sentence | **Experimental, step not finished**: 97% then 81% of fractions right in the last two draws of unseen pages, and a power set on brackets is still lost ([figures and limits](docs/benchmarks/MATH_READING.md#english)) |
| A formula that may be misread: no exercise is drawn from it, and its original picture is shown beside the text | Implemented, tested on Android 8 and 14 emulators, not on a phone yet |
| Refuse a trapped PDF before it exhausts the memory, cancel an import | Implemented, tested on Android 8 and 14 emulators: 17 tests with hostile files, 3,232 real PDFs without a refusal ([limits](docs/PDF_LIMITS.md#english)) |
| Extract definitions, concepts and relations, with the sentence that supports them | Done and tested |
| Summaries made of course sentences, passage search | Done and tested |
| Multiple choice, true or false, fill in the blanks, matching, with page references | Done and tested on emulators; a phone trial revealed a defect, fixed since |
| Step-by-step lessons, reader with highlighting, renaming | Implemented, phone testing incomplete |
| Recognise the subject of a course among 15, with a degree of confidence; you can correct it, and a doubt is shown as "Subject not identified" | Implemented and tested on Android 8 and 14 emulators, **90% target not reached yet**: on unseen books and courses, 17 whole ones out of 31 in French and 64 out of 81 in English, less on a single chapter ([figures, in French](docs/benchmarks/SUBJECT_RECOGNITION.md)) |
| UML class diagram exercises: find the mistake, complete, build, with visual correction, adapted sessions, levels and short lessons, in French and English. 12 subjects that come with DivNova, not from the course | Implemented, tested on Android 8 and 14 emulators, not on a phone yet |
| Same follow-up for every exercise: course, calculation, timeline and UML share one contract and one choosing rule | Implemented, tested on Android 8 and 14 emulators |
| Continuous validation: 13 documents and 7 simulated learners whose right answers are known | In place: **158 checks out of 217 pass**, failures are published ([report, in French](docs/reports/validation/LATEST.md), [method](docs/VALIDATION.md#english)) |
| French and English: choice of interface, each course analysed in its own language | Implemented, testing incomplete |
| Explaining a course in a language other than its own | Planned |
| Small rewording model, French and English | Experimental, **not ready and not in the app**: 32% exact answers in French and 12% in English on 25 real sentences |
| Exact calculation: fractions, order of operations, percentages, units, linear equations, step-by-step problems. Detailed solution, mistake explained, similar exercise | **Experimental**, journeys pass on emulators, not tried on a phone: 10,000 exercises worked out again by an independent program, 0 errors ([figures and limits](docs/CALCULATION.md#english)) |
| Timeline: dates and events of the course, line to scale, steps, exercises about the order. A missing or unclear date is never completed | **Experimental**, journeys pass on Android 8 and 14 emulators, not tried on a phone: 98 right dates of 100 in French and 107 of 110 in English on the first reading of unseen courses ([figures and limits](docs/CHRONOLOGY.md#english)) |
| Exercises and solutions already written in the document: found, quoted unchanged, compared with your answer | **Experimental**, journeys pass on Android 8 and 14 emulators, not tried on a phone. No solution is made up: without a certain one, the app says so ([figures](docs/WORKSHEETS.md#english)) |
| The same exercise with other numbers, its solution worked out twice | **Experimental**, journeys pass on Android 8 and 14 emulators, not tried on a phone. Calculations only: under one real exercise in two hundred ([figures](docs/EXERCISE_GENERATION.md#english)) |
| New exercises modelled on the course: steps, tables, graphs, geometry | Planned, **study done** on an 82-page course: 35 exercises, no multiple choice, while DivNova only draws multiple choice ([findings and steps](docs/research/EXERCISE_FORMATS.md#english)) |
| Educational corpus and adapted model | Experimental: checked corpus of 33,511 examples, mostly mathematics and code. **No model trained on it** ([sources, coverage, plan](docs/research/EDUCATIONAL_DATA.md#english), [twenty sources compared](docs/research/CORPUS_SOURCES.md#english)) |
| Other tools for one subject: maps, languages… | Planned: [audit and roadmap (French)](docs/research/AUDIT_SUBJECTS.md). The subject is recognised but does not change the exercises yet |
| Progress: diagnostic, five levels by subject, chapter and notion, difficulty that follows the answers, spaced reviews, history. No overall mark | **Experimental** until a trial on a real phone succeeds ([guide](docs/PHONE_TRIAL.md#english)). Tested on emulators and, with a simulated learner, on 51 real PDFs ([rules](docs/PROGRESSION.md#english), [results, in French](docs/benchmarks/PROGRESSION_REAL_PDF.md)) |
| Progress kept when a notion changes its name, deletion done entirely or not at all, repair after an interruption | Implemented, tested on Android 8 and 14 emulators ([rules and limits](docs/LEARNER_DATA.md#english)) |
| Mock exams, revision sheets | Planned |
| Pictures, charts, curves, tables, maps and drawings of PDFs, interactive visual exercises, other UML diagrams | Planned, **next priority**: [study (French)](docs/research/VISUAL_ARCHITECTURE.md) |
| DOCX, OCR | Planned |

**The app uses no AI model today.** DivCore relies on rules and statistics: it does not reword and does not make things up.

**Permanent rule: DivNova's AI will run on the phone, or not at all.** No remote service, no payment, no document sent. A phone too modest for a model keeps the Rust engines: reading, notions, checked calculation, exercises and progress. [Rule and checks](docs/LOCAL_AI.md#english) · [Study by phone category](docs/research/DEVICE_TIERS.md#english)

### Main limits

- Pictures and charts in a PDF are reported but not understood. Scans are not read.
- Exercises drawn from the course come mostly from definitions: about half of the real PDFs tried give none. Calculation and the timeline do not change that.
- Search compares words and does not know synonyms.

Full list and test results, failures included: [docs/TESTING.md](docs/TESTING.md). The technical documents are in French; their translation has started with the contribution guide.

### Architecture

Kotlin and Jetpack Compose for the screens, Rust for all the analysis, UniFFI in between. Nothing is sent: the app does not even declare the Internet permission. [Architecture](docs/ARCHITECTURE.md) · [Privacy](docs/PRIVACY.md)

### Build

Engine only (Rust 1.88 or later):

```bash
cd rust
cargo test --workspace
cargo run --example inspect -p document-parser -- my-course.pdf "What is osmosis?"
cargo run --example draw -p diagram-engine -- .
cargo run --example show -p math-engine -- 3 en
cargo run --example timeline -p chronology-engine -- my-course.pdf
```

App (JDK 17, Android SDK and NDK, `cargo install cargo-ndk`):

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
scripts/generate-bindings.sh
ANDROID_NDK_HOME=/path/to/ndk scripts/build-android-libs.sh
cd android && ./gradlew assembleDebug
```

The APK is in `android/app/build/outputs/apk/debug`. To use it: import a PDF, open a chapter in **Understand**, then train in **Practise** or follow the sessions in **Progress**. **Timeline** shows the dates of the course; **Practise calculation**, in the library, needs no course.

### Model and training

Training runs in the cloud, free of charge, on data written for the project. No user PDF is used. Every experiment has its report, successful or not: [index](docs/experiments/EXPERIMENTS_INDEX.md) · [model](docs/MODEL.md) · [training](docs/TRAINING.md) · [dataset](models/datasets/README.md)

### Contributing

[Contributing](CONTRIBUTING.md#english) · [Roadmap](docs/ROADMAP.md) · [Kotlin interface](docs/API.md) · [Security](SECURITY.md)

## Licence

[Apache 2.0](LICENSE), voir aussi / see also [NOTICE](NOTICE). Composants tiers / third-party components: [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md).
