# Contribuer · Contributing

[Français](#français) · [English](#english)

## Français

1. Ouvrez un ticket avant un changement important.
2. Travaillez sur une branche ; `main` ne reçoit que des demandes relues.
3. Avant de proposer : `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace`, puis `./gradlew testDebugUnitTest lintDebug`.

### La documentation suit le code

Règle permanente, valable pour toutes les phases. Avant chaque commit :

1. lancer les tests concernés ;
2. mettre à jour, dans le même commit, les documents que le changement touche : `README.md` (en français **et** en anglais), `CHANGELOG.md`, `PROGRESS.md`, et dans `docs/` : `ROADMAP`, `ARCHITECTURE`, `MODEL`, `TRAINING`, `TESTING`, `PRIVACY`, `DEPENDENCIES` ;
3. lancer `scripts/check-docs.py`, qui vérifie les liens, les commandes citées et la liste des crates.

Une fonction porte l'un de ces statuts : *Terminé et testé*, *Implémenté, tests incomplets*, *Expérimental*, *En développement*, *Planifié*. Les échecs sont consignés comme les réussites. Un document que le changement ne touche pas n'est pas modifié.

### Ce qui sera refusé

- Un résultat présenté comme extrait du cours sans sa position.
- Un algorithme sans test, ou un score annoncé sans mesure.
- Un bouton sans action, un écran avec des données factices.
- Une dépendance dont la licence est incompatible, ou qui envoie des données.
- Un cours ou une image dont vous n'avez pas les droits. Les documents de test doivent être écrits pour le projet.

Tout texte affiché existe en français et en anglais. Une nouvelle dépendance se justifie dans `docs/DEPENDENCIES.md`. Les contributions sont placées sous licence Apache 2.0.

## English

1. Open an issue before any significant change.
2. Work on a branch; `main` only receives reviewed requests.
3. Before proposing: `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace`, then `./gradlew testDebugUnitTest lintDebug`.

### Documentation follows the code

Permanent rule, for every phase. Before each commit:

1. run the relevant tests;
2. update, in the same commit, the documents that the change affects: `README.md` (in French **and** in English), `CHANGELOG.md`, `PROGRESS.md`, and in `docs/`: `ROADMAP`, `ARCHITECTURE`, `MODEL`, `TRAINING`, `TESTING`, `PRIVACY`, `DEPENDENCIES`;
3. run `scripts/check-docs.py`, which checks links, quoted commands and the list of crates.

Each feature has one of these statuses: *Done and tested*, *Implemented, testing incomplete*, *Experimental*, *In development*, *Planned*. Failures are recorded like successes. A document that the change does not affect is left alone.

### What will be refused

- A result presented as taken from the course without its position.
- An algorithm without tests, or a score announced without a measurement.
- A button that does nothing, or a screen filled with made-up data.
- A dependency whose licence is incompatible, or that sends data.
- A course or picture that you have no rights to. Test documents must be written for the project.

Every displayed text exists in French and in English. A new dependency is justified in `docs/DEPENDENCIES.md`. Contributions are licensed under Apache 2.0.
