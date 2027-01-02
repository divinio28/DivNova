# Journal des changements

Du plus récent au plus ancien. Aucune version n'est publiée : tout est dans la branche `phase-1/foundations`.

## Non publié

### 2 janvier 2027

**Ajouté**
- Contrat commun « Activité » : question de cours, calcul, chronologie et diagramme disent de la même façon ce qu'ils travaillent, leur difficulté et la preuve de leur réponse. [Détail](docs/ARCHITECTURE.md).
- Diagrammes UML dans la progression : diagnostic, séances adaptées, 8 compétences avec leur niveau, courte leçon avant une nouveauté et après une erreur, 6 sujets de plus. Calcul et UML apparaissent dans « Ma progression ».
- [Validation continue](docs/VALIDATION.md) : 13 PDF de test, 7 élèves simulés, fichiers abîmés, porte des modèles, trois niveaux dans GitHub Actions. Premier bilan : 122 contrôles réussis sur 217, puis 158 avec les exercices des documents ([rapport](docs/reports/validation/LATEST.md)).

- Exercices et corrigés écrits dans un document (sujets d'examen, fiches, cours) : retrouvés, associés, cités sans changement, puis faits dans l'application. [Mesures et limites](docs/WORKSHEETS.md).

- Variante d'un exercice du document : mêmes étapes, autres nombres, corrigé calculé deux fois, erreurs courantes reconnues. Refusée au moindre doute. [Architecture et mesures](docs/EXERCISE_GENERATION.md).
- Processus d'amélioration du modèle : mêmes questions pour chaque version, comparaison réponse par réponse, lecture à l'aveugle, jeu final scellé, règles de promotion. Aucun modèle entraîné. [Détail](docs/MODEL_CYCLE.md).
- Référence avant entraînement : trois modèles ouverts comparés sur 400 questions, avec lecture à l'aveugle. [Rapport](docs/reports/models/2027-01-02-baseline/README.md).
- **Règle permanente : IA locale, ou pas d'IA.** Documentée et contrôlée à chaque envoi : permissions, bibliothèques, appels réseau, paquets réellement livrés, application installée. [Détail](docs/LOCAL_AI.md).
- Étude des téléphones de 2 à 12 Go et plus, et prototype du choix d'un modèle, **non relié à l'application**. [Étude](docs/research/DEVICE_TIERS.md).
- Outil séparé pour mesurer un modèle sur un vrai téléphone (`tools/phone-bench`). Pas encore essayé sur un téléphone.
- Corpus v4 : questions de PIAF en français, courtes leçons et exercices corrigés par le moteur, 20 cours de test.

**Modifié**
- Une seule règle choisit l'exercice suivant pour les cours, le calcul et les diagrammes. Sur 414 vrais PDF, 91 cours suivis avant comme après, 0 anomalie, 6 parcours légèrement différents. En calcul, une révision demande désormais un cran de plus que ce qui est acquis, comme dans les cours.
- L'exercice « Trouver l'erreur » peut porter sur une association.

**Corrigé**
- Entraînement de Gemma 4 sur GPU gratuit : mémoire dépassée avant la première étape. Seuls les mots de la réponse sont désormais notés, avec la même erreur et les mêmes gradients. Pas encore confirmé sur GPU.
- Recherche d'un passage : deux phrases faites des mêmes mots dans un autre ordre étaient confondues (« même dénominateur » et « même numérateur »). Trouvé par la validation.

**Barème corrigé**, avant la première référence : trois noms de matières ne correspondaient pas à ceux de l'application ; l'explication d'une nouveauté est vérifiée sur l'élève perdu, le seul à qui tout doit être expliqué ; une demi-marche d'écart est tolérée entre deux bons élèves, dont les réponses sont tirées au hasard. Ces corrections expliquent 11 des 12 contrôles gagnés depuis la toute première mesure (110), la recherche 1.

### 1er janvier 2027

**Ajouté**
- Étude : [vingt sources comparées](docs/research/CORPUS_SOURCES.md) pour le corpus, licence par licence. Rien n'a été téléchargé en masse ni entraîné.
- Chaque notion a une identité qui ne dépend plus de son nom : une meilleure lecture du cours ne fait plus perdre la progression. Base de données version 6, sans réécriture des anciennes réponses. [Détail](docs/LEARNER_DATA.md).
- Au démarrage, un import ou une suppression interrompus sont réparés.
- Un import peut être annulé ; il n'en reste rien.
- Calcul exact, expérimental : 28 compétences, 4 difficultés, deux langues, solution ligne par ligne, erreurs expliquées, exercice similaire. Second calcul dans l'application, et un autre en Python dans les contrôles. [Mesures](docs/CALCULATION.md).
- Chronologie, expérimentale : dates et événements du cours, frise à l'échelle, liens, étapes sans date, exercices où l'on déplace les événements. Les dates incertaines sont montrées à part. [Mesures](docs/CHRONOLOGY.md).
- Progression essayée sur 136 vrais PDF, pages vérifiées par un autre lecteur. [Résultats](docs/benchmarks/PROGRESSION_REAL_PDF.md). [Guide d'essai sur téléphone](docs/PHONE_TRIAL.md).
- Base de données version 5 : réponses au calcul et à la chronologie. Tout le reste est conservé.

- Lecture des fractions, des racines et des décimaux dans leur phrase, **expérimentale, non terminée** : 97 % puis 81 % de fractions justes aux deux derniers tirages de pages jamais vues. [Mesures](docs/benchmarks/MATH_READING.md).
- Formules peut-être mal lues : marquées, jamais utilisées pour un exercice, et montrées telles qu'elles sont imprimées dans le cours. Testé sur émulateurs Android 8 et 14.
- Notebook Kaggle gratuit, interruptible, avec reprise. Il ne fait qu'un contrôle ; l'entraînement est verrouillé. Essayé à blanc, jamais lancé sur Kaggle. [Mode d'emploi](docs/TRAINING.md).
- Étude des vrais formats d'exercices à partir d'un cours de 82 pages, et test de 23 de ses questions avec les réponses de l'enseignant. [Étude](docs/research/EXERCISE_FORMATS.md).
- Corpus pédagogique v3 : 26 sources examinées, 33 511 exemples vérifiés par calcul ou exécution, tests séparés, registre des licences. Chaîne d'adaptation LoRA avec reprise exacte, essayée à blanc. Aucun modèle entraîné. [Détail](docs/research/EDUCATIONAL_DATA.md).

**Corrigé**
- La suppression d'un cours est entière ou n'a pas lieu. Un import annulé au mauvais moment pouvait laisser un cours sans document.
- **Sécurité** : un PDF piégé de quelques kilooctets pouvait prendre des gigaoctets et fermer l'application. Il est maintenant refusé, et les vrais cours prennent deux à trois fois moins de mémoire. 3 232 vrais PDF relus : aucun refusé. [Limites et mesures](docs/PDF_LIMITS.md).
- Des pages perdues parce qu'une image était lue comme des instructions sont maintenant lues.
- Barres de fraction des documents Word, invisibles jusque-là, et formules de Word oubliées en silence.
- Virgule décimale lue « ; », symbole € lu « AC » ou « e », accents séparés de leur lettre, mots collés dans les lignes serrées.
- Les très grands écarts de la chronologie étaient faux (« 88 532 704 ans » pour 4,4 milliards d'années).
- Un pied de page qui nomme le chapitre n'est plus pris pour du texte du cours, ni son année pour un événement.
- Chaque question de chronologie s'ouvre en haut de l'écran ; la correction d'un calcul n'est plus cachée par le clavier ; l'exemple résolu n'est plus le même que l'exercice similaire.
- Dans certains PDF, les lettres de deux mots voisins se mélangeaient. Trouvé sur de vrais cours : 95,2 % des mots bien lus avant, 99,3 % après.

**Modifié**
- La progression, le calcul et la chronologie portent la mention « Fonction expérimentale » dans l'application.

### 31 décembre 2026

**Corrigé**
- Dans un fichier texte, un titre placé juste au-dessus de sa première phrase est reconnu. Il se collait à la définition (« Fractions une fraction »), ce qui faisait perdre un tiers des définitions dans les textes de l'audit.
- Une réplique de dialogue ou un titre de texte (« Marthe : Samedi prochain… », « Texte : … ») n'est plus pris pour une définition, donc plus transformé en exercice. Défaut trouvé sur un vrai téléphone avec un livret d'examens.
- Les préférences sont lues sur le fil principal. Un test Android 14 échouait parfois avec « addObserver must be called on the main thread » (exécution [52868715042](https://github.com/divinio28/DivNova/actions/runs/52868715042)).

**Modifié**
- Reconnaissance de la matière : doute exigé entre matières proches, cours longs lus partie par partie, vocabulaire élargi. Moins d'erreurs, plus de « Matière non identifiée ». [Mesures avant et après](docs/benchmarks/SUBJECT_RECOGNITION.md).
- Tests de la matière avec l'application en français puis en anglais, et après un arrêt complet de l'application.
- CI : les tests sur émulateur s'arrêtent au bout de 15 minutes, car un émulateur peut ne jamais démarrer.

**Ajouté**
- Progression pédagogique, en français et en anglais : diagnostic, cinq niveaux par matière, chapitre et notion, séances dont la difficulté suit les réponses, explications selon le niveau, révisions espacées, points à revoir et historique. [Règles et limites](docs/PROGRESSION.md).
- Exercice « écrire le terme de mémoire », avec tolérance aux petites fautes de frappe.
- Base de données version 4 : les réponses gardent les notions manquées, le type d'exercice et sa difficulté. Les réponses précédentes sont conservées.
- Matière d'un cours reconnue parmi 15, en français et en anglais, avec un degré de confiance et les mots repérés. L'élève peut la corriger depuis la bibliothèque ou le cours, et son choix est gardé. Sans certitude : « Matière non identifiée ». Les cours déjà importés sont conservés et analysés à leur prochaine ouverture.
- Trois séries de vrais cours libres pour mesurer cette reconnaissance, [résultats et échecs](docs/benchmarks/SUBJECT_RECOGNITION.md) compris.
- Expérience 003, bilingue, et mesures de fluidité, d'invention et de reprise des mots. Feuille de relecture humaine à l'aveugle.
- Audit mesuré sur 12 matières et deux langues, feuille de route multidisciplinaire, méthode d'évaluation des reformulations.
- Écran « Diagrammes UML » dans l'application : trois exercices sur les diagrammes de classes, six sujets, français ou anglais au choix, zoom, réponse par le dessin ou par une liste, correction visuelle expliquée.
- Anglais : dataset v2, benchmark figé de 50 phrases, résultats mesurés séparément, énoncés des diagrammes de classes, guide de contribution.
- Expérience 002 : obliger le modèle à copier les mots du cours.
- Moteur de diagrammes de classes UML en Rust : structure, contrôle, dessin SVG, comparaison avec une réponse, erreur introduite exprès. Pas encore relié à l'application.
- Dataset de reformulation v1, benchmark figé, entraînement reprenable, évaluation et rapports automatiques.
- Workflow « Modèle » sur les machines gratuites de GitHub Actions.
- Études sur l'entraînement sans frais et sur les contenus visuels.
- Règle permanente de documentation et contrôle automatique des liens.

### 30 décembre 2026

**Ajouté**
- Exercices : QCM, vrai ou faux, textes à compléter, associations, retour sur les erreurs.
- Leçons par étapes, lecteur avec surlignage, renommage d'un cours.
- Plans des livrets d'examens (« SUJET 1 », « PROBLEME 1 »).
- Application Android : import, bibliothèque, réglages, français et anglais.

**Corrigé**
- Plantage du moteur sur Android 8 (option `java_8_compatible` d'UniFFI).

### Fondations
- Moteur DivCore en Rust, lecture des PDF, pont Kotlin, documentation et intégration continue.
