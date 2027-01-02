# Registre des sources · Register of sources

Examiné le 2027-01-01. Fabriqué par `python3 corpus.py register` : modifier `sources.json`, pas ce fichier. « À vérifier » et « — » veulent dire que l'information n'a pas été établie.

## Entraînement

| Source | Matière | Niveau | Langue | Format | Volume | Licence | Réutilisation | Entraînement | Restrictions | Vérifié dans |
|---|---|---|---|---|---|---|---|---|---|---|
| [Exercices du moteur de calcul DivNova](https://github.com/divinio28/DivNova) | Mathématiques | Collège, lycée | fr, en | JSONL | illimité ; 26 240 tirés | Apache-2.0 | Libre | oui | 28 compétences seulement ; énoncés fabriqués par gabarits | code du dépôt |
| [GSM8K](https://github.com/openai/grade-school-math) | Mathématiques | Primaire, collège | en | JSONL | 8 792 problèmes résolus | MIT | Garder la mention de licence | oui | Contexte et unités des États-Unis | fichier de licence lu |
| [MathDial](https://github.com/eth-nlped/mathdial) | Mathématiques, erreurs d'élèves | Collège | en | JSONL | 2 861 dialogues | CC-BY-4.0 | Citer les auteurs | oui | Les élèves sont joués par un modèle de langue ; les enseignants sont réels. Problèmes tirés de GSM8K | README du dépôt, licence corrigée en novembre 2026 |
| [PIAF 1.0](https://github.com/etalab-ia/piaf-code) | Histoire, sciences, géographie, arts, société | Culture générale | fr | JSON | 3 835 questions sur 191 pages de Wikipédia | MIT (questions) ; CC-BY-SA (passages de Wikipédia) | Citer ; partager à l'identique les passages | oui, séparable du reste | Questions de lecture, pas exercices scolaires ; certaines mal tournées | fichier de licence lu ; origine des passages lue dans la présentation du projet |
| [MBPP](https://github.com/google-research/google-research/tree/master/mbpp) | Programmation Python | Débutant | en | JSONL | 974 exercices avec tests | CC-BY-4.0 | Citer les auteurs | oui | Énoncés d'une phrase | README de google-research : tous ses jeux de données en CC BY 4.0 |
| [Exercism, parcours Python](https://github.com/exercism/python) | Programmation Python | Autonomie | en | Markdown, Python | environ 140 exercices avec solution et tests | MIT | Garder la mention de licence | oui | Anglais seulement | fichier de licence lu |

## Évaluation seulement

| Source | Matière | Niveau | Langue | Format | Volume | Licence | Réutilisation | Entraînement | Restrictions | Vérifié dans |
|---|---|---|---|---|---|---|---|---|---|---|
| [MGSM](https://github.com/google-research/url-nlp) | Mathématiques | Primaire, collège | fr, en | TSV | 250 problèmes traduits par des humains | CC-BY-4.0 | Citer les auteurs | test seulement | Vient du test de GSM8K : ne doit jamais entraîner | fichier de licence lu |
| [SVAMP](https://github.com/arkilpatel/SVAMP) | Mathématiques | Primaire | en | JSON | 1 000 problèmes | MIT | Garder la mention de licence | test seulement | Variantes faites pour piéger un modèle | fichier de licence lu |
| [HumanEval](https://github.com/openai/human-eval) | Programmation Python | Débutant, intermédiaire | en | JSONL | 164 fonctions avec tests | MIT | Garder la mention de licence | test seulement | Référence publique : sans doute déjà vue par les modèles préentraînés | fichier de licence lu |
| [TheoremQA](https://github.com/wenhuchen/TheoremQA) | Mathématiques, physique, informatique, finance | Université | en | JSON | 800 questions, dont 159 écrites par les auteurs | MIT annoncée | Seulement la partie des auteurs | test seulement | Le reste vient de manuels et de sites : droits non clairs, écarté | fichier de licence lu ; origine lue question par question |
| [UML classes and specs](https://github.com/songyang-dev/uml-classes-and-specs) | UML | Université | en | CSV | 649 phrases reliées à des fragments | MIT | Garder la mention de licence | test seulement | Les diagrammes eux-mêmes sont ailleurs | fichier de licence lu |
| [Cours courts de DivNova](https://github.com/divinio28/DivNova) | 12 matières | Collège à université | fr, en | JSONL | 20 passages | Apache-2.0 | Libre | test seulement | Peu nombreux ; écrits pour ce test, non relus par un enseignant | code du dépôt |

## Utilisable, pas encore collecté

| Source | Matière | Niveau | Langue | Format | Volume | Licence | Réutilisation | Entraînement | Restrictions | Vérifié dans |
|---|---|---|---|---|---|---|---|---|---|---|
| [Cahiers de vacances Coopmaths](https://coopmaths.fr) | Mathématiques | Collège, lycée | fr | PDF | quelques cahiers corrigés | CC-BY-SA | Citer, partager à l'identique | oui, dans une partie séparée | Site non joignable d'ici | mention dans les cahiers 2025 |
| [Wikibooks et Wikiversité](https://fr.wikibooks.org) | Toutes matières | Collège à université | fr, en | XML | — | CC-BY-SA-4.0 | Citer, partager à l'identique | oui, dans une partie séparée | Téléchargement impossible d'ici ; qualité très inégale | conditions de Wikimedia, à relire au téléchargement |
| [Common Corpus](https://huggingface.co/datasets/PleIAs/common_corpus) | Toutes matières | Non classé | fr, en et autres | Parquet | environ 2 000 milliards de tokens | ouverte ou domaine public, par document | Filtrer par licence | préentraînement seulement | Textes, pas exercices ; bien trop grand pour notre usage | article des auteurs |

## Demander une autorisation ou vérifier

| Source | Matière | Niveau | Langue | Format | Volume | Licence | Réutilisation | Entraînement | Restrictions | Vérifié dans |
|---|---|---|---|---|---|---|---|---|---|---|
| [sanaa-11/math-dataset](https://huggingface.co/datasets/sanaa-11/math-dataset) | Mathématiques | Collège | fr | Parquet | 3 630 exercices corrigés | aucune indiquée | Non claire | non | Utile sur le fond : demander la licence à l'auteur | page du dataset |
| [Bridge](https://github.com/rosewang2008/bridge) | Mathématiques, erreurs d'élèves | Primaire | en | JSON | 700 échanges | MIT | Garder la mention de licence | à décider | Vrais échanges avec des enfants, même anonymisés : examiner la vie privée d'abord | fichier de licence lu |
| [MathALÉA](https://github.com/mathalea/mathalea) | Mathématiques | Primaire à lycée | fr | TypeScript | générateurs d'exercices | AGPL-3.0 | Incompatible avec le code Apache 2.0 de DivNova | à décider | Peut guider la couverture des programmes, pas être copié | fichier de licence lu |
| [Manuels Sésamath](https://manuel.sesamath.net) | Mathématiques | Collège | fr | PDF, ODT | plusieurs manuels avec corrigés | GNU FDL (éditions 2006 à 2009) | Citer, partager à l'identique | à décider | Licence des éditions récentes à vérifier sur chaque volume ; site non joignable d'ici | annonces de l'association |
| [Exo7](https://github.com/exo7math) | Mathématiques | Licence | fr | LaTeX | cours et exercices corrigés | CC-BY-NC-SA-4.0 | Pas d'usage commercial | non sans accord | Excellente source : demander l'accord des auteurs | site des auteurs, à relire fichier par fichier |
| [French Instruct](https://github.com/angeluriot/French_instruct) | Général | Non classé | fr | Parquet | — | à vérifier | À vérifier | à décider | Page non lue : limite du service de lecture | non vérifiée |

## Écarté

| Source | Matière | Niveau | Langue | Format | Volume | Licence | Réutilisation | Entraînement | Restrictions | Vérifié dans |
|---|---|---|---|---|---|---|---|---|---|---|
| [OpenStax](https://openstax.org) | Toutes matières | Lycée, université | en, es, pl | Web, PDF, CNXML | des dizaines de manuels | CC-BY-NC-SA-4.0 | Pas d'usage commercial, partage à l'identique | non | L'éditeur écrit que ses livres ne peuvent pas entraîner un modèle de langue sans sa permission | pages officielles et fichier de licence du dépôt |
| [MATH (Hendrycks)](https://github.com/hendrycks/math) | Mathématiques | Lycée, concours | en | JSON | 12 500 problèmes | MIT annoncée | Contestée | non | Retiré de Hugging Face après une plainte pour droit d'auteur ; ses traductions françaises ont le même défaut | page Hugging Face désactivée |
| [SciBench](https://github.com/mandyyyyii/scibench) | Physique, chimie, mathématiques | Université | en | JSON | quelques centaines de problèmes | MIT annoncée | Non claire | non | Problèmes tirés de manuels protégés | fichier de licence lu, origine connue |
| [ScienceQA](https://github.com/lupantech/ScienceQA) | Sciences | Primaire à lycée | en | JSON, images | environ 21 000 QCM | CC-BY-NC-SA-4.0 | Pas d'usage commercial | non | QCM seulement, et non commercial | README du dépôt |
| [MultiPL-E](https://github.com/nuprl/MultiPL-E) | Programmation | Débutant | en | JSONL | — | BSD avec restriction d'apprentissage | Interdit l'entraînement | non | Peut servir à tester, pas à entraîner | fichier de licence lu |
| [ModelSet](https://github.com/modelset/modelset-dataset) | UML, modèles | Université | en | Ecore, UML | plusieurs milliers de modèles | LGPL-3.0 | Droits de chaque modèle non établis | non | Modèles récoltés dans des dépôts publics | fichier de licence lu |
| [Cours de 6e fourni par l'utilisateur](https://www.capes-de-maths.com) | Mathématiques | 6e | fr | PDF | 82 pages | CC-BY-NC-ND-4.0 | Ni modification, ni usage commercial | non | Sert à comprendre le besoin et à essayer l'import ; son texte n'est pas dans le dépôt | dernière page du document |
