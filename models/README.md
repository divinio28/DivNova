# Modèles

**Aucun modèle n'est utilisé par l'application.** Un petit modèle de reformulation est en expérimentation : [modèle](../docs/MODEL.md), [entraînement](../docs/TRAINING.md), [dataset](datasets/README.md). Aucun poids n'est dans Git.

| Dossier | Contenu |
|---|---|
| `corpus` | [Sources et licences](corpus/SOURCES.md), vérification, séparation des tests |
| `training` | Fabrication des données, entraînement, évaluation, rapports, tests |
| `datasets` | Fiche et empreintes du dataset |
| `benchmarks` | Phrases de test figées |

## Reconnaître le rôle d'une phrase

`divcore::model::SentenceClassifier` attribue un rôle à des phrases (définition, exemple, cause, règle, question, autre). L'implémentation par défaut, `RuleClassifier`, utilise des mots repères. Un réseau la remplace avec `Engine::with_classifier`, sans toucher au reste du moteur. L'application, elle, ne sait pas encore en choisir un : son pont utilise toujours les règles.

Garanties, vérifiées par des tests :
- le modèle étiquette ; il n'écrit pas de texte et ne fournit pas de source, donc les citations restent exactes ;
- DivCore refuse une réponse de mauvaise longueur ou une confiance hors de 0 à 1 ;
- son nom et sa version sont conservés avec l'analyse.

Avant d'accepter un modèle :
1. des données d'entraînement libres, dont l'origine et la licence sont écrites ;
2. une évaluation sur des phrases jamais vues, comparée à `RuleClassifier` ; s'il ne fait pas mieux, il n'est pas intégré ;
3. taille et temps mesurés sur un téléphone modeste ;
4. téléchargement facultatif.

La recherche par le sens demandera un second point d'extension (phrase → vecteur). Il sera ajouté avec sa première implémentation réelle.
