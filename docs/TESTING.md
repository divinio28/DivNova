# Tests et limites

Mesures du 30 décembre 2026, sur un serveur Linux x86-64 (2 cœurs), Rust 1.100.1. Les essais Android ont été faits par la CI sur émulateur. **Aucune mesure n'a été faite sur un vrai téléphone.**

## Résultats

| Vérification | Résultat |
|---|---|
| `cargo fmt --check`, `cargo clippy -D warnings` | Aucun défaut |
| Tests Rust | 67 réussis sur 67 |
| Tests Kotlin sur la vraie bibliothèque Rust (JVM) | 12 réussis sur 12 |
| Leçon ou exercices d'un cours de 600 définitions | 0,06 s |
| 300 PDF abîmés volontairement | Aucun plantage ; 91 lus, 209 refusés avec une erreur |
| Cours texte de 300 pages (6 000 phrases) | Lecture 4 ms, analyse 225 ms |
| Lecture d'un PDF simple | Environ 6 ms par page |
| Bibliothèque Rust (x86-64, optimisée) | 2,7 Mo |
| `cargo audit` | Aucune vulnérabilité connue, 2 dépendances indirectes non maintenues |
| Contraste des couleurs | 6,7:1 au minimum parmi les paires contrôlées (4,5:1 exigé par WCAG AA) |

### Android (CI, 31 décembre 2026)

| Vérification | Résultat |
|---|---|
| Compilation Rust pour arm64, armv7 et x86-64, alignement 16 Ko | Réussie |
| `testDebugUnitTest`, `lintDebug`, `assembleDebug`, `assembleRelease` | Réussis |
| Tests sur émulateur Android 14 et Android 8 | 8 sur 8 pour chacun |
| APK release non signé, arm64 / armv7 / universel | 4,8 / 4,0 / 10,1 Mo |

Ils suivent un élève avec de vrais PDF : import, plan, leçon, réponse à une question, page citée, cinq exercices, résultat, erreurs retrouvées, notions, recherche, renommage, suppression. Un autre vérifie que la mise à jour conserve les cours.

L'essai sur Android 8 a révélé un plantage du moteur, corrigé par l'option `java_8_compatible` d'UniFFI.

### Exercices

| Vérification | Résultat |
|---|---|
| Tous les exercices de 6 cours, avec 25 tirages chacun | Phrase exacte, page existante, aucune anomalie |
| Exercices falsifiés volontairement (plus de 60) | Tous détectés |
| Sujet d'examen sans définition | Aucun exercice inventé |
| 2 cours jamais vus par le moteur, 58 exercices relus à la main | Aucune mauvaise réponse, aucune question à double sens |

La relecture a été faite sur des cours courts et bien écrits. Un cours confus ou mal extrait donnera moins d'exercices et peut encore produire une question maladroite.

### Définitions

Petit corpus de phrases étiquetées à la main (`rust/divcore/tests/data`), écrit avant la mesure.

| | Première mesure | Après correction |
|---|---|---|
| Français (16 définitions, 16 pièges) | précision 0,83 ; rappel 0,94 | précision 1,00 ; rappel 0,94 |
| Anglais (12 définitions, 12 pièges) | précision 0,83 ; rappel 0,83 | précision 1,00 ; rappel 0,83 |

La seconde colonne est **optimiste** : les règles ont été corrigées à partir des erreurs de ce même corpus. La première colonne est la plus honnête. Ni l'une ni l'autre ne prédit la qualité sur de vrais cours.

## Jamais vérifié

- **Usage à la main** des leçons et des exercices sur un vrai téléphone. L'import et la bibliothèque l'ont été, avec des PDF de 119 et 284 pages.
- **Position du surlignage** sur l'image de la page : affichée, mais pas contrôlée automatiquement.
- **APK release en fonctionnement.** Il est assemblé et réduit par R8, mais seul l'APK debug a été exécuté.
- Vrai téléphone : mémoire, fluidité, TalkBack, processeurs ARM.
- PDF réels d'enseignants : seuls trois documents écrits pour le projet (deux LaTeX, un LibreOffice) ont été essayés.

## Limites connues

**Documents**
- Pas de DOCX, pas d'OCR : un scan est signalé, pas lu.
- Les images sont comptées, pas analysées. Le texte pivoté est ignoré et signalé.
- Une formule sur plusieurs niveaux (fraction, racine) perd sa structure. Elle est isolée et n'est jamais calculée.
- Un tableau à longues cellules peut être pris pour des colonnes, et l'inverse. Un titre en gras de même taille que le texte, sans numéro ni capitales, n'est pas reconnu.
- Une phrase coupée entre deux pages donne deux fragments. Un mot composé coupé à son trait d'union (« peut-/être ») perd ce trait.
- Langues écrites de droite à gauche non prises en charge.

**Connaissances**
- Les exercices et les explications dépendent surtout des définitions. Un recueil de problèmes n'en contient presque pas : il a un plan, mais pas d'exercices.
- Les explications organisent et relient les phrases du cours ; elles ne les reformulent pas.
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
