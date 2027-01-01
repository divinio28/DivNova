# Étude : quel modèle de reformulation

Suite du 1er janvier 2027, pour les exercices et les explications : [données et entraînement](EDUCATIONAL_DATA.md).

31 décembre 2026.

## Options

| Option | Pour | Contre |
|---|---|---|
| Règles seules | Fiables, minuscules, déjà possibles dans DivCore | Une règle par tournure ; peu naturel |
| Très petit Transformer entraîné de zéro, avec copie | Quelques Mo, rapide, entraînable sans GPU | Apprend des formes, pas des connaissances ; français limité aux tournures vues |
| T5 multilingue adapté (mT5, FLAN-T5) | Fait pour réécrire | Plusieurs centaines de Mo ; GPU nécessaire pour l'adapter |
| Petit modèle généraliste (Qwen3.5 0,8B, LFM2.5 1,2B, Gemma 4 E2B) | Français naturel, connaissances | Environ 0,6 à 2,6 Go ; peut inventer ; 1 Go de mémoire ou plus |

## Ce que dit la littérature

- Des modèles de moins de 10 millions de paramètres peuvent écrire de l'anglais cohérent, dans un domaine très étroit et avec un grand corpus simple ([TinyStories](https://arxiv.org/abs/2305.07759)).
- Pour la simplification en français avec mT5-base, les auteurs ont écarté les résultats obtenus avec moins de 3 000 paires, jugés insuffisants ([étude](https://arxiv.org/abs/2305.15678)).
- Le mécanisme de copie a été conçu pour reprendre les mots absents du vocabulaire. Il ne suffit pas toujours : en traduction avec peu de données, ses gains sont faibles ([étude](https://arxiv.org/abs/2403.10963)). Il faut donc le mesurer, pas le supposer.
- Les mesures automatiques s'accordent mal avec le jugement humain : une relecture reste nécessaire.

## Choix

Commencer par le **très petit Transformer avec copie**. Il valide toute la chaîne sans frais, et la copie correspond au besoin : garder les mots du cours. Ses limites sont connues d'avance : ni analogie, ni explication nouvelle.

L'adaptation d'un modèle ouvert déjà entraîné vient ensuite, sur GPU, et sera comparée sur le même benchmark. Un modèle n'entre dans l'application que s'il fait mieux que des règles sans perdre en fidélité.
