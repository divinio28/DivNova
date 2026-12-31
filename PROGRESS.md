# Avancement

Mis à jour le 31 décembre 2026. Historique : [CHANGELOG.md](CHANGELOG.md). Plan complet : [docs/ROADMAP.md](docs/ROADMAP.md).

| Chantier | Statut | Prochaine action |
|---|---|---|
| Lecture des PDF, DivCore, exercices tirés du texte | Terminé et testé | Vérifier sur le livret d'examens que les répliques ne deviennent plus des questions |
| Application Android | Implémenté, tests incomplets | Finir l'essai à la main des leçons |
| Diagrammes de classes UML | Expérimental : moteur testé | Les relier à l'application : dessin, « trouver l'erreur », correction visuelle |
| Autres diagrammes UML, graphiques, images des PDF | Planifié | Suivre l'[étude](docs/research/VISUAL_ARCHITECTURE.md) |
| Petit modèle de reformulation | Expérimental | [Expériences](docs/experiments/EXPERIMENTS_INDEX.md) |
| Entraînement sur GPU (Kaggle) | Planifié | Attend les accès et l'accord du mainteneur |
| Français et anglais partout | En développement, exigence permanente | [État par domaine](docs/ROADMAP.md) ; traduire les documents techniques |
| Moteur mathématique | Planifié | Attend une validation |

## Modèle de reformulation

- **001**, témoin : 8 % d'exact sur les phrases réelles scellées. Insuffisant. Il récite les mots appris au lieu de copier ceux du cours.
- **002**, masquage de mots : 28 % d'exact sur les phrases réelles scellées, 89 % sur les mots inédits. Net progrès, mais recul sur les tournures inédites (19 % → 10 %).
- **003**, français et anglais : lancée. Résultats séparés pour chaque langue.

[Rapports](docs/experiments/EXPERIMENTS_INDEX.md) · [Analyse des erreurs](docs/reports/ERROR_ANALYSIS.md)

## Décisions en attente

- Accès Kaggle et Hugging Face, à enregistrer dans les secrets du dépôt.
- Relecture des datasets et des benchmarks par un enseignant, dans chaque langue.
