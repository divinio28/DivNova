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
