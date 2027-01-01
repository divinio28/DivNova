# Entraînement

Tout se passe dans le cloud, sans frais. Rien n'est à télécharger sur l'ordinateur du mainteneur.

## Lancer une expérience

1. Ajouter `models/training/configs/NOM.json` : hypothèse, changement, architecture, réglages.
2. GitHub → Actions → **Modèle** → *Run workflow*, branche `phase-1/foundations`, nom de l'expérience.

Le workflow vérifie le quota de stockage, refabrique le dataset et le compare à son empreinte, lance les tests, entraîne en **deux sessions** (la seconde reprend à partir du checkpoint distant de la première), évalue, écrit le rapport et l'enregistre dans le dépôt. Un échec est consigné lui aussi.

Une simple modification du dossier `models` ne lance que les vérifications.

## Garanties

| | |
|---|---|
| Reprise exacte | Un test vérifie que s'arrêter deux fois donne exactement les mêmes poids qu'un entraînement continu |
| Traçabilité | Commit, dataset, configuration, durée, machine, métriques et SHA-256 du modèle dans chaque rapport |
| Pas d'écrasement | Un nouvel essai du même nom devient `NOM-r2` |
| Régressions | Tout recul de plus de 3 points est signalé dans le rapport |
| Quotas | Arrêt au-delà de 400 Mo d'artefacts, pour 500 Mo gratuits |

## Rétention

Checkpoint de passage : 7 jours. Modèle évalué et mesures : 90 jours, le maximum. Aucun poids dans Git. Ensuite, un modèle se refabrique à partir de son commit, de sa graine et du dataset ; des processeurs différents peuvent donner des poids légèrement différents. Un stockage durable (Hugging Face) attend la configuration des accès.

## Essayer sans GitHub

```bash
cd models/training
python3 -m venv venv && venv/bin/pip install -r requirements.txt
venv/bin/python generate.py && venv/bin/python check_dataset.py
venv/bin/python -m unittest
venv/bin/python train.py 001 --stop-after 250
```

## Corpus pédagogique et adaptation LoRA

Étude, couverture et plan : [EDUCATIONAL_DATA](research/EDUCATIONAL_DATA.md). Le corpus v3 se refabrique avec `models/corpus/corpus.py`. L'adaptation (`finetune.py`) s'arrête et reprend à l'identique ; elle n'a tourné qu'à blanc. Rien ne démarre tout seul.

### Sur Kaggle, sans frais

Le notebook est [`divnova-training.ipynb`](../models/training/kaggle/divnova-training.ipynb). Il n'a **jamais tourné sur Kaggle** : seulement à blanc, sur un processeur, avec un minuscule modèle au hasard. Il ne demande ni mot de passe, ni clé, ni carte bancaire.

1. Sur Kaggle : *Create → New Notebook*, puis *File → Import Notebook*, et choisir ce fichier. Le garder privé.
2. À droite, *Accelerator → GPU T4 x2* et *Internet → On*. Kaggle demande un numéro de téléphone vérifié. Lire le quota restant.
3. Laisser `MODE = "check"`, puis *Save Version → Save & Run All*. Cette session mesure le modèle ouvert seul et n'entraîne rien.
4. Regarder le résultat dans *Output* avant de continuer.
5. Pour entraîner : *Add Input → Your Work → ce notebook*, `MODE = "train"`, puis *Save & Run All*. Le programme s'arrête avant 10 heures et garde son dernier point.
6. Session coupée ou terminée avant la fin : refaire l'étape 5. Il reprend au dernier point.

Ne rien installer de payant, ne jamais coller de mot de passe ni de clé dans une cellule.

**English.** The [notebook](../models/training/kaggle/divnova-training.ipynb) has **never run on Kaggle**, only dry on a processor with a tiny random model. It needs no password, key or bank card. Import it (*Create → New Notebook → File → Import Notebook*), keep it private, choose *GPU T4 x2* and *Internet on*. Run once with `MODE = "check"`, which measures the open model and trains nothing, and read the output. To train, add the output of that notebook as input, set `MODE = "train"` and run again; repeat the same step to go on after an interruption.

## Suivi

[Expériences](experiments/EXPERIMENTS_INDEX.md) · [Entraînements](reports/TRAINING_HISTORY.md) · [Tests](reports/TEST_HISTORY.md) · [Comparaison](reports/MODEL_COMPARISON.md) (français) et [anglais](reports/MODEL_COMPARISON_EN.md) · [Analyse des erreurs](reports/ERROR_ANALYSIS.md) · Études : [modèle](research/MODEL_RESEARCH.md), [données](research/DATASET_RESEARCH.md), [entraînement](research/TRAINING_RESEARCH.md), [services](research/CLOUD_INFRASTRUCTURE.md)
