# Infrastructure d'entraînement sans frais

État vérifié le 31 décembre 2026. Les quotas changent : les revérifier avant chaque campagne longue.
**Mise à jour du 1er janvier 2027 :** la carte P100 de Kaggle est retirée depuis le 15 septembre 2026 ; restent deux T4, environ 30 heures par semaine et 12 heures par session, selon plusieurs sources récentes. Un [lanceur Kaggle](../../models/training/kaggle/run.py) est écrit, pas encore lancé.

Statut : étape A en cours sur GitHub Actions. Kaggle et Hugging Face ne sont pas encore configurés.

## Comparaison

| | GitHub Actions (dépôt public) | Kaggle Notebooks | Google Colab gratuit |
|---|---|---|---|
| CPU / RAM | 4 cœurs / 16 Go | 4 cœurs / 29 Go | variable / environ 12 Go |
| GPU | aucun sur les machines standard | 2 × T4, 16 Go chacun | souvent T4, jamais garanti |
| Durée d'une session | 6 h par job | 12 h | 12 h au plus, souvent moins |
| Quota | gratuit et illimité pour les machines standard | environ 30 h de GPU par semaine | non publié |
| Disque temporaire | 14 Go | 20 Go conservés en sortie | variable |
| Lancement automatique | oui | oui, par l'API Kaggle | non prévu dans cette étude |
| Condition | usage lié au logiciel du dépôt | compte et téléphone vérifié | compte Google |

Points d'attention :

- Le quota d'artefacts Actions d'un compte gratuit est de 500 Mo, partagé avec Packages. La documentation ne dit pas clairement si les dépôts publics en sont exemptés : on se comporte comme si le quota s'appliquait. Le cache est limité à 10 Go par dépôt.
- Les conditions d'Actions interdisent les activités sans rapport avec le logiciel du dépôt et les charges disproportionnées. Elles ne parlent pas d'entraînement de modèles. Actions est donc réservé aux contrôles, aux évaluations et aux très petits entraînements.
- Les machines Actions plus puissantes, y compris avec GPU, sont payantes même pour un dépôt public : elles sont exclues.

## Stockage

| Contenu | Emplacement | Rétention |
|---|---|---|
| Code, configurations, petits datasets JSONL, rapports, métriques | dépôt Git | permanente |
| Checkpoints d'entraînement | Hugging Face Hub (100 Go privés gratuits, public « au mieux ») | dernier et meilleur seulement ; supprimés à la clôture de l'expérience, sauf le meilleur |
| Sorties de workflow | artefacts Actions | 7 jours |
| Modèle final INT8 | GitHub Release (moins de 2 Go par fichier) | permanente, publiée seulement sur autorisation |

Git refuse les fichiers de plus de 100 Mio ; aucun poids de modèle n'y est ajouté, quelle que soit sa taille.

## Vitesse mesurée

Transformer encodeur-décodeur, PyTorch 2.16.0, 2 cœurs Xeon à 2,1 GHz, sans GPU, vocabulaire de 8 000, longueur 48, lots de 32, données aléatoires, environ 12 s par taille.

| Paramètres | Paires par seconde | Paires en 5 h (calculé) | Taille INT8 (calculée) |
|---:|---:|---:|---:|
| 2,0 M | 20 | 0,35 M | 2,0 Mo |
| 9,4 M | 23 | 0,41 M | 9,4 Mo |
| 27,9 M | 6 | 0,10 M | 27,9 Mo |
| 62,9 M | 4 | 0,06 M | 62,9 Mo |

La mesure est courte et bruitée : le modèle de 9,4 M ne peut pas être réellement plus rapide que celui de 2,0 M. Seul l'ordre de grandeur compte. Ni la vitesse sur Actions ni celle sur T4 n'ont été mesurées.

Conséquence : sur CPU, un modèle de 2 à 10 M de paramètres peut parcourir 20 000 paires une quinzaine de fois en moins de 5 h. Le préentraînement d'un modèle de français général est hors de portée. L'adaptation d'un modèle ouvert existant demande un GPU.

## Architecture proposée

1. **Dépôt GitHub** : source unique du code, des datasets, des configurations et des rapports.
2. **GitHub Actions** : contrôle des datasets, entraînement des très petits modèles, évaluation, comparaison, détection des régressions, rapports Markdown.
3. **Kaggle** : entraînements sur GPU, lancés depuis Actions par l'API.
4. **Hugging Face Hub** : checkpoints. Chaque entraînement cherche d'abord le dernier checkpoint de son expérience, puis reprend (poids, optimiseur, pas, graine).
5. **GitHub Release** : modèle final, avec empreinte SHA-256, après autorisation.

Garde-fous : arrêt propre avant la limite de session, aucun lancement automatique d'un entraînement sur un simple push, une expérience à la fois, contrôle du quota avant lancement, aucune ressource payante.

## Étapes

- **A. Valider la chaîne sur CPU** avec un modèle d'environ 2 M de paramètres et mécanisme de copie : données, entraînement, interruption volontaire, reprise, évaluation, rapport.
- **B. Passer sur GPU** : modèle plus grand et adaptation d'un modèle ouvert sous licence compatible, comparés sur le même benchmark indépendant.
- **C. Retenir ou abandonner** : un modèle n'entre dans l'application que s'il fait mieux que les règles de DivCore sans perte de fidélité.

## Sources

- https://docs.github.com/en/actions/reference/runners/github-hosted-runners
- https://docs.github.com/en/actions/reference/limits
- https://docs.github.com/en/billing/concepts/product-billing/github-actions
- https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features
- https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases
- https://www.kaggle.com/docs/efficient-gpu-usage
- https://fastero.com/blog/kaggle-notebooks (source secondaire : sessions, disque, T4)
- https://research.google.com/colaboratory/faq.html
- https://huggingface.co/docs/hub/storage-limits
