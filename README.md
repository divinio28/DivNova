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
| Extraire définitions, notions et relations, avec la phrase qui les justifie | Terminé et testé |
| Résumer avec des phrases du cours, retrouver un passage | Terminé et testé |
| QCM, vrai ou faux, textes à compléter, associations, page à l'appui | Terminé et testé sur émulateur ; essayé sur un téléphone, qui a révélé un défaut corrigé depuis |
| Leçons par étapes, lecteur avec surlignage, renommage | Implémenté, essais sur téléphone incomplets |
| Reconnaître la matière d'un cours parmi 15, avec un degré de confiance ; vous pouvez la corriger, et le doute s'affiche « Matière non identifiée » | Implémenté et testé sur émulateurs Android 8 et 14, **objectif de 90 % pas encore atteint** : sur des livres et cours jamais vus, 17 entiers sur 31 en français et 64 sur 81 en anglais, moins sur un chapitre isolé ([mesures](docs/benchmarks/SUBJECT_RECOGNITION.md)) |
| Exercices sur les diagrammes de classes UML : trouver l'erreur, compléter, construire, avec correction visuelle, en français et en anglais. Sujets fournis par DivNova, pas tirés du cours | Implémenté, testé sur émulateurs Android 8 et 14, pas encore sur un téléphone |
| Français et anglais : interface au choix, et cours analysé dans sa propre langue | Implémenté, tests incomplets |
| Expliquer un cours dans une autre langue que la sienne | Planifié |
| Petit modèle de reformulation, français et anglais | Expérimental, **pas prêt et pas dans l'application** : 32 % de réponses exactes en français et 12 % en anglais sur 25 phrases réelles |
| Outils propres à chaque matière : calcul, chronologie, cartes, langues… | Planifié : [audit et feuille de route](docs/research/AUDIT_SUBJECTS.md). La matière est reconnue, mais ne change pas encore les exercices |
| Progression : diagnostic, cinq niveaux par matière, chapitre et notion, difficulté qui suit les réponses, révisions espacées, historique. Aucune note globale | Implémenté et testé sur émulateurs Android 8 et 14, pas encore sur un téléphone ni avec de vrais élèves ([règles et limites](docs/PROGRESSION.md)) |
| Examens blancs, fiches | Planifié |
| Autres diagrammes UML, graphiques, images des PDF, exercices visuels | Planifié : [étude](docs/research/VISUAL_ARCHITECTURE.md) |
| Calcul et équations, DOCX, OCR | Planifié |

**Aujourd'hui, l'application n'utilise aucun modèle d'IA.** DivCore repose sur des règles et des statistiques : il ne reformule pas et n'invente pas.

### Limites principales

- Les images et graphiques d'un PDF sont signalés, mais pas compris. Un scan n'est pas lu.
- Les exercices viennent surtout des définitions : un livret de problèmes en donne peu, ou aucun.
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
```

Application (JDK 17, SDK et NDK Android, `cargo install cargo-ndk`) :

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
scripts/generate-bindings.sh
ANDROID_NDK_HOME=/chemin/du/ndk scripts/build-android-libs.sh
cd android && ./gradlew assembleDebug
```

L'APK se trouve dans `android/app/build/outputs/apk/debug`. Pour l'utiliser : importer un PDF, ouvrir un chapitre dans **Comprendre**, puis s'exercer dans **Pratiquer** ou suivre les séances de **Progression**.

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
| Extract definitions, concepts and relations, with the sentence that supports them | Done and tested |
| Summaries made of course sentences, passage search | Done and tested |
| Multiple choice, true or false, fill in the blanks, matching, with page references | Done and tested on emulators; a phone trial revealed a defect, fixed since |
| Step-by-step lessons, reader with highlighting, renaming | Implemented, phone testing incomplete |
| Recognise the subject of a course among 15, with a degree of confidence; you can correct it, and a doubt is shown as "Subject not identified" | Implemented and tested on Android 8 and 14 emulators, **90% target not reached yet**: on unseen books and courses, 17 whole ones out of 31 in French and 64 out of 81 in English, less on a single chapter ([figures, in French](docs/benchmarks/SUBJECT_RECOGNITION.md)) |
| UML class diagram exercises: find the mistake, complete, build, with visual correction, in French and English. Subjects come with DivNova, not from the course | Implemented, tested on Android 8 and 14 emulators, not on a phone yet |
| French and English: choice of interface, each course analysed in its own language | Implemented, testing incomplete |
| Explaining a course in a language other than its own | Planned |
| Small rewording model, French and English | Experimental, **not ready and not in the app**: 32% exact answers in French and 12% in English on 25 real sentences |
| Tools for each subject: calculation, timelines, maps, languages… | Planned: [audit and roadmap (French)](docs/research/AUDIT_SUBJECTS.md). The subject is recognised but does not change the exercises yet |
| Progress: diagnostic, five levels by subject, chapter and notion, difficulty that follows the answers, spaced reviews, history. No overall mark | Implemented and tested on Android 8 and 14 emulators, not yet on a phone nor with real learners ([rules and limits](docs/PROGRESSION.md#english)) |
| Mock exams, revision sheets | Planned |
| Other UML diagrams, charts, PDF pictures, visual exercises | Planned: [study (French)](docs/research/VISUAL_ARCHITECTURE.md) |
| Calculation and equations, DOCX, OCR | Planned |

**The app uses no AI model today.** DivCore relies on rules and statistics: it does not reword and does not make things up.

### Main limits

- Pictures and charts in a PDF are reported but not understood. Scans are not read.
- Exercises come mostly from definitions: a booklet of problems gives few of them, or none.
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
```

App (JDK 17, Android SDK and NDK, `cargo install cargo-ndk`):

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
scripts/generate-bindings.sh
ANDROID_NDK_HOME=/path/to/ndk scripts/build-android-libs.sh
cd android && ./gradlew assembleDebug
```

The APK is in `android/app/build/outputs/apk/debug`. To use it: import a PDF, open a chapter in **Understand**, then train in **Practise** or follow the sessions in **Progress**.

### Model and training

Training runs in the cloud, free of charge, on data written for the project. No user PDF is used. Every experiment has its report, successful or not: [index](docs/experiments/EXPERIMENTS_INDEX.md) · [model](docs/MODEL.md) · [training](docs/TRAINING.md) · [dataset](models/datasets/README.md)

### Contributing

[Contributing](CONTRIBUTING.md#english) · [Roadmap](docs/ROADMAP.md) · [Kotlin interface](docs/API.md) · [Security](SECURITY.md)

## Licence

[Apache 2.0](LICENSE), voir aussi / see also [NOTICE](NOTICE). Composants tiers / third-party components: [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md).
