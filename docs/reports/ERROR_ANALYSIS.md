# Analyse des erreurs

Commentaires rédigés après lecture des sorties. Les nouvelles analyses s'ajoutent à la suite ; les anciennes ne sont pas modifiées.

## Expérience 001 — 31 décembre 2026

[Rapport](../experiments/EXPERIMENT_001.md). **Résultat insuffisant : 8 % de réponses exactes sur les phrases réelles scellées, autant que si l'on recopiait la source.**

1. **Le modèle récite au lieu de copier.** « La lumière est absorbée par la chlorophylle » devient « La chlorophylle *transporte* la lumière » : le verbe est remplacé par un autre, connu. C'est l'erreur la plus grave, car la phrase paraît correcte et change le sens.
2. **Surapprentissage.** La perte d'entraînement tombe à 0,004, mais la réussite en validation passe de 42 % (pas 1 250) à 7 % (pas 3 000). Plus il apprend ses 24 000 phrases, moins il sait traiter des mots nouveaux.
3. **Mots inconnus répétés ou oubliés** : « Les globules rouges rouges rouges ».
4. **Tournures inédites** : 0 sur 90 pour « en vue de » et 0 sur 99 pour « à savoir ». Il ne reconnaît que les formes vues.
5. **Négation perdue** : « Les virus ne sont des cellules ».

**Le contrôle automatique a aussi des lacunes.** Il laisse passer des phrases incorrectes : « Le problème entraîne la certaines régions », « Les poumons échanges les gazeux ». Le taux « utile » est donc surestimé. À renforcer avant toute intégration, dans une nouvelle version du contrôle, pour que les expériences restent comparables.

**Point positif :** la reprise à partir du checkpoint distant a fonctionné, et les énumérations avec des mots inédits passent (2 sur 2 dans la partie scellée, 1 sur 2 dans l'autre).

**Suite :** expérience 002, qui masque des mots pendant l'entraînement pour obliger à copier. Un seul changement, pour savoir d'où vient l'effet.

## Expérience 002 — 31 décembre 2026

[Rapport](../experiments/EXPERIMENT_002.md). **L'hypothèse est confirmée : obliger à copier aide beaucoup. Le résultat reste insuffisant pour l'application.**

| Exact | 001 | 002 |
|---|---|---|
| Mots inédits | 38,0 % | 88,7 % |
| Phrases réelles analysées | 8 % | 44 % |
| Phrases réelles scellées | 8 % | 28 % |
| **Tournures inédites** | **19,2 %** | **9,8 %** |

1. **Le surapprentissage a disparu** : la réussite en validation monte jusqu'au bout, à 89 %. Un entraînement plus long peut encore aider.
2. **Recul sur les tournures inédites.** Le modèle s'appuie davantage sur les gabarits connus : 0 pour cinq phénomènes sur huit. Il faut des tournures bien plus variées dans les données, pas un modèle plus gros.
3. **Verbes inconnus au passif** : « Les globules rouges rouges rouges… », « La chaleur *distribue* lentement les roches » au lieu de « transforment ». Le second cas change le sens ; le contrôle l'a détecté.
4. **Mots répétés après une majuscule** : « La lune lune », « La révolution révolution ». Le dataset n'a pas de nom propre ni de majuscule dans la phrase.
5. **Petits mots mal choisis** : « permet aux aux de fabriquer glucose », « de absorber ». Le dataset n'a ni « du » partitif, ni double complément.
6. **Le contrôle laisse encore passer** « La lune lune tourne » et « changement qui état ». Le taux « utile » de 64 % est surestimé.

**Suite :** expérience 003, bilingue, demandée par le mainteneur. Ensuite, un dataset v3 : tournures plus variées, majuscules, compléments, et un contrôle renforcé contre les répétitions.

## Expérience 003 — 31 décembre 2026

[Rapport](../experiments/EXPERIMENT_003.md). Un seul modèle pour deux langues. **Français : meilleur que 002. Anglais : nettement insuffisant. Le modèle n'est prêt dans aucune langue.**

| Exact | Français, 002 | Français, 003 | Anglais, 003 |
|---|---|---|---|
| Mots inédits | 88,7 % | 93,0 % | 83,0 % |
| Tournures inédites | 9,8 % | 5,9 % | 2,4 % |
| Phrases réelles analysées | 44 % | 56 % | **4 %** |
| Phrases réelles scellées | 28 % | 32 % | **12 %** |

Mesures de la [méthode d'évaluation](../benchmarks/EVALUATION_METHOD.md), sur les 25 phrases réelles analysées de chaque langue (`models/training/review.py`) :

| 003 | Mot doublé | Mot inventé | Sans défaut de fidélité détecté | Suites de trois mots reprises |
|---|---|---|---|---|
| Français | 16 % | 0 % | 80 % | 47 % |
| Anglais | 56 % | 0 % | 52 % | 26 % |
| Référence humaine, français | 0 % | 0 % | 100 % | 54 % |
| Référence humaine, anglais | 0 % | 0 % | 100 % | 47 % |

1. **L'hypothèse n'est qu'à moitié juste.** Le français n'a rien perdu. Mais le retard de l'anglais dépasse de loin ce que prévoyait un vocabulaire plus petit.
2. **Cause probable en anglais : le dataset.** Ses groupes de mots commencent tous par « the ». Les vraies phrases disent « Light », « Plants », « Oxygen », sans article, et le modèle s'y perd : « Parliament parliament ». C'est un défaut de mes données anglaises, à corriger et à vérifier par une expérience.
3. **Erreur grave :** « Viruses are not cells » devient « Viruses are cells ». Le contrôle la détecte.
4. **Le contrôle laisse passer** « Chlorophyll absorb light light » : il ne regarde pas les mots doublés. La nouvelle mesure le fait.
5. **Tournures inédites** : toujours presque zéro. Le modèle reconnaît des gabarits, il ne comprend pas la phrase.
6. **Ce n'est pas une vraie reformulation.** Même les références du benchmark reprennent la moitié des suites de trois mots de la source : ces exercices demandent de changer la construction, pas de dire autrement. Un modèle parfait ici ne répondrait donc pas à la demande du mainteneur.

**Décision : arrêter d'agrandir ce modèle.** Il a rempli son rôle : prouver la chaîne complète, sans frais. Une vraie reformulation demande d'adapter un modèle ouvert qui connaît déjà les deux langues, sur GPU, puis une relecture humaine. Cela attend les accès Kaggle.
