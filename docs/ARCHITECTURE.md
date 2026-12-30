# Architecture

```
Écrans Compose → ViewModel (StateFlow) → CourseRepository → Room, fichiers privés
                                              ↓
                                    CourseEngine (coroutines)
                                              ↓ UniFFI
      android-bridge → document-parser → divcore → text-engine
```

## Rust

| Crate | Rôle |
|---|---|
| `text-engine` | Normalisation, découpage en mots et phrases, TF-IDF, cosinus, TextRank |
| `divcore` | Modèle de document, provenance, connaissances, recherche, point d'extension des modèles |
| `document-parser` | Fichier → document : caractères positionnés, lignes, colonnes, blocs |
| `android-bridge` | Conversion de types pour Kotlin, sans logique |

Un crate est ajouté quand il a du contenu : `exercise-engine` et `math-engine` viendront avec leurs phases.

## Règles qui ne se négocient pas

1. **Un texte unique par page.** Blocs, phrases, termes et mentions sont des plages de ce texte. Rien n'est recopié, donc rien ne peut diverger.
2. **Trois origines séparées par les types** : `Extracted` (écrit dans le cours, à cet endroit), `Inferred` (déduit, avec la méthode et les passages), `Generated` (écrit par DivCore à partir de passages ; réservé aux exercices, pas encore émis). Une déduction sans preuve ne peut pas être construite.
3. **Vérification systématique.** À la fin de chaque analyse, `KnowledgeBase::verify` relit chaque extrait à l'endroit annoncé. En cas d'écart, le résultat est retenu et une erreur est renvoyée.
4. **Aucune confiance inventée.** Une règle n'a pas de probabilité : `confidence` vaut `None`.
5. **Résultats reproductibles** : même document, même analyse.

## Lecture d'un PDF

Caractères → lignes de base strictes → exposants rattachés au caractère voisin → segments → gouttières de colonnes → lignes → blocs. Les seuils dépendent de la taille des caractères. Une page illisible ne bloque pas les autres et porte un `PageIssue`, que l'application affiche.

## Accueillir la suite

| Besoin | Point d'entrée prévu |
|---|---|
| OCR | Produire des `Glyph` ou des `Line` avec position ; `LikelyScanned` désigne déjà les pages concernées |
| Tableaux | `TableCandidate` garde les lignes et les cellules (tabulations) ; il reste à en tirer des faits |
| Formules | `FormulaCandidate` isole le texte sans rien calculer ; `math-engine` devra vérifier avant usage |
| Images | `ImagesNotAnalyzed` les compte ; il reste à extraire leur position et leur contenu |
| Colonnes | Traitées ; `MultiColumn` invite à vérifier l'ordre |
| Modèle neuronal | `SentenceClassifier`, voir [models/README.md](../models/README.md) |

## Android

`app` (navigation, assemblage) · `core:engine` (accès au moteur, leçons) · `core:data` (Room, fichiers, préférences) · `core:design` (thème, composants, textes) · `feature:*` (écrans).

- L'analyse est refaite à l'ouverture au lieu d'être stockée : elle est rapide, et une nouvelle version du moteur profite aussitôt aux anciens cours. À revoir si les mesures sur téléphone le demandent.
- Pas de bibliothèque d'injection : trois objets suffisent.
- Les positions passent en unités UTF-16 à la frontière Kotlin.
