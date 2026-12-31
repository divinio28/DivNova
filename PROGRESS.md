# Avancement

Mis à jour le 31 décembre 2026. Historique : [CHANGELOG.md](CHANGELOG.md). Plan complet : [docs/ROADMAP.md](docs/ROADMAP.md).

| Chantier | Statut | Prochaine action |
|---|---|---|
| Lecture des PDF, DivCore, exercices tirés du texte | Terminé et testé | Vérifier sur le livret d'examens que les répliques ne deviennent plus des questions |
| Application Android | Implémenté, tests incomplets | Finir l'essai à la main des leçons |
| Reconnaissance de la matière | Étape close, **objectif de 90 % pas atteint** : sur des livres et cours jamais vus, 17 entiers sur 31 (fr) et 64 sur 81 (en). Erreurs nettement réduites, doutes plus fréquents | Limites [documentées](docs/benchmarks/SUBJECT_RECOGNITION.md) |
| Progression pédagogique | Implémentée, testée sur émulateurs Android 8 et 14, deux langues | Faire valider les niveaux et les délais par de vrais élèves ([limites](docs/PROGRESSION.md)) |
| Diagrammes de classes UML | Dans l'application : trois exercices, deux langues | Essai à la main, puis autres diagrammes |
| Autres diagrammes UML, graphiques, images des PDF | Planifié | Suivre l'[étude](docs/research/VISUAL_ARCHITECTURE.md) |
| Petit modèle de reformulation | Expérimental, **pas prêt** | Adapter un modèle ouvert sur GPU |
| Professeur multidisciplinaire | Ordre des étapes validé, étape 3 présentée | [Feuille de route](docs/research/AUDIT_SUBJECTS.md) |
| Entraînement sur GPU (Kaggle) | Planifié | Attend les accès et l'accord du mainteneur |
| Français et anglais partout | En développement, exigence permanente | [État par domaine](docs/ROADMAP.md) ; traduire les documents techniques |
| Moteur mathématique | Planifié, validé | Après la progression |

## Modèle de reformulation

- **001**, témoin : 8 % d'exact sur les phrases réelles scellées. Insuffisant. Il récite les mots appris au lieu de copier ceux du cours.
- **002**, masquage de mots : 28 % d'exact sur les phrases réelles scellées, 89 % sur les mots inédits. Net progrès, mais recul sur les tournures inédites (19 % → 10 %).
- **003**, français et anglais : 32 % d'exact en français et 12 % en anglais sur les phrases réelles scellées. Insuffisant dans les deux langues, surtout en anglais.
- **Décision** : ne pas agrandir ce modèle. Il change la construction d'une phrase, il ne sait pas la dire autrement.

[Rapports](docs/experiments/EXPERIMENTS_INDEX.md) · [Analyse des erreurs](docs/reports/ERROR_ANALYSIS.md)

## Décisions en attente

- Accès Kaggle et Hugging Face, à enregistrer dans les secrets du dépôt.
- Relecture des datasets et des benchmarks par un enseignant, dans chaque langue.
