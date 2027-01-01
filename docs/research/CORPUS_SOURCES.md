# Vingt sources pour le corpus · Twenty sources for the corpus

[Français](#français) · [English](#english)

**Statut : recherche documentaire du 1er janvier 2027.** Rien n'a été ajouté au corpus et aucun modèle n'a été entraîné. / **Status: desk research of 1 January 2027.** Nothing was added to the corpus and no model was trained.

## Français

### Ce qu'il faut retenir

- **Le français a enfin une grande source possible** : les questions de MathALÉA publiées par le CEA. Leur licence annoncée et celle du logiciel diffèrent ; il faut l'accord des auteurs avant de s'en servir.
- **Les manuels ouverts existent surtout en anglais.** Siyavula couvre de vrais programmes de collège et de lycée, avec une licence simple.
- **Les erreurs d'apprenants restent rares** : deux jeux de mathématiques, en anglais.
- **Aucune bonne source trouvée** pour l'histoire-géographie, la philosophie, la comptabilité, le droit enseigné, l'anatomie, les cartes et l'UML en français.

« Usage commercial » dit ce que permet la licence. « Entraînement » est notre proposition : les licences Creative Commons ne parlent pas de l'entraînement, et ceci n'est pas un avis juridique. « À part » veut dire dans un ensemble séparé, avec partage à l'identique.

### Comparaison

| | Source | Licence | Usage commercial | Entraînement | Matières, niveaux | Langues | Volume | Qualité et vérification | Catégorie |
|---|---|---|---|---|---|---|---|---|---|
| 1 | [MathALÉA, questions et réponses](https://huggingface.co/collections/cea-list-ia/french-math-datasets) (CEA) | CC BY-SA 4.0, d'après l'[article](https://talnarchives.atala.org/ateliers/2026/IAEDU/5.pdf) ; le code du générateur est en AGPL | oui | Oui, à part ; écart de licence à lever avec les auteurs | Maths, CM1 à terminale | fr | 342 718 questions avec réponse | Recalcul par DivNova | Exercices, corrections |
| 2 | [Siyavula](https://www.siyavula.com/read), versions sans marque | CC BY 3.0, lue sur le site. Versions de marque : CC BY-ND, exclues | oui | Oui | Maths 10 à 12, physique-chimie 10 à 12, sciences 4 à 9, SVT 10 | en | Manuels ePUB | Manuels scolaires complets ; réponses à recalculer | Connaissances, exercices |
| 3 | [OpenSciEd](https://openscied.org/knowledge/how-can-educators-use-open-educational-resources), collège seulement | CC BY 4.0 ; primaire et lycée en CC BY-NC, exclus | oui, collège | Oui, après lecture de chaque unité | Sciences, collège | en | Unités avec guides d'enseignant | Essayé en classe d'après l'éditeur | Explications, schémas |
| 4 | [The Carpentries](https://github.com/swcarpentry) | CC BY 4.0, fichier lu | oui | Oui | Terminal, Git, SQL | en | 130 exercices et 115 solutions dans 4 leçons comptées | Exécuter les commandes et le SQL | Exercices, corrections |
| 5 | [Exercism](https://github.com/exercism), 6 autres parcours | MIT, fichiers lus | oui | Oui | Java, JavaScript, C, Rust, Kotlin, SQLite | en | 653 exercices avec tests | Les tests s'exécutent | Exercices, correction |
| 6 | [Open Logic Project](https://github.com/OpenLogicProject/OpenLogic) | CC BY 4.0, fichier lu | oui | Oui | Logique, ensembles, calculabilité ; licence, master | en | 438 exercices, sans correction repérée | Manuel universitaire ; réponses absentes | Connaissances, preuves |
| 7 | [MAP, erreurs en mathématiques](https://huggingface.co/datasets/kaggle-map/data/discussions/2) | MIT annoncée | oui | **À décider** : écrits de vrais élèves | Maths, CM1 à 4e environ | en | Plus de 52 000 explications, 15 questions | Notées par des experts ; très peu de questions différentes | Erreurs d'apprenants |
| 8 | [MaE, idées fausses en algèbre](https://huggingface.co/datasets/nanote/algebra_misconceptions) | MIT annoncée | oui | Oui | Algèbre, collège | en | 220 exemples, 55 idées fausses | Conçu par des chercheurs | Erreurs d'apprenants |
| 9 | [African Storybook](https://github.com/global-asp/asp-source) | CC BY ou CC BY-NC, récit par récit | récits CC BY | Oui, récits CC BY seulement | Lecture, primaire | fr, en et langues africaines | Environ 100 récits en français et 320 en anglais sous CC BY | Relus par le projet ; paires traduites | Lecture, bilingue |
| 10 | [Kubernetes, documentation](https://github.com/kubernetes/website) | CC BY 4.0, fichier lu | oui | Oui | DevOps, professionnel | en, fr en partie | 490 fichiers en français | Technique, peu pédagogique | Connaissances |
| 11 | [Service-Public](https://www.service-public.gouv.fr/partenaires/comarquage), fiches | Licence Ouverte | oui | Oui, avec source et date | Droits et démarches en France | fr | Jeu complet téléchargeable | Officiel, mais change souvent et ne vaut que pour la France | Connaissances |
| 12 | [Wikilivres et Wikiversité](https://meta.wikimedia.org/wiki/Data_dumps) | CC BY-SA 4.0, à relire au téléchargement | oui | Oui, à part | Toutes matières | fr, en | Copies mensuelles ; volume non mesuré | Très inégale : tri et relecture | Connaissances, exercices |
| 13 | [Common Pile](https://huggingface.co/collections/common-pile/common-pile-v01-raw-data) : LibreTexts, Pressbooks, OER Commons | CC BY ou CC BY-SA, par document | oui | Oui, à part, après contrôle de l'origine | Sciences, économie, gestion, santé… | en surtout | 62 300 pages LibreTexts, 9 340 OER Commons | Filtré pour les licences, pas pour la pédagogie | Connaissances |
| 14 | [OpenIntro Statistics](https://github.com/OpenIntroStat/openintro-statistics) | CC BY-SA 3.0, fichier lu | oui | Oui, à part | Statistiques, licence | en | 385 exercices | Manuel reconnu ; calculs à refaire | Exercices, connaissances |
| 15 | [Dive into Deep Learning](https://github.com/d2l-ai/d2l-en) | CC BY-SA 4.0, fichier lu ; code sous une licence libre à part | oui | Oui, à part | Intelligence artificielle | en | 165 parties avec exercices | Code exécutable | Connaissances, code |
| 16 | [MDN](https://github.com/mdn/translated-content) | CC BY-SA 2.5, fichier lu | oui | Oui, à part | Web : HTML, CSS, JavaScript | fr, en | 8 027 fichiers en français | Référence technique | Connaissances, code |
| 17 | [OWASP](https://github.com/OWASP/CheatSheetSeries), guides | CC BY-SA 4.0, fichier lu | oui | Oui, à part, versant défense | Cybersécurité | en | Environ 750 fichiers dans deux guides | Écrit par des professionnels | Connaissances |
| 18 | [Exo7](https://github.com/exo7math/exercices-exo7) | CC BY-NC-SA 4.0 | **non** | Seulement avec l'accord des auteurs | Maths, licence | fr | 2 653 paires question et réponse d'après l'article cité en 1 | Écrit par des enseignants | Exercices, corrections |
| 19 | [Sésamath](https://manuel.sesamath.net) | GNU FDL pour d'anciennes éditions ; récentes à vérifier | à vérifier | À demander | Maths, collège | fr | Manuels avec corrigés | Écrit par des enseignants | Manuels, exercices |
| 20 | [Socratic Debugging](https://github.com/taisazero/socratic-debugging-benchmark) | **aucune licence trouvée** dans le dépôt | non établi | À demander | Python, débutant | en | Dialogues enseignant-élève sur des erreurs | Présenté en conférence | Dialogues, erreurs |

Déjà dans le corpus v3 : moteur DivNova, GSM8K, MathDial, MBPP, parcours Python d'Exercism ([registre](../../models/corpus/SOURCES.md)).

« Fichier lu » : la licence a été lue dans le dépôt lui-même. Les volumes sans autre mention y ont été comptés. Le reste vient des pages liées et n'a pas été vérifié sur les données.

### Écartées

| Source | Raison |
|---|---|
| [OpenStax](https://openstax.org) | Interdit l'entraînement d'un modèle de langue |
| [Alloprof](https://huggingface.co/datasets/antoinelb7/alloprof) | Deux licences contradictoires sur la même page, MIT et CC BY-NC-SA ; questions posées par de vrais élèves |
| [Vie publique](https://www.vie-publique.fr/utiliser-nos-contenus) | Réutilisation permise sans modifier le contenu : lecture possible, exercices dérivés non |
| [FAO](https://www.fao.org/publications/about-fao-publishing/permissions/) | La page des droits limite aux usages non commerciaux, sauf mention contraire : à voir publication par publication |
| [Annales du baccalauréat](https://eduscol.education.gouv.fr/5199/annales-des-epreuves-du-baccalaureat-des-voies-generale-et-technologique) | Droit de réutilisation non établi |
| OpenSciEd primaire et lycée, Pro Git en français | Pas d'usage commercial |

### Stratégie proposée

1. **Demander d'abord** : CEA et MathALÉA, Exo7, Sésamath, Socratic Debugging. C'est gratuit et c'est ce qui change le plus le français.
2. **Trois ensembles qui ne se mélangent pas** : libre (CC BY, MIT), partage à l'identique (CC BY-SA), évaluation seule.
3. **Huit catégories séparées** : connaissances, explications, exercices, corrections, erreurs, visuel, raisonnement, évaluation. Un manuel entre dans la recherche documentaire ; il ne devient pas un exemple d'entraînement sans relecture.
4. **Chaque exemple garde** sa source, sa version, sa page ou son fichier, sa licence, sa matière, son niveau et sa langue.
5. **Vérifier avant de garder** : calculs refaits, programmes exécutés, requêtes SQL lancées, unités contrôlées, doublons et fuites vers les tests éliminés.
6. **Petits lots** : 200 exemples par source, relus, avant tout téléchargement complet.
7. **Combler les trous par des personnes** : enseignants pour l'histoire, la philosophie, la gestion et le droit.

Ordre conseillé pour les premiers lots : Carpentries et Exercism (tout se vérifie seul), Siyavula (programmes complets), MaE (erreurs), African Storybook (français et anglais).

L'entraînement attend la place du modèle dans l'application : ce qu'il reçoit, ce qu'il rend et qui le contrôle.

## English

### Main points

- **French finally has one large possible source**: the MathALÉA questions published by CEA. Their announced licence and that of the software differ; the authors must agree before any use.
- **Open textbooks mostly exist in English.** Siyavula covers real school programmes, with a simple licence.
- **Learner mistakes remain rare**: two mathematics sets, in English.
- **No good source found** for history and geography, philosophy, accounting, law teaching, anatomy, maps, and UML in French.

"Commercial use" says what the licence allows. "Training" is our proposal: Creative Commons licences say nothing about training, and this is not legal advice. "Apart" means in a separate set, shared under the same terms.

### Comparison

| | Source | Licence | Commercial use | Training | Subjects, levels | Languages | Volume | Quality and checking | Category |
|---|---|---|---|---|---|---|---|---|---|
| 1 | [MathALÉA questions and answers](https://huggingface.co/collections/cea-list-ia/french-math-datasets) (CEA) | CC BY-SA 4.0 according to the [paper](https://talnarchives.atala.org/ateliers/2026/IAEDU/5.pdf); the code of the generator is AGPL | yes | Yes, apart; the licence gap has to be settled with the authors | Mathematics, ages 9 to 18 | fr | 342,718 questions with answers | Worked out again by DivNova | Exercises, corrections |
| 2 | [Siyavula](https://www.siyavula.com/read), unbranded versions | CC BY 3.0, read on the site. Branded versions: CC BY-ND, excluded | yes | Yes | Mathematics 10–12, physical sciences 10–12, sciences 4–9, life sciences 10 | en | ePUB textbooks | Complete school textbooks; answers to be worked out again | Knowledge, exercises |
| 3 | [OpenSciEd](https://openscied.org/knowledge/how-can-educators-use-open-educational-resources), middle school only | CC BY 4.0; elementary and high school are CC BY-NC, excluded | yes, middle school | Yes, after reading each unit | Science, middle school | en | Units with teacher guides | Tried in classrooms according to the publisher | Explanations, drawings |
| 4 | [The Carpentries](https://github.com/swcarpentry) | CC BY 4.0, file read | yes | Yes | Shell, Git, SQL | en | 130 exercises and 115 solutions in the 4 lessons counted | Run the commands and the SQL | Exercises, corrections |
| 5 | [Exercism](https://github.com/exercism), 6 more tracks | MIT, files read | yes | Yes | Java, JavaScript, C, Rust, Kotlin, SQLite | en | 653 exercises with tests | The tests can be run | Exercises, correction |
| 6 | [Open Logic Project](https://github.com/OpenLogicProject/OpenLogic) | CC BY 4.0, file read | yes | Yes | Logic, sets, computability; bachelor, master | en | 438 exercises, no solution found | University textbook; answers missing | Knowledge, proofs |
| 7 | [MAP, mistakes in mathematics](https://huggingface.co/datasets/kaggle-map/data/discussions/2) | MIT announced | yes | **To decide**: written by real pupils | Mathematics, grades 4–8 | en | Over 52,000 explanations, 15 questions | Scored by experts; very few different questions | Learner mistakes |
| 8 | [MaE, algebra misconceptions](https://huggingface.co/datasets/nanote/algebra_misconceptions) | MIT announced | yes | Yes | Algebra, middle school | en | 220 examples, 55 misconceptions | Designed by researchers | Learner mistakes |
| 9 | [African Storybook](https://github.com/global-asp/asp-source) | CC BY or CC BY-NC, story by story | CC BY stories | Yes, CC BY stories only | Reading, primary | fr, en and African languages | About 100 stories in French and 320 in English under CC BY | Reviewed by the project; translated pairs | Reading, bilingual |
| 10 | [Kubernetes documentation](https://github.com/kubernetes/website) | CC BY 4.0, file read | yes | Yes | DevOps, professional | en, partly fr | 490 files in French | Technical, little teaching | Knowledge |
| 11 | [Service-Public](https://www.service-public.gouv.fr/partenaires/comarquage) sheets | Licence Ouverte | yes | Yes, with source and date | Rights and procedures in France | fr | Complete set to download | Official, but changes often and only holds for France | Knowledge |
| 12 | [Wikibooks and Wikiversity](https://meta.wikimedia.org/wiki/Data_dumps) | CC BY-SA 4.0, to be read again when downloading | yes | Yes, apart | All subjects | fr, en | Monthly copies; volume not measured | Very uneven: sorting and review | Knowledge, exercises |
| 13 | [Common Pile](https://huggingface.co/collections/common-pile/common-pile-v01-raw-data): LibreTexts, Pressbooks, OER Commons | CC BY or CC BY-SA, by document | yes | Yes, apart, after checking the origin | Sciences, economics, management, health… | mostly en | 62,300 LibreTexts pages, 9,340 OER Commons | Filtered for licences, not for teaching | Knowledge |
| 14 | [OpenIntro Statistics](https://github.com/OpenIntroStat/openintro-statistics) | CC BY-SA 3.0, file read | yes | Yes, apart | Statistics, bachelor | en | 385 exercises | Recognised textbook; calculations to redo | Exercises, knowledge |
| 15 | [Dive into Deep Learning](https://github.com/d2l-ai/d2l-en) | CC BY-SA 4.0, file read; code under a separate free licence | yes | Yes, apart | Artificial intelligence | en | 165 parts with exercises | Code can be run | Knowledge, code |
| 16 | [MDN](https://github.com/mdn/translated-content) | CC BY-SA 2.5, file read | yes | Yes, apart | Web: HTML, CSS, JavaScript | fr, en | 8,027 files in French | Technical reference | Knowledge, code |
| 17 | [OWASP](https://github.com/OWASP/CheatSheetSeries) guides | CC BY-SA 4.0, file read | yes | Yes, apart, defence side | Cybersecurity | en | About 750 files in two guides | Written by professionals | Knowledge |
| 18 | [Exo7](https://github.com/exo7math/exercices-exo7) | CC BY-NC-SA 4.0 | **no** | Only with the agreement of the authors | Mathematics, bachelor | fr | 2,653 question and answer pairs according to the paper of row 1 | Written by teachers | Exercises, corrections |
| 19 | [Sésamath](https://manuel.sesamath.net) | GNU FDL for old editions; recent ones to check | to check | To ask | Mathematics, lower secondary | fr | Textbooks with solutions | Written by teachers | Textbooks, exercises |
| 20 | [Socratic Debugging](https://github.com/taisazero/socratic-debugging-benchmark) | **no licence found** in the repository | not established | To ask | Python, beginner | en | Teacher–learner dialogues about mistakes | Presented at a conference | Dialogues, mistakes |

Already in corpus v3: DivNova engine, GSM8K, MathDial, MBPP, the Python track of Exercism ([register](../../models/corpus/SOURCES.md)).

"File read": the licence was read in the repository itself. Volumes without any other mention were counted there. The rest comes from the linked pages and was not checked on the data.

### Left out

| Source | Reason |
|---|---|
| [OpenStax](https://openstax.org) | Forbids training a language model |
| [Alloprof](https://huggingface.co/datasets/antoinelb7/alloprof) | Two contradictory licences on the same page, MIT and CC BY-NC-SA; questions asked by real pupils |
| [Vie publique](https://www.vie-publique.fr/utiliser-nos-contenus) | May be reused without changing the content: fine to read, not to derive exercises |
| [FAO](https://www.fao.org/publications/about-fao-publishing/permissions/) | The rights page limits to non-commercial uses unless stated otherwise: to check publication by publication |
| [French baccalaureate papers](https://eduscol.education.gouv.fr/5199/annales-des-epreuves-du-baccalaureat-des-voies-generale-et-technologique) | Right to reuse not established |
| OpenSciEd elementary and high school, Pro Git in French | No commercial use |

### Proposed strategy

1. **Ask first**: CEA and MathALÉA, Exo7, Sésamath, Socratic Debugging. It is free, and changes French the most.
2. **Three sets that never mix**: free (CC BY, MIT), share alike (CC BY-SA), evaluation only.
3. **Eight separate categories**: knowledge, explanations, exercises, corrections, mistakes, visual, reasoning, evaluation. A textbook goes to document search; it does not become a training example without review.
4. **Each example keeps** its source, version, page or file, licence, subject, level and language.
5. **Check before keeping**: calculations redone, programs and SQL run, units checked, duplicates and leaks into the tests removed.
6. **Small batches**: 200 examples a source, reviewed, before any complete download.
7. **Fill the gaps with people**: teachers for history, philosophy, management and law.

Suggested order for the first batches: Carpentries and Exercism (everything checks itself), Siyavula (complete programmes), MaE (mistakes), African Storybook (French and English).

Training waits for the place of the model in the application: what it receives, what it returns and what checks it.
