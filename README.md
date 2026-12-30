# DivNova

*Learn smarter. Grow further.*

Application Android éducative, libre et hors ligne. Elle transforme vos propres cours en plan, définitions, notions reliées et leçons par étapes. Chaque élément montre le passage et la page dont il vient. Son moteur, **DivCore**, est écrit en Rust.

> **État : en développement (0.1.0), aucune version publiée ni validée.** L'application compile et son moteur Rust fonctionne sur émulateur (Android 8 et 14). Elle n'a pas encore été essayée à la main sur un téléphone. Voir [docs/TESTING.md](docs/TESTING.md).

*English: DivNova is a free, offline Android app that turns your own courses into sourced lessons. It is under development: the app builds and its Rust engine runs on emulators (Android 8 and 14), but there is no released or validated version yet.*

## Ce que fait DivCore aujourd'hui

- Lit les PDF qui contiennent du texte, et les fichiers texte.
- Conserve les pages et les positions. Repère les titres, listes, colonnes, tableaux et formules.
- Extrait les définitions, les notions et leurs relations, avec la phrase qui les justifie.
- Propose un résumé fait de phrases du cours et une fiche par notion.
- Construit des leçons par étapes : notions dans l'ordre, définition décomposée, exemples, vérification.
- Crée des QCM, vrai ou faux, textes à compléter et associations dont la réponse est dans le cours, page à l'appui.
- Retrouve les passages qui répondent à des mots, et dit quels mots sont absents du cours.

DivCore repose sur des règles et des statistiques. **Ce n'est pas un modèle de langage** : il ne rédige pas et ne reformule pas.

## Compiler

Moteur seul (Rust 1.88 ou plus) :

```bash
cd rust
cargo test --workspace
cargo run --example inspect -p document-parser -- mon-cours.pdf "Qu'est-ce que l'osmose ?"
```

Application (JDK 17, SDK et NDK Android, `cargo install cargo-ndk`) :

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
scripts/generate-bindings.sh
ANDROID_NDK_HOME=/chemin/du/ndk scripts/build-android-libs.sh
cd android && ./gradlew assembleDebug
```

## Documentation

[Architecture](docs/ARCHITECTURE.md) · [Feuille de route](docs/ROADMAP.md) · [Tests et limites](docs/TESTING.md) · [Interface Kotlin](docs/API.md) · [Vie privée](docs/PRIVACY.md) · [Dépendances](docs/DEPENDENCIES.md) · [Contribuer](CONTRIBUTING.md)

Licence : [Apache 2.0](LICENSE), voir aussi [NOTICE](NOTICE). Les composants tiers gardent la leur : [Dépendances](docs/DEPENDENCIES.md).
