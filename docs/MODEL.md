# Modèle de reformulation

**Statut : expérimental. Aucun modèle n'est dans l'application.** Les résultats à jour sont dans la [comparaison](reports/MODEL_COMPARISON.md).

| Phrases réelles scellées, réponses exactes | Français | Anglais |
|---|---|---|
| 003, le dernier modèle | 32 % | 12 % |
| Seuil fixé | 70 % | 70 % |

**Il n'est prêt pour aucun usage pédagogique.** Il change la construction d'une phrase, mais ne sait pas la dire autrement ([analyse](reports/ERROR_ANALYSIS.md)).

Un modèle n'entrera dans l'application que s'il s'exécute entièrement sur le téléphone : [règle permanente](LOCAL_AI.md).

## Rôle

Reformuler une phrase du cours sans en changer le sens : la simplifier, la résumer, la présenter par étapes ou en faire une entrée de vocabulaire. DivCore choisit la phrase et garde sa page ; le modèle propose ; un contrôle accepte ou rejette ; en cas de rejet, la phrase du cours est montrée telle quelle.

## Architecture

Transformer encodeur-décodeur de 2 + 2 couches, dimension 192, 6 têtes, 2,6 millions de paramètres. À chaque mot, il choisit entre son vocabulaire (2 410 mots pour le français seul) et la **copie** d'un mot de la source. Code : [`models/training/model.py`](../models/training/model.py). Choix expliqué dans l'[étude](research/MODEL_RESEARCH.md).

## Limites

- Il apprend des **formes**. Il ne connaît aucun cours : ni analogie, ni exemple nouveau, ni explication.
- Il ne sait pas conjuguer un verbe absent de son vocabulaire.
- Phrases isolées, tournures proches de celles du dataset. Les expériences 001 et 002 ne connaissent que le français ; 003 est bilingue. Un score dans une langue ne dit rien de l'autre.
- Il peut remplacer un mot par un autre et produire une phrase fausse qui semble correcte. Il ne doit jamais être montré sans contrôle.
- Le contrôle actuel ne vérifie pas la grammaire.

## Ce qui reste à faire

Contrôle renforcé, relecture par un enseignant, inférence en Rust, quantification, mesures sur téléphone. Un modèle plus capable demandera l'adaptation, sur GPU, d'un modèle ouvert déjà entraîné.
