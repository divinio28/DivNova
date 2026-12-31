# Comment juger une reformulation

Une vraie reformulation dit la même chose **autrement**. Recopier n'est pas reformuler, et inventer est pire que recopier. Quatre qualités sont jugées séparément, et séparément en français et en anglais. Aucune moyenne ne les mélange.

| Qualité | Mesure automatique | Jugement humain |
|---|---|---|
| **Fidélité au cours** | Mots, nombres, négations et rôles conservés | Le sens est-il le même ? 0 non, 1 en partie, 2 oui |
| **Aucune information inventée** | Mots pleins absents de la source | Tout ce qui est dit est-il dans le cours ? non / oui |
| **Fluidité** | Mots doublés, répétitions, phrase sans fin | Un professeur l'écrirait-il ainsi ? 0 à 2 |
| **Vraie reformulation** | Part des suites de trois mots reprises de la source | La phrase est-elle dite autrement, et plus simplement ? 0 à 2 |
| **Valeur pédagogique** | Aucune mesure automatique fiable | Aide-t-elle l'élève visé à comprendre ? 0 à 2 |

## Limites des mesures automatiques

Elles servent à **éliminer** une mauvaise phrase, pas à prouver qu'une phrase est bonne. Un synonyme juste est compté comme un mot ajouté : la mesure pénalise les vraies reformulations. C'est pourquoi le jugement humain décide.

## Relecture humaine

1. Au moins 50 phrases par langue, jamais vues, tirées de matières différentes.
2. Deux relecteurs, dont un enseignant. Ils ne savent pas quel système a écrit la phrase.
3. Chaque lot contient aussi la phrase d'origine et une référence écrite à la main, pour situer les notes.
4. En cas de désaccord sur la fidélité, la note la plus basse est retenue.

## Seuils pour entrer dans l'application

Dans **chaque** langue :
- aucune information inventée sur le lot ;
- fidélité de 2 sur au moins 95 % des phrases ;
- fluidité et valeur pédagogique de 1,5 en moyenne au moins ;
- mieux que les règles de DivCore, sinon ces règles sont gardées.

**État : aucune relecture humaine n'a encore eu lieu.** Aucun modèle de DivNova ne peut donc être déclaré prêt.

## Pourquoi le petit modèle actuel ne suffira pas

Il a été conçu pour changer la **construction** d'une phrase en gardant ses mots. Il ne connaît ni synonyme, ni sens. Le faire grossir sur les mêmes données n'y changera rien. Dire autrement demande un modèle qui a déjà appris la langue, adapté ensuite sur des exemples relus, donc un GPU gratuit et un accès Kaggle.
