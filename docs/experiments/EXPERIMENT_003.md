# Expérience 003 : Français et anglais dans un seul modèle

Rapport généré par `models/training/report.py` à partir des mesures de [`metrics/003.json`](metrics/003.json). Les commentaires humains sont dans [l'analyse des erreurs](../reports/ERROR_ANALYSIS.md).

- **Date :** 2026-12-31 02:01 UTC
- **Code :** `fbc0f054d7257df538bd9df5f86105e9ace87c04`
- **Exécution :** https://github.com/divinio28/DivNova/actions/runs/52876979759
- **Hypothèse :** Un même modèle de cette taille peut apprendre les transformations dans les deux langues sans perdre plus de 3 points en français par rapport à 002. L'anglais devrait être un peu moins bon : son vocabulaire d'entraînement est deux fois plus petit.
- **Changement :** Dataset v2 (autant de phrases dans chaque langue) au lieu de v1. Deux fois plus de pas, pour que chaque langue soit vue autant de fois que le français en 002. Architecture, masquage et graine identiques.
- **Décision :** améliorer. Seuils non atteints : au moins 95 % de réponses utiles et 70 % de réponses exactes sur la partie scellée, dans chaque langue.

## Configuration

| | |
|---|---|
| Architecture | Transformer encodeur-décodeur avec copie, 2 + 2 couches, dimension 192, 6 têtes |
| Paramètres | 2 774 785 |
| Vocabulaire | 3244 mots |
| steps | 6000 |
| batch | 64 |
| learning_rate | 0.001 |
| warmup | 300 |
| validate_every | 500 |
| hide_rate | 0.6 |
| Graine | 1 |
| Dataset | v2, SHA-256 `bfafafce60e1605eb661bc394560df56ae9558b775bd9e8aa70c2078a5557194` |
| Exemples, test_en_gabarits_inedits | 1000 |
| Exemples, test_en_mots_inedits | 1000 |
| Exemples, test_gabarits_inedits | 1000 |
| Exemples, test_mots_inedits | 1000 |
| Exemples, train | 48000 |
| Exemples, validation | 2000 |
| Machine | 4 cœurs, GPU : non, Linux-7.0.0-1024-azure-x86_64-with-glibc2.43, PyTorch 2.16.0+cpu |
| Durée | 41,6 min en 2 session(s) : pas 0 à 3000, pas 3000 à 6000 |
| Meilleur checkpoint | pas 4500 |
| SHA-256 du modèle | `b7d60cd65ab1cf1d13660094b48370cb7b68f03f6ec59152b91504f1ac16868b` |
| Taille du fichier | 11,2 Mo, non quantifié |

## Résultats

| Jeu | Phrases | Exact | Sans défaut détecté | Utile | Utile, copie seule |
|---|---|---|---|---|---|
| Mots inédits (synthétique) | 1000 | 93,0 % | 98,0 % | 98,0 % | 5,1 % |
| Tournures inédites (synthétique) | 1000 | 5,9 % | 22,3 % | 22,1 % | 0,0 % |
| Phrases réelles, partie analysée | 25 | 56,0 % | 80,0 % | 80,0 % | 8,0 % |
| Phrases réelles, partie scellée | 25 | 32,0 % | 68,0 % | 68,0 % | 8,0 % |
| Anglais : mots inédits (synthétique) | 1000 | 83,0 % | 97,4 % | 97,4 % | 4,7 % |
| Anglais : tournures inédites (synthétique) | 1000 | 2,4 % | 42,6 % | 37,8 % | 0,0 % |
| Anglais : phrases réelles, partie analysée | 25 | 4,0 % | 52,0 % | 52,0 % | 8,0 % |
| Anglais : phrases réelles, partie scellée | 25 | 12,0 % | 48,0 % | 48,0 % | 8,0 % |

Longueur moyenne des phrases sur la partie scellée : 10,9 mots avant, 6,0 après.

Temps par phrase sur un cœur de cette machine : 14 ms (médiane), 44 ms (maximum). Ce n'est pas une mesure Android.

**Limites de ces mesures :** le contrôle automatique repère des mots ajoutés, oubliés, des nombres, des négations et certains rôles inversés. Il ne juge ni la grammaire ni le sens. **Aucune évaluation humaine n'a encore été faite.** Chaque partie réelle ne compte que quelques dizaines de phrases : un écart de quelques points n'est pas significatif.

## Réponses exactes par phénomène

| Phénomène | Mots inédits (synthétique) | Tournures inédites (synthétique) | Phrases réelles, partie analysée | Phrases réelles, partie scellée | Anglais : mots inédits (synthétique) | Anglais : tournures inédites (synthétique) | Anglais : phrases réelles, partie analysée | Anglais : phrases réelles, partie scellée |
|---|---|---|---|---|---|---|---|---|
| but | 83/102 | 0/90 | 1/2 | 0/2 | 84/85 | 22/97 | 0/2 | 0/2 |
| cause | 93/95 | 1/100 | 1/3 | 0/3 | 102/107 | 0/102 | 0/3 | 0/3 |
| definition | 145/145 | 6/141 | 1/4 | 0/4 | 138/143 | 0/151 | 0/4 | 1/4 |
| enumeration | 92/93 | 0/99 | 2/2 | 2/2 | 84/93 | 0/104 | 0/2 | 1/2 |
| incise | 131/153 | 32/146 | 3/4 | 1/4 | 131/159 | 0/133 | 1/4 | 1/4 |
| opposition | 83/85 | 19/100 | 1/2 | 1/2 | 105/108 | 2/84 | 0/2 | 0/2 |
| passif | 145/167 | 1/212 | 2/4 | 2/4 | 74/176 | 0/217 | 0/4 | 0/4 |
| retenue | 51/51 | — | 1/2 | 2/2 | 44/47 | — | 0/2 | 0/2 |
| sequence | 107/109 | 0/112 | 2/2 | 0/2 | 68/82 | 0/112 | 0/2 | 0/2 |

## Défauts détectés

| Jeu | Défauts | Différents de la référence sans défaut détecté |
|---|---|---|
| Mots inédits (synthétique) | oubli : 19, ajout : 13, répétition : 1 | 50 |
| Tournures inédites (synthétique) | ajout : 525, oubli : 468, rôles inversés : 87, répétition : 33, négation : 16, nombre : 9 | 164 |
| Phrases réelles, partie analysée | oubli : 5 | 6 |
| Phrases réelles, partie scellée | oubli : 7, répétition : 1, nombre : 1 | 9 |
| Anglais : mots inédits (synthétique) | oubli : 26, rôles inversés : 1, nombre : 1, répétition : 1 | 144 |
| Anglais : tournures inédites (synthétique) | oubli : 446, ajout : 299, négation : 21, répétition : 20, rôles inversés : 17, nombre : 16 | 402 |
| Anglais : phrases réelles, partie analysée | oubli : 11, rôles inversés : 1, négation : 1 | 12 |
| Anglais : phrases réelles, partie scellée | oubli : 10, rôles inversés : 2, nombre : 2, vide : 1 | 9 |

## Phrases réelles, partie analysée

Les sorties de la partie scellée ne sont pas publiées.

| Consigne | Source | Sortie du modèle | Référence | Défauts |
|---|---|---|---|---|
| simple | La lumière est absorbée par la chlorophylle. | ✅ La chlorophylle absorbe la lumière. | identique | — |
| simple | L'oxygène est transporté par les globules rouges. | ✅ Les globules rouges transportent l'oxygène. | identique | — |
| simple | Le pouvoir législatif est exercé par le Parlement. | Le parlement exerce le pouvoir législatif. | Le Parlement exerce le pouvoir législatif. | — |
| simple | Les roches sont lentement transformées par la chaleur et la pression. | La chaleur transforme lentement les roches. | La chaleur et la pression transforment lentement les roches. | oubli |
| simple | La photosynthèse est un processus qui permet aux plantes de fabriquer du glucose. | ✅ La photosynthèse est un processus. Ce processus permet aux plantes de fabriquer du glucose. | identique | — |
| simple | On appelle érosion un phénomène qui use les roches et les sols. | Érosion est un phénomène. Ce phénomène use les roches. | L'érosion est un phénomène. Ce phénomène use les roches et les sols. | oubli |
| vocabulaire | L'évaporation est un changement d'état qui transforme un liquide en gaz. | Évaporation : changement qui transforme un liquide. Cet liquide liquide en gaz. | Évaporation : changement d'état qui transforme un liquide en gaz. | oubli |
| vocabulaire | Un verbe est un mot qui exprime une action ou un état. | Verbe : mot qui exprime une action ou. | Verbe : mot qui exprime une action ou un état. | oubli |
| simple | Les feuilles sont vertes parce que la chlorophylle réfléchit la lumière verte. | ✅ La chlorophylle réfléchit la lumière verte. C'est pourquoi les feuilles sont vertes. | identique | — |
| simple | Le désert est aride parce que les pluies y sont très rares. | Les pluies y sont très rares. C'est pourquoi le désert est aride. | Les pluies sont très rares dans le désert. C'est pourquoi le désert est aride. | — |
| simple | Comme la Terre tourne sur elle-même, le jour et la nuit se succèdent. | La terre tourne tourne sur elle-même. C'est pourquoi le jour et la nuit se succèdent. | La Terre tourne sur elle-même. C'est pourquoi le jour et la nuit se succèdent. | — |
| resume | Les poumons, qui contiennent des millions d'alvéoles, permettent les échanges gazeux. | ✅ Les poumons permettent les échanges gazeux. | identique | — |
| resume | L'estomac, qui se trouve sous le diaphragme, brasse les aliments. | ✅ L'estomac brasse les aliments. | identique | — |
| simple | La Lune, qui tourne autour de la Terre, réfléchit la lumière du Soleil. | La lune lune autour autour de la Elle terre réfléchit la lumière du soleil soleil. | La Lune tourne autour de la Terre. Elle réfléchit la lumière du Soleil. | oubli |
| simple | Le foie, qui pèse environ 1,5 kg, fabrique la bile. | ✅ Le foie pèse environ 1,5 kg. Il fabrique la bile. | identique | — |
| etapes | La fleur comprend quatre parties : les sépales, les pétales, les étamines et le pistil. | ✅ La fleur comprend quatre parties : 1. les sépales 2. les pétales 3. les étamines 4. le pistil | identique | — |
| etapes | La matière existe sous trois états : l'état solide, l'état liquide et l'état gazeux. | ✅ La matière existe sous trois états : 1. l'état solide 2. l'état liquide 3. l'état gazeux | identique | — |
| etapes | D'abord les dents broient les aliments, puis l'estomac les brasse, enfin l'intestin absorbe les nutriments. | ✅ 1. Les dents broient les aliments. 2. L'estomac les brasse. 3. L'intestin absorbe les nutriments. | identique | — |
| etapes | D'abord la graine absorbe l'eau, puis la racine perce l'enveloppe, enfin la tige sort de terre. | ✅ 1. La graine absorbe l'eau. 2. La racine perce l'enveloppe. 3. La tige sort de terre. | identique | — |
| simple | Les plantes ouvrent leurs stomates pour absorber le dioxyde de carbone. | Les plantes ouvrent leurs stomates. Le but est de absorber le dioxyde de carbone. | Les plantes ouvrent leurs stomates. Le but est d'absorber le dioxyde de carbone. | — |
| simple | Les banques prêtent de l'argent afin de financer les entreprises. | ✅ Les banques prêtent de l'argent. Le but est de financer les entreprises. | identique | — |
| simple | Le cuivre conduit l'électricité, mais le plastique ne conduit pas l'électricité. | ✅ Le cuivre conduit l'électricité. Mais le plastique ne conduit pas l'électricité. | identique | — |
| simple | Le son se propage dans l'air, mais il ne se propage pas dans le vide. | Le son se propage dans l'air. Mais il ne se propage pas le vide. | Le son se propage dans l'air. Mais il ne se propage pas dans le vide. | — |
| simple | Les virus ne sont pas des cellules. | ✅ Les virus ne sont pas des cellules. | identique | — |
| simple | La Révolution française commence en 1789. | La révolution révolution française commence en 1789. | La Révolution française commence en 1789. | — |
| simple | Light is absorbed by chlorophyll. | Chlorophyll absorb light light. | Chlorophyll absorbs light. | — |
| simple | Oxygen is carried by red blood cells. | Red blood blood carry oxygen. | Red blood cells carry oxygen. | oubli |
| simple | Laws are passed by Parliament. | Parliament parliament. | Parliament passes laws. | oubli |
| simple | Rocks are slowly transformed by heat and pressure. | Pressure slowly transforms slowly transform. | Heat and pressure slowly transform rocks. | oubli, rôles inversés |
| simple | Photosynthesis is a process that allows plants to make glucose. | Photosynthesis is a process. This process allows plants. This make glucose. | Photosynthesis is a process. This process allows plants to make glucose. | — |
| simple | Erosion refers to a process that wears away rocks and soil. | Erosion is a process. This process wears away rocks. | Erosion is a process. This process wears away rocks and soil. | oubli |
| vocabulaire | Evaporation is a change of state that turns a liquid into a gas. | Evaporation: change that turns a liquid. | Evaporation: change of state that turns a liquid into a gas. | oubli |
| vocabulaire | A verb is a word that expresses an action or a state. | Verb: word that expresses an action or. | Verb: word that expresses an action or a state. | oubli |
| simple | Leaves are green because chlorophyll reflects green light. | Chlorophyll chlorophyll reflects green light green. | Chlorophyll reflects green light. That is why leaves are green. | oubli |
| simple | Deserts are dry because rain is very rare there. | Rain rain is very rare. That is why deserts are dry. | Rain is very rare in deserts. That is why deserts are dry. | — |
| simple | Since the Earth spins on its axis, day and night follow each other. | The earth earth spins on its axis. That is why day and night follow each other. | The Earth spins on its axis. That is why day and night follow each other. | — |
| resume | The lungs, which contain millions of air sacs, allow gas exchange. | ✅ The lungs allow gas exchange. | identique | — |
| resume | The stomach, which lies below the diaphragm, churns food. | The stomach churns food food. | The stomach churns food. | — |
| simple | The Moon, which orbits the Earth, reflects sunlight. | The moon moon orbits the earth. It reflects sunlight. | The Moon orbits the Earth. It reflects sunlight. | — |
| simple | The liver, which weighs about 1.5 kg, makes bile. | The liver weighs about 1.5 kg. It makes bile bile. | The liver weighs about 1.5 kg. It makes bile. | — |
| etapes | A flower has four parts: the sepals, the petals, the stamens and the pistil. | Flower has four parts: 1. the sepals 2. the petals 3. the stamens 4. the pistil | A flower has four parts: 1. the sepals 2. the petals 3. the stamens 4. the pistil | — |
| etapes | Matter has three states: the solid state, the liquid state and the gaseous state. | Three matter has three states: 1. the solid state 2. the liquid state 3. the gaseous state | Matter has three states: 1. the solid state 2. the liquid state 3. the gaseous state | — |
| etapes | First the teeth grind the food, then the stomach churns it, and finally the intestine absorbs the nutrients. | 1. The teeth grind the food. 2. The stomach churns it churns the intestine absorbs the nutrients. 3. The nutrients. | 1. The teeth grind the food. 2. The stomach churns it. 3. The intestine absorbs the nutrients. | — |
| etapes | First the seed absorbs water, then the root breaks the coat, and finally the stem leaves the ground. | 1. The seed absorbs water water the root. 2. The coat. 3. The stem leaves the ground. | 1. The seed absorbs water. 2. The root breaks the coat. 3. The stem leaves the ground. | oubli |
| simple | Plants open their stomata to absorb carbon dioxide. | Stomata stomata. Absorb goal is dioxide. | Plants open their stomata. The goal is to absorb carbon dioxide. | oubli |
| simple | Banks lend money in order to finance companies. | Banks money in order in finance. Finance companies. | Banks lend money. The goal is to finance companies. | oubli |
| simple | Copper conducts electricity, but plastic does not conduct electricity. | Copper electricity conducts plastic. But does not conduct electricity. | Copper conducts electricity. But plastic does not conduct electricity. | — |
| simple | Sound travels through air, but it does not travel through a vacuum. | Sound through air air. But does not travel through through. | Sound travels through air. But it does not travel through a vacuum. | oubli |
| simple | Viruses are not cells. | Viruses are cells. | Viruses are not cells. | négation |
| simple | The French Revolution began in 1789. | The french french revolution began in 1789. | The French Revolution began in 1789. | — |

## Courbe d'entraînement

| Pas | Perte | Perte de validation | Exact en validation |
|---|---|---|---|
| 500 | 0.2264 | 0.1393 | 54,0 % |
| 1000 | 0.1136 | 0.0896 | 69,7 % |
| 1500 | 0.0577 | 0.0785 | 74,3 % |
| 2000 | 0.0821 | 0.0703 | 74,3 % |
| 2500 | 0.0571 | 0.05 | 81,7 % |
| 3000 | 0.0381 | 0.0367 | 84,7 % |
| 3500 | 0.0254 | 0.029 | 85,7 % |
| 4000 | 0.0146 | 0.021 | 90,0 % |
| 4500 | 0.0183 | 0.0188 | 90,7 % |
| 5000 | 0.0231 | 0.0166 | 89,7 % |
| 5500 | 0.0249 | 0.0163 | 90,3 % |
| 6000 | 0.0151 | 0.0163 | 90,3 % |

## Comparaison avec les expériences précédentes

| Référence | Jeu | Avant | Maintenant | Écart (points) |
|---|---|---|---|---|
| 001 | Mots inédits (synthétique) | 38,0 % | 93,0 % | +55,0 |
| 001 | Tournures inédites (synthétique) | 19,2 % | 5,9 % | -13,3 |
| 001 | Phrases réelles, partie analysée | 8,0 % | 56,0 % | +48,0 |
| 001 | Phrases réelles, partie scellée | 8,0 % | 32,0 % | +24,0 |
| 002 | Mots inédits (synthétique) | 88,7 % | 93,0 % | +4,3 |
| 002 | Tournures inédites (synthétique) | 9,8 % | 5,9 % | -3,9 |
| 002 | Phrases réelles, partie analysée | 44,0 % | 56,0 % | +12,0 |
| 002 | Phrases réelles, partie scellée | 28,0 % | 32,0 % | +4,0 |

**Régressions (plus de 3 points) :** Tournures inédites (synthétique) : recul par rapport à 001; Tournures inédites (synthétique) : recul par rapport à 002
