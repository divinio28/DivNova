# Tests et limites

Mesures du 30 décembre 2026, sur un serveur Linux x86-64 (2 cœurs), Rust 1.100.1. **Aucune mesure n'a été faite sur un téléphone.**

## Résultats

| Vérification | Résultat |
|---|---|
| `cargo fmt --check`, `cargo clippy -D warnings` | Aucun défaut |
| Tests Rust | 47 réussis sur 47 |
| Tests Kotlin sur la vraie bibliothèque Rust (JVM) | 8 réussis sur 8 |
| 300 PDF abîmés volontairement | Aucun plantage ; 91 lus, 209 refusés avec une erreur |
| Cours texte de 300 pages (6 000 phrases) | Lecture 4 ms, analyse 225 ms |
| Lecture d'un PDF simple | Environ 6 ms par page |
| Bibliothèque Rust (x86-64, optimisée) | 2,7 Mo |
| `cargo audit` | Aucune vulnérabilité connue, 2 dépendances indirectes non maintenues |
| Contraste des couleurs | 6,7:1 au minimum parmi les paires contrôlées (4,5:1 exigé par WCAG AA) |

### Définitions

Petit corpus de phrases étiquetées à la main (`rust/divcore/tests/data`), écrit avant la mesure.

| | Première mesure | Après correction |
|---|---|---|
| Français (16 définitions, 16 pièges) | précision 0,83 ; rappel 0,94 | précision 1,00 ; rappel 0,94 |
| Anglais (12 définitions, 12 pièges) | précision 0,83 ; rappel 0,83 | précision 1,00 ; rappel 0,83 |

La seconde colonne est **optimiste** : les règles ont été corrigées à partir des erreurs de ce même corpus. La première colonne est la plus honnête. Ni l'une ni l'autre ne prédit la qualité sur de vrais cours.

## Jamais vérifié

- **Compilation de l'application Android** : SDK et dépôts Maven inaccessibles. Le compilateur Kotlin n'a trouvé aucune erreur de syntaxe, mais les appels aux bibliothèques Android n'ont pas pu être contrôlés.
- Compilation de Rust pour les processeurs de téléphone, taille de l'APK, mémoire, fluidité, TalkBack.
- Exécution de la CI. Son contenu n'a été validé que comme fichier YAML.
- PDF réels d'enseignants : seuls trois documents écrits pour le projet (deux LaTeX, un LibreOffice) ont été essayés.

## Limites connues

**Documents**
- Pas de DOCX, pas d'OCR : un scan est signalé, pas lu.
- Les images sont comptées, pas analysées. Le texte pivoté est ignoré et signalé.
- Une formule sur plusieurs niveaux (fraction, racine) perd sa structure. Elle est isolée et n'est jamais calculée.
- Un tableau à longues cellules peut être pris pour des colonnes, et l'inverse. Un titre en gras de même taille que le texte n'est pas reconnu.
- Une phrase coupée entre deux pages donne deux fragments. Un mot composé coupé à son trait d'union (« peut-/être ») perd ce trait.
- Langues écrites de droite à gauche non prises en charge.

**Connaissances**
- Les définitions sont trouvées par tournures (« X est un… », « On appelle X… »). Les autres sont manquées.
- Les notions sont choisies sans analyse grammaticale : un verbe peut passer pour un nom.
- Une relation n'est retenue que si ses deux extrémités sont en tête de groupe : peu de relations, mais plus sûres. Une condition écrite ailleurs dans la phrase n'est pas prise en compte, d'où l'affichage de la phrase entière.
- La recherche compare les mots, sans synonymes.
- Le résumé est un choix de phrases, pas une réécriture.

## Relancer

```bash
cd rust && cargo test --workspace
cargo test --release -p document-parser -- --ignored --nocapture   # temps
KOTLINC=… JNA_JAR=… JUNIT_JARS=… scripts/test-bindings-jvm.sh       # pont, sans SDK Android
cd android && ./gradlew testDebugUnitTest lintDebug connectedDebugAndroidTest
```
