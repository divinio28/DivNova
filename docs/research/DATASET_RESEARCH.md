# Étude : données de reformulation

Pour les exercices, voir le [corpus v3](EDUCATIONAL_DATA.md) et le [registre des sources](../../models/corpus/SOURCES.md).

31 décembre 2026.

| Source | Contenu | Licence | Décision |
|---|---|---|---|
| [Dataset v1](../../models/datasets/README.md) | 27 000 paires françaises (v1), et autant en anglais (v2), fabriquées par gabarits | Apache 2.0 | Utilisé |
| [frenchSIMPLIFICATION](https://huggingface.co/datasets/CATIE-AQ/frenchSIMPLIFICATION) | 785 625 paires, surtout médicales ; réunit CLEAR, WikiLarge, BiSECT et Alector | CC BY 4.0 annoncée | **Candidat pour la suite**, après vérification de chaque partie |
| [Alector](https://aclanthology.org/2020.lrec-1.169) | Textes scolaires simplifiés, 7 à 9 ans | « Sur demande, pour la recherche » selon ses auteurs | À exclure tant que l'autorisation n'est pas claire |
| [WiViCo](https://doi.org/10.1007/s10772-024-10146-0) | 46 525 paires en français | À vérifier | Non utilisé |

La licence d'un recueil ne garantit pas celle de ses parties : Alector est présent dans un recueil annoncé en CC BY 4.0, alors que ses auteurs le donnent sur demande.

## Règles

- Aucun PDF d'utilisateur, aucun manuel, aucun texte sans droit clair.
- Tests séparés de l'entraînement par les mots **et** par les tournures.
- Benchmark figé avant l'entraînement ; une nouvelle version porte un nouveau numéro.
- Relecture par un enseignant avant tout usage dans l'application : **pas encore faite**.
