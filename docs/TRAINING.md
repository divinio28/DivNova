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
3. Laisser `MODE = "check"`, puis *Save Version → Save & Run All*. Le modèle ouvert répond à un échantillon de questions. **Rien n'est entraîné.**
4. Lire `lora-001/rapport.md` dans *Output* : notes par source, tâche et langue, avec des réponses justes et fausses.
5. **S'arrêter là.** L'entraînement est verrouillé : il est refusé tant que le mainteneur n'écrit pas lui-même `MODE = "train"` **et** `ALLOW_TRAINING = True`.
6. Plus tard, pour entraîner : *Add Input → Your Work → ce notebook*, ces deux réglages, puis *Save & Run All*. Le programme s'arrête avant 10 heures et garde son dernier point. Session coupée : refaire cette étape, il reprend au dernier point.

`SPEED_STEPS = 30` ajoute au contrôle quelques pas d'entraînement aussitôt jetés, pour estimer la durée. Éteint par défaut.

Ne rien installer de payant, ne jamais coller de mot de passe ni de clé dans une cellule.

**English.** The [notebook](../models/training/kaggle/divnova-training.ipynb) has **never run on Kaggle**, only dry on a processor with a tiny random model. It needs no password, key or bank card. Import it (*Create → New Notebook → File → Import Notebook*), keep it private, choose *GPU T4 x2* and *Internet on*. Keep `MODE = "check"` and run: the open model answers a sample of questions and **nothing is trained**. Read `lora-001/rapport.md` in *Output*, then stop there. Training is locked: it is refused until the maintainer writes both `MODE = "train"` **and** `ALLOW_TRAINING = True`. To go on after an interruption, add the output of the notebook as input and run again. `SPEED_STEPS = 30` adds a few training steps, thrown away at once, to estimate the time; it is off by default.

## Suivi

[Expériences](experiments/EXPERIMENTS_INDEX.md) · [Entraînements](reports/TRAINING_HISTORY.md) · [Tests](reports/TEST_HISTORY.md) · [Comparaison](reports/MODEL_COMPARISON.md) (français) et [anglais](reports/MODEL_COMPARISON_EN.md) · [Analyse des erreurs](reports/ERROR_ANALYSIS.md) · Études : [modèle](research/MODEL_RESEARCH.md), [données](research/DATASET_RESEARCH.md), [entraînement](research/TRAINING_RESEARCH.md), [services](research/CLOUD_INFRASTRUCTURE.md)
