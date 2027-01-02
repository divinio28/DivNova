# Faire progresser le modèle, version après version · Improving the model, version after version

[Français](#français) · [English](#english)

**Statut : processus en place ; aucun modèle entraîné ni promu.** · **Status: process in place; no model trained or promoted.**

## Français

### Le cycle

1. **Référence.** [`models/registry.json`](../models/registry.json) nomme la version en service. Aujourd'hui : aucune. Une version n'est jamais supprimée.
2. **Mêmes questions** pour tous, choisies par [`bench.py`](../models/training/bench.py) : résoudre, écrire une situation, trouver l'erreur, programmer, interroger un passage, créer un exercice avec son corrigé, expliquer.
3. **Résultats par tâche, matière, niveau et langue.** Ce qui passe sous 70 % est listé en premier.
4. **Nouvelles données pour ces faiblesses seulement**, avec licence lue et réponse vérifiée par un calcul, une exécution ou une personne.
5. **Entraînement** LoRA à partir de la même base.
6. **Comparaison réponse par réponse**, [`improve.py`](../models/training/improve.py) : réponses gagnées, perdues, et probabilité que ce soit le hasard.
7. **Lecture à l'aveugle** des exercices et des explications : pertinence, exactitude, clarté, de 0 à 2. Les noms des versions ne sont donnés qu'une fois tout noté.
8. **Promotion ou refus.**

### Promue seulement si tout est vrai

- progrès démontré sur l'ensemble (p < 0,01) ;
- aucun groupe matière, niveau, langue en recul net ;
- lecture à l'aveugle meilleure, sans erreur grave en plus ;
- jeu final scellé passé une seule fois ;
- mesures sur un vrai téléphone, puis la [porte des modèles](VALIDATION.md).

Une seule condition manquante refuse la version. Un gain dans une matière ne compense jamais un recul dans une autre.

### Données

Corpus v4 : 29 000 exemples d'entraînement environ, 1 300 de validation, 7 000 de test, séparés par document, par page et par compétence. La moitié des tests publics est **scellée** : elle ne sert qu'à une version déjà jugée promouvable. Détail : [sources et licences](../models/corpus/SOURCES.md).

- Le test final n'entraîne jamais.
- Aucune réponse d'élève n'est collectée.
- Les corrigés ajoutés viennent du moteur de calcul, qui les fait deux fois. Aucun n'est écrit par un modèle.
- Une licence affichée sur Kaggle n'est pas une preuve : SciQ y est republié en « CC0 » alors que son auteur l'interdit à l'usage commercial. Chaque licence est lue à la source.
- PIAF ajoute 3 333 questions en français, en histoire, géographie, sciences et arts. Les questions sont en MIT, les passages viennent de Wikipédia (partage à l'identique). `"without": ["piaf"]` permet d'entraîner sans elles.

**Limites** : 20 cours de test seulement, écrits pour ce projet et non relus par un enseignant. Aucune donnée d'entraînement pour l'explication. Presque rien hors mathématiques pour les exercices avec corrigé.

### Candidats

| | Licence | Langues annoncées | MMMLU annoncé | Fichier 4 bits |
|---|---|---|---:|---:|
| Qwen3.5-0,8B | Apache 2.0 | 201 | 34,1 % | 533 Mo |
| Qwen3.5-2B | Apache 2.0 | 201 | 56,9 % | 1,28 Go |
| Gemma 4 E2B | Apache 2.0 | plus de 35 | 67,4 % | 3,11 Go |

Chiffres des fiches publiques ([Qwen](https://huggingface.co/Qwen/Qwen3.5-0.8B), [Gemma](https://huggingface.co/google/gemma-4-E2B-it)), pas des mesures de DivNova. Écartés : MiniCPM5-2B (anglais et chinois), LFM2.5 (licence restreinte), modèles de 3 milliards et plus (mémoire).

**Mesuré le 2 janvier 2027** ([rapport](reports/models/2027-01-02-baseline/README.md)) : sur 40 exercices et explications lus à l'aveugle, 27 erreurs graves pour Qwen3.5-0,8B, 16 pour Qwen3.5-2B, **aucune pour Gemma 4 E2B**.

- **Gemma 4 E2B devient le modèle de départ et la référence de qualité.**
- Qwen3.5-2B reste l'alternative pour les téléphones modestes, s'il progresse. Qwen3.5-0,8B est écarté pour expliquer.
- Le premier entraînement a peu à gagner sur les explications : le corpus n'en contient pas. Il visera les exercices avec corrigé et les situations écrites pour des calculs donnés, en vérifiant que les explications ne reculent pas.

### Vers le téléphone

1. **Mesurer compressé dès le départ.** La référence est prise en 4 bits (`Q4_K_M`) : c'est cette forme qui compte.
2. **Quantification** : fusion de l'adaptateur, conversion GGUF, puis 4 bits. Le fichier compressé repasse les mêmes questions ; une perte de plus de 2 points fait essayer 5 ou 6 bits.
3. **Distillation**, seulement si un grand modèle réussit ce que le petit rate : le grand propose, **un moteur vérifie**, le petit n'apprend que ce qui est vérifié. Une explication, qu'aucun moteur ne vérifie, demande une relecture humaine. La licence du grand modèle doit le permettre.
4. **Intégration** : `llama.cpp` appelé par le pont Rust, fichier téléchargé au choix de l'élève, l'application restant complète sans lui. Le modèle écrit, le moteur contrôle, l'écran dit « Créé par DivNova ».
5. **Limites de la porte actuelle** (150 Mo, 400 Mo de mémoire) : fixées pour un petit modèle de reformulation. Aucun de ces candidats ne les respecte. Les changer est une décision du mainteneur, après mesure sur téléphone.

### Journal

| Date | Essai | Résultat |
|---|---|---|
| 2 janvier 2027 | Kaggle, référence sur GPU, version 1 | **Échec** : la machine n'avait pas accès à Internet. Quota utilisé : 0 s. Le compte doit sans doute être vérifié par téléphone |
| 2 janvier 2027 | GitHub, référence en 4 bits, [53223338079](https://github.com/divinio28/DivNova/actions/runs/53223338079) | **Échec** : moteur d'inférence pas encore publié dans sa dernière version. Version fixe depuis |
| 2 janvier 2027 | GitHub, référence en 4 bits, [53224161252](https://github.com/divinio28/DivNova/actions/runs/53224161252) | Réussi : [trois modèles comparés](reports/models/2027-01-02-baseline/README.md) |
| 2 janvier 2027 | Kaggle, essai `math-001`, Gemma 4 E2B, 30 étapes prévues | **Échec : mémoire GPU insuffisante, aucune étape faite.** Quota utilisé : 491 s. Deux défauts du code : le modèle témoin était converti en 32 bits, et l'erreur était calculée aussi sur la question. Corrigés et testés sans GPU ; à confirmer par un nouvel essai |

## English

**The cycle**: a reference kept in `models/registry.json` (none today, and no version is ever deleted) → the same questions for every version → results by task, subject, level and language → new checked data for the weak points only → LoRA training → paired comparison, answer by answer → blind reading of exercises and explanations → promotion or refusal.

**Promoted only if all of this holds**: progress shown overall (p < 0.01); no subject, level or language clearly worse; better blind reading without more serious mistakes; the sealed final set passed once; measurements on a real phone. A gain in one subject never makes up for a loss in another.

**Data**: the final test never trains; no learner answer is collected; added solutions come from the calculation engine, which works them out twice, never from a model. A licence shown on Kaggle proves nothing, so each one is read at its source. PIAF adds 3,333 French questions; its Wikipedia passages are share-alike and can be left out with one setting.

**Limits**: only 20 test courses, written for this project and not reviewed by a teacher; no training data for explanations; almost nothing outside mathematics for exercises with solutions.

**Towards the phone**: the baseline is already measured in 4 bits; the adapted model is merged, converted and asked the same questions again; distillation only keeps what an engine has verified, or a person for explanations; `llama.cpp` behind the Rust bridge, as an optional download. None of the candidates fits the present limits of the model gate (150 MB, 400 MB of memory); changing them is the maintainer's decision, after measurements on a phone.

**Baseline, 2 January 2027**: out of 40 exercises and explanations read blind, 27 serious mistakes for Qwen3.5-0.8B, 16 for Qwen3.5-2B and none for Gemma 4 E2B, which becomes the starting model ([report](reports/models/2027-01-02-baseline/README.md)).

The [table of candidates](#candidats) and the [log, failures included](#journal) are above.
