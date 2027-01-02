# Dépendances

## Rust

| Bibliothèque | Pourquoi | Licence |
|---|---|---|
| `pdf-extract` 0.12 (avec `lopdf`) | Décodage du format PDF et de ses polices | MIT |
| `flate2` 1, `weezl` 0.1 | Mesurer ce que le PDF décompresserait, avant la bibliothèque PDF qui les utilise déjà | MIT ou Apache-2.0 |
| `unicode-normalization` 0.1 | Accents et formes Unicode | MIT ou Apache-2.0, et Unicode-3.0 |
| `uniffi` 0.33 | Pont vers Kotlin | MPL-2.0 |

Tous les algorithmes de langue, de mise en page et de connaissances sont écrits dans ce dépôt. Les dépendances indirectes utilisent des licences permissives, sauf les composants UniFFI (MPL-2.0 : leurs propres fichiers, s'ils sont modifiés, doivent rester publiés sous cette licence).

`cargo audit` (30 décembre 2026) : aucune vulnérabilité connue ; deux dépendances indirectes ne sont plus maintenues, `ttf-parser` (via le PDF) et `basic-toml` (via UniFFI, à la compilation). À surveiller.

## Entraînement du modèle

PyTorch 2.16.0 (BSD-3-Clause), utilisé seulement dans le cloud : rien n'en est embarqué dans l'application. Le dataset est écrit pour le projet, voir [sa fiche](../models/datasets/README.md).

## Android

AndroidX (Compose, Material 3, Navigation, Lifecycle, Room, DataStore, AppCompat), Kotlin et coroutines : Apache-2.0. JNA 5.19.1 : Apache-2.0 ou LGPL-2.1.

Aucun service Google Play, aucune statistique d'usage. Les versions de `android/gradle/libs.versions.toml` ont été compilées ensemble par la CI.

## Intelligence artificielle

Aucune dépendance d'IA dans l'application. Toute candidate passe d'abord l'[audit](LOCAL_AI.md) : communications, coûts, licence du code et des poids.

`tokio` figure dans `Cargo.lock` pour les navigateurs web seulement. `cargo tree` confirme qu'aucun composant réseau n'est livré sur Android (2 janvier 2027).

## Documents de test

Les textes de `rust/document-parser/tests/fixtures` ont été écrits pour le projet. Leurs sources sont dans le sous-dossier `src`. Les PDF contiennent, comme tout PDF, les caractères utilisés de leurs polices : Latin Modern, Computer Modern, Liberation Serif, Inter et OpenSymbol. Ces polices libres gardent leur propre licence ; elles ne sont pas placées sous Apache 2.0.

## Vérification des droits (30 décembre 2026)

- **Contributions** : aucune contribution extérieure à ce jour. Aucun code repris d'un autre projet, à notre connaissance.
- **Dépendances Rust** : les licences déclarées de tous les paquets de `Cargo.lock` ont été relues. Aucune ne manque et aucune n'empêche de publier DivNova sous Apache 2.0.
- **Dépendances Android** : licences connues des composants directs seulement. La liste complète, composants indirects compris, reste à établir avant toute distribution.
- **`gradle-wrapper.jar`** : fourni par Gradle, Apache-2.0.

**À faire avant de distribuer un APK** : y joindre les textes de licence des composants embarqués (MIT, BSD, MPL-2.0, Unicode, Zlib) et indiquer où trouver le code source d'UniFFI.

Ce relevé est technique et ne remplace pas un avis juridique.
