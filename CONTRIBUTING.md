# Contribuer

1. Ouvrez un ticket avant un changement important.
2. Travaillez sur une branche ; `main` ne reçoit que des demandes relues.
3. Avant de proposer : `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace`, puis `./gradlew testDebugUnitTest lintDebug`.

## Ce qui sera refusé

- Un résultat présenté comme extrait du cours sans sa position.
- Un algorithme sans test, ou un score annoncé sans mesure.
- Un bouton sans action, un écran avec des données factices.
- Une dépendance dont la licence est incompatible, ou qui envoie des données.
- Un cours ou une image dont vous n'avez pas les droits. Les documents de test doivent être écrits pour le projet.

Tout texte affiché existe en français et en anglais. Une nouvelle dépendance se justifie dans `docs/DEPENDENCIES.md`. Les contributions sont placées sous licence Apache 2.0.
