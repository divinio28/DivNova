# Dataset de reformulation v1

| | |
|---|---|
| Langue | français |
| Format | JSONL : `instruction`, `input`, `output`, `family` |
| Taille | 24 000 exemples d'entraînement, 1 000 de validation, 1 000 de test à mots inédits, 1 000 de test à tournures inédites |
| Licence | Apache 2.0, comme le dépôt |
| Empreintes | [`manifest_v1.json`](manifest_v1.json) |
| Fabrication | `python models/training/generate.py`, sans téléchargement |

Les fichiers ne sont pas dans Git : ils se refabriquent à l'identique en quelques secondes, et le workflow refuse un résultat différent du manifeste.

## Ce que contiennent les paires

Des phrases construites par des gabarits et une liste de mots courants. Elles sont faites pour être grammaticales, mais elles sont **souvent fausses** (« Le volcan absorbe le poème »). Elles enseignent des transformations : passif vers actif, définition en deux phrases, cause, incise, énumération, étapes, but, opposition, et ne rien changer quand la phrase est déjà simple.

**Elles ne doivent jamais être montrées à un élève.** Elles n'enseignent ni connaissance, ni analogie, ni explication.

## Origine

Gabarits, listes de mots et benchmark ont été écrits pour DivNova avec l'aide d'un outil d'IA. Aucun lexique, manuel, PDF d'utilisateur ou texte externe n'a été copié. **Ils n'ont pas encore été relus par un enseignant**, ce qui est nécessaire avant tout usage dans l'application.

## Séparation

- Un nom, au singulier comme au pluriel, n'appartient qu'à une seule partie : entraînement, validation ou test. Les mots qui servent aux gabarits restent du côté de l'entraînement.
- Les verbes, adjectifs et adverbes sont communs aux parties : le test « mots inédits » ne porte donc que sur les noms.
- Les tournures de `test_gabarits_inedits` n'apparaissent pas à l'entraînement.

## Benchmark indépendant

[`fr_reformulation_v1.jsonl`](../benchmarks/fr_reformulation_v1.jsonl) contient 50 phrases scolaires réalistes avec une réponse de référence, écrites et figées avant le premier entraînement. Il est partagé en deux moitiés :

- **analysée** : ses erreurs sont publiées et servent à améliorer le modèle ;
- **scellée** : seuls ses totaux sont publiés, pour garder une mesure honnête.

Il a été écrit en connaissant les transformations du dataset : il mesure le passage à de vraies phrases, pas la reformulation en général. Une bonne réponse différente de la référence n'est pas comptée comme exacte.
