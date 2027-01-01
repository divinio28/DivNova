# Données pédagogiques et entraînement · Educational data and training

[Français](#français) · [English](#english)

**Statut : expérimental.** Corpus v3 construit et vérifié ; **aucun modèle n'a encore été entraîné dessus.** / **Status: experimental.** Corpus v3 built and checked; **no model has been trained on it yet.**

## Français

Le 1er janvier 2027. Recherche suivante : [vingt sources comparées](CORPUS_SOURCES.md). Registre complet, licence par licence : [SOURCES.md](../../models/corpus/SOURCES.md).

### Ce que la recherche a changé

- **OpenStax est écarté.** Ses manuels sont maintenant en CC BY-NC-SA et l'éditeur interdit l'entraînement d'un modèle de langue sans sa permission.
- **MATH est écarté**, avec ses traductions françaises : retiré de Hugging Face après une plainte pour droit d'auteur.
- **Une licence annoncée ne suffit pas.** TheoremQA est en MIT, mais 617 de ses 800 questions viennent de livres ou de sites : seules celles des auteurs sont gardées. SciBench est écarté pour la même raison.
- **Le français manque.** Les bonnes sources francophones (Exo7, Sésamath, MathALÉA, un corpus de 3 630 exercices) demandent un accord ou une vérification. C'est le principal frein.

### Corpus v3

| | Exemples |
|---|---:|
| Entraînement | 25 837 |
| Validation | 1 104 |
| Test | 6 570 |

Trois parties séparées : connaissances (rien pour l'instant), exemples d'entraînement, tests. Les fichiers ne sont pas dans Git : ils se refabriquent à l'identique, et leurs [empreintes](../../models/datasets/manifest_v3.json) sont vérifiées.

| Source | Lus | Gardés | Vérification faite par DivNova |
|---|---:|---:|---|
| Moteur de calcul DivNova (fr, en) | 23 672 | 23 672 | Déjà calculés deux fois |
| GSM8K | 8 792 | 8 335 | 27 996 calculs refaits exactement, aucun faux ; 457 problèmes écartés car leur réponse ne se suit pas par le calcul |
| MathDial | 2 861 | 2 820 | La réponse de l'élève est vraiment fausse, l'erreur est décrite |
| SVAMP | 1 000 | 999 | Une équation fausse trouvée |
| MBPP, HumanEval, Exercism | 1 289 | 1 284 | Programmes **exécutés** avec leurs tests ; 5 refusés |
| MGSM (fr) | 250 | 250 | Même réponse en français et en anglais |
| TheoremQA | 800 | 156 | Droits et image, question par question |
| UML | 649 | 647 | Validés par une seconde personne selon les auteurs |

**Fuites évitées :** 403 exemples d'entraînement étaient trop proches d'un test, dont 321 de GSM8K repris dans le test de MathDial. Trois compétences entières du moteur ne sont jamais montrées à l'entraînement.

**Contrôle du contrôle :** sur 60 programmes sabotés, 57 sont repérés. Le premier barème refusait de bonnes réponses (grands nombres, nombres en lettres) : il a été corrigé et accepte maintenant toutes les réponses de référence qu'un calcul peut juger.

### Couverture réelle

| Matière | Entraînement | Test | Conclusion |
|---|---|---|---|
| Mathématiques, primaire et collège | fr : moteur DivNova seulement · en : oui | fr, en | Partielle |
| Mathématiques, lycée | Moteur DivNova seulement | fr, en | Faible |
| Mathématiques, université | Non | en, 95 questions | Non couverte |
| Programmation Python | en, 483 exercices | en | Faible |
| UML | Non | en | Non couverte |
| Informatique, finance, physique | Non | en, 61 questions | Non couvertes |
| Toutes les autres matières | Non | Non | **Non couvertes** |

Niveaux : rien pour le master, le doctorat et la formation professionnelle. Types : problèmes, erreurs d'élèves, code. Ni examens, ni démonstrations, ni images, ni cartes.

### Quel modèle

| Modèle | Licence | Français | Taille sur le téléphone | Avis |
|---|---|---|---|---|
| Qwen3.5 0,8B | Apache 2.0 | oui | 0,5 Go environ en 4 bits | **Premier essai** : le plus petit, licence claire |
| Gemma 4 E2B | Apache 2.0 | oui | 2,6 Go environ | Second essai : meilleur a priori, trop lourd pour beaucoup de téléphones |
| LFM2.5 1,2B | LFM Open License, limite au-delà de 10 M$ de revenus | oui | 0,7 Go environ | Écarté au départ : licence moins libre que celle de DivNova |
| Entraîné de zéro | – | – | – | Écarté : les expériences 001 à 003 en montrent les limites |

Tailles et vitesses viennent des fiches publiques ; rien n'a été mesuré par DivNova. Jugement propre du français : à faire, c'est le rôle du test.

### Rôle du modèle : peu, mais vérifiable

Le moteur Rust choisit les nombres, calcule et corrige. Le modèle écrit ce qu'un calcul ne sait pas écrire, et le moteur contrôle :

1. **Situation** : le moteur donne les calculs, le modèle écrit l'histoire. Refusée si un nombre manque ou si le résultat est donné.
2. **Erreur** : dire en mots où l'élève s'est trompé, quand le moteur a situé la ligne.
3. **Programme** : accepté seulement si les tests passent.
4. **Résoudre** : sert à mesurer le modèle, pas à remplacer le moteur.

Un seul modèle adapté d'abord. Des modèles spécialisés ne se justifient que si une mesure le montre.

### Plan d'entraînement

| | Étape | État |
|---|---|---|
| 1 | Corpus, barème, tests | Fait |
| 2 | Chaîne LoRA : arrêt, reprise, évaluation | Fait **à blanc** avec un modèle minuscule aléatoire : reprise identique au bit près. Rien ne dit encore ce que vaut le vrai modèle |
| 3 | Mesurer Qwen3.5 0,8B **sans** adaptation | Attend un accès GPU |
| 4 | Expérience `lora-001`, puis comparaison sur les mêmes questions | Attend un accès GPU |
| 5 | Relire à la main 50 situations et 50 explications par langue | Avec un enseignant |
| 6 | Mesurer taille, mémoire et vitesse sur un téléphone | Si l'étape 4 réussit |

**Accepté si** le modèle adapté dépasse nettement le modèle ouvert sur les situations, sans perdre plus de 2 points sur MGSM en français. Sinon l'échec est publié et le modèle n'entre pas dans l'application.

Kaggle gratuit, d'après plusieurs sources récentes : deux cartes T4, environ 30 heures par semaine, sessions de 12 heures, téléphone vérifié, sans carte bancaire. La P100 a été retirée le 15 septembre 2026. Le quota exact se lit dans le compte avant chaque session. Le lanceur ([`models/training/kaggle`](../../models/training/kaggle/run.py)) s'arrête avant la limite et reprend au dernier point ; il n'a pas encore tourné sur Kaggle.

### Ce qui demande une décision du mainteneur

- Lancer lui-même la session de contrôle sur Kaggle ([mode d'emploi](../TRAINING.md)). Aucun mot de passe ni clé n'est nécessaire.
- Écrire aux auteurs d'Exo7, de Sésamath, de CoopMaths et du corpus `sanaa-11` : c'est ce qui ferait le plus progresser le français.
- Accepter ou non des sources en partage à l'identique (Wikibooks, CoopMaths), dans une partie séparée.
- Bridge contient de vrais échanges avec des enfants : ne pas l'utiliser sans examen de la vie privée.

### Refaire

```bash
cd models/corpus
python3 corpus.py fetch && python3 corpus.py check
cd ../training
python finetune.py train essai-lora     # à blanc, sans GPU ni téléchargement
```

## English

Next step of the search: [twenty sources compared](CORPUS_SOURCES.md#english).

1 January 2027. Full register, licence by licence: [SOURCES.md](../../models/corpus/SOURCES.md) (French).

### What the research changed

- **OpenStax is out.** Its books are now CC BY-NC-SA, and the publisher forbids training a language model without its permission.
- **MATH is out**, with its French translations: disabled on Hugging Face after a copyright notice.
- **A stated licence is not enough.** TheoremQA is MIT, but 617 of its 800 questions come from books or websites: only the authors' own are kept. SciBench is out for the same reason.
- **French is missing.** The good French sources need an agreement or a check. This is the main obstacle.

### Corpus v3

25,837 training, 1,104 validation and 6,570 test examples, rebuilt identically from pinned versions. DivNova worked out 27,996 calculations of GSM8K again (none wrong, 457 problems dropped because their answer cannot be followed), ran 1,289 programs with their tests (5 refused), found one wrong equation in SVAMP, and checked that every learner mistake kept from MathDial is a real one. 403 training examples were too close to a test and were removed.

**Real coverage:** mathematics up to lower secondary, partly; upper secondary and Python, weakly. French training data comes from DivNova's own engine only. **Every other subject is not covered**, nor are master's, doctorate and vocational levels, exams, proofs, pictures and maps.

### Model and role

First trial: Qwen3.5 0.8B (Apache 2.0, about 0.5 GB in 4 bits). Then Gemma 4 E2B (Apache 2.0, about 2.6 GB). LFM2.5 1.2B is set aside for its licence. Sizes come from public pages; DivNova has measured nothing on a phone.

The Rust engine chooses the numbers, works out and corrects. The model writes what a calculation cannot write, and the engine checks it: a situation for given calculations, a mistake put into words, a program that must pass its tests.

### Training

The LoRA chain is tried **dry** on a tiny random model: a stopped training goes on with exactly the same weights. Measuring the open model, then experiment `lora-001`, wait for the maintainer to start the [Kaggle notebook](../TRAINING.md). **Accepted if** the adapted model clearly beats the open one on situations without losing more than 2 points on French MGSM. Otherwise the failure is published and the model stays out of the app. Current free Kaggle limits, as recent sources report them: two T4 cards, about 30 hours a week, 12-hour sessions, verified phone, no bank card.
