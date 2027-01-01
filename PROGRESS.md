# Avancement

Mis à jour le 2 janvier 2027. Historique : [CHANGELOG.md](CHANGELOG.md). Plan complet : [docs/ROADMAP.md](docs/ROADMAP.md).

| Chantier | Statut | Prochaine action |
|---|---|---|
| **Fondations fiables** : PDF piégés, tests Android, données de l'élève | Trois étapes terminées, [exécution 53163932349](https://github.com/divinio28/DivNova/actions/runs/53163932349) réussie sur émulateurs Android 8 et 14. Rien de mesuré sur un vrai téléphone | [Limites PDF](docs/PDF_LIMITS.md), [données de l'élève](docs/LEARNER_DATA.md) |
| **Contrat commun des exercices** (étape 5) | Terminé, testé sur émulateurs Android 8 et 14 ([exécution 53211375770](https://github.com/divinio28/DivNova/actions/runs/53211375770)) | [Règles](docs/ARCHITECTURE.md) |
| **Validation continue** | En place : 158 contrôles réussis sur 217. Les 59 échecs sont des lacunes connues, publiées | [Rapport](docs/reports/validation/LATEST.md), [méthode](docs/VALIDATION.md) |
| **Outils par discipline** (étape 6) | Commencé : exercices et corrigés des documents | Relier chaque matière à ses propres exercices ([mesures](docs/WORKSHEETS.md)) |
| Lecture des PDF, DivCore, exercices tirés du texte | Terminé et testé | Vérifier sur le livret d'examens que les répliques ne deviennent plus des questions |
| Application Android | Implémenté, tests incomplets | Finir l'essai à la main des leçons |
| Reconnaissance de la matière | Étape close, **objectif de 90 % pas atteint** : sur des livres et cours jamais vus, 17 entiers sur 31 (fr) et 64 sur 81 (en). Erreurs nettement réduites, doutes plus fréquents | Limites [documentées](docs/benchmarks/SUBJECT_RECOGNITION.md) |
| Progression pédagogique | **Expérimentale.** Émulateurs, et 51 vrais PDF avec un élève simulé ([résultats](docs/benchmarks/PROGRESSION_REAL_PDF.md)) | [Essai du mainteneur sur un vrai téléphone](docs/PHONE_TRIAL.md) |
| Calcul exact | **Expérimental.** 10 000 exercices recalculés à part, 0 erreur | Essai sur téléphone, puis lien avec les cours importés ([limites](docs/CALCULATION.md)) |
| Chronologie | **Expérimentale.** 98 % environ des dates bien lues sur des cours jamais vus | Mieux distinguer un événement d'une simple date ([limites](docs/CHRONOLOGY.md)) |
| Diagrammes de classes UML | Dans l'application : séances adaptées, 8 compétences suivies, leçons, 12 sujets, deux langues | Essai sur téléphone, puis autres diagrammes |
| Autres diagrammes UML, graphiques, images des PDF | Planifié, **prochaine priorité** | Présenter objectifs et tests avant de commencer ([étude](docs/research/VISUAL_ARCHITECTURE.md)) |
| Petit modèle de reformulation | Expérimental, **pas prêt** | Adapter un modèle ouvert sur GPU |
| Vrais exercices tirés du cours | Étape A, lecture des fractions et décimaux : **en cours, non terminée** (97 % puis 81 % aux deux derniers tirages, [mesures](docs/benchmarks/MATH_READING.md)). Formules douteuses écartées des exercices, image d'origine montrée | Exposants sur parenthèses et en lettres ; l'[étape B](docs/research/EXERCISE_FORMATS.md) attend |
| Corpus pédagogique et modèle adapté | Corpus v3 vérifié, chaîne LoRA essayée à blanc, **aucun modèle entraîné** | Session de contrôle sur Kaggle, pour mesurer le modèle ouvert seul ([plan](docs/research/EDUCATIONAL_DATA.md)) |
| Professeur multidisciplinaire | Calcul et chronologie : parcours réussis sur émulateurs Android 8 et 14 | [Feuille de route](docs/research/AUDIT_SUBJECTS.md) |
| Entraînement sur GPU (Kaggle) | Notebook prêt, essayé à blanc hors de Kaggle. **Jamais lancé sur Kaggle** | Contrôle seul (`check`) lancé par le mainteneur, puis examen du rapport. Entraînement verrouillé ([mode d'emploi](docs/TRAINING.md)) |
| Français et anglais partout | En développement, exigence permanente | [État par domaine](docs/ROADMAP.md) ; traduire les documents techniques |

## Modèle de reformulation

- **001**, témoin : 8 % d'exact sur les phrases réelles scellées. Insuffisant. Il récite les mots appris au lieu de copier ceux du cours.
- **002**, masquage de mots : 28 % d'exact sur les phrases réelles scellées, 89 % sur les mots inédits. Net progrès, mais recul sur les tournures inédites (19 % → 10 %).
- **003**, français et anglais : 32 % d'exact en français et 12 % en anglais sur les phrases réelles scellées. Insuffisant dans les deux langues, surtout en anglais.
- **Décision** : ne pas agrandir ce modèle. Il change la construction d'une phrase, il ne sait pas la dire autrement.

[Rapports](docs/experiments/EXPERIMENTS_INDEX.md) · [Analyse des erreurs](docs/reports/ERROR_ANALYSIS.md)

## Décisions en attente

- Mesure sur un vrai téléphone : [guide](docs/PHONE_TRIAL.md). Elle dépend du mainteneur.
- Corpus : accord des auteurs de MathALÉA et du CEA, et choix des premiers lots ([comparaison](docs/research/CORPUS_SOURCES.md)).
- Demandes d'autorisation à Exo7, Sésamath, CoopMaths et à l'auteur de `sanaa-11/math-dataset`.
- Hugging Face, pour garder un modèle plus longtemps. Le notebook Kaggle ne demande ni mot de passe ni clé.
- Relecture des datasets et des benchmarks par un enseignant, dans chaque langue.
