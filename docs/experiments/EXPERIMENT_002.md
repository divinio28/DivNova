# Expérience 002 : Masquage de mots pour obliger à copier

Rapport généré par `models/training/report.py` à partir des mesures de [`metrics/002.json`](metrics/002.json). Les commentaires humains sont dans [l'analyse des erreurs](../reports/ERROR_ANALYSIS.md).

- **Date :** 2026-12-31 01:13 UTC
- **Code :** `9a13d90a759c9eed2ac162f19ddded66c8b8b683`
- **Exécution :** https://github.com/divinio28/DivNova/actions/runs/52872698934
- **Hypothèse :** L'expérience 001 récite les mots appris au lieu de copier ceux de la source. Remplacer 60 % des mots pleins communs à la source et à la cible par des mots inconnus, pendant l'entraînement, doit améliorer nettement les phrases à mots inédits et les phrases réelles. Le passif doit rester faible : il exige de conjuguer un verbe, ce que la copie ne permet pas.
- **Changement :** Un seul changement par rapport à 001 : hide_rate passe de 0 à 0,6. Graine, architecture, données et nombre de pas identiques.
- **Décision :** améliorer. Seuils non atteints : au moins 95 % de réponses utiles et 70 % de réponses exactes sur la partie scellée.

## Configuration

| | |
|---|---|
| Architecture | Transformer encodeur-décodeur avec copie, 2 + 2 couches, dimension 192, 6 têtes |
| Paramètres | 2 614 657 |
| Vocabulaire | 2410 mots |
| steps | 3000 |
| batch | 64 |
| learning_rate | 0.001 |
| warmup | 300 |
| validate_every | 250 |
| hide_rate | 0.6 |
| Graine | 1 |
| Dataset | v1, SHA-256 `a6dde284036d89b3077a4e16cd13fe9b8ca9a37f7a6e5b8752c68937d89da3ff` |
| Exemples, test_gabarits_inedits | 1000 |
| Exemples, test_mots_inedits | 1000 |
| Exemples, train | 24000 |
| Exemples, validation | 1000 |
| Machine | 4 cœurs, GPU : non, Linux-7.0.0-1024-azure-x86_64-with-glibc2.43, PyTorch 2.16.0+cpu |
| Durée | 24,7 min en 2 session(s) : pas 0 à 1500, pas 1500 à 3000 |
| Meilleur checkpoint | pas 3000 |
| SHA-256 du modèle | `2e9bdd3950aa64cde4371628b902ead1b351c5bad47eb28b4b9d4959e7e1a1fc` |
| Taille du fichier | 10,5 Mo, non quantifié |

## Résultats

| Jeu | Phrases | Exact | Sans défaut détecté | Utile | Utile, copie seule |
|---|---|---|---|---|---|
| Mots inédits (synthétique) | 1000 | 88,7 % | 94,3 % | 94,3 % | 5,1 % |
| Tournures inédites (synthétique) | 1000 | 9,8 % | 19,1 % | 18,8 % | 0,0 % |
| Phrases réelles, partie analysée | 25 | 44,0 % | 72,0 % | 72,0 % | 8,0 % |
| Phrases réelles, partie scellée | 25 | 28,0 % | 64,0 % | 64,0 % | 8,0 % |

Longueur moyenne des phrases sur la partie scellée : 10,9 mots avant, 6,2 après.

Temps par phrase sur un cœur de cette machine : 16 ms (médiane), 33 ms (maximum). Ce n'est pas une mesure Android.

**Limites de ces mesures :** le contrôle automatique repère des mots ajoutés, oubliés, des nombres, des négations et certains rôles inversés. Il ne juge ni la grammaire ni le sens. **Aucune évaluation humaine n'a encore été faite.** Chaque partie réelle ne compte que quelques dizaines de phrases : un écart de quelques points n'est pas significatif.

## Réponses exactes par phénomène

| Phénomène | Mots inédits (synthétique) | Tournures inédites (synthétique) | Phrases réelles, partie analysée | Phrases réelles, partie scellée |
|---|---|---|---|---|
| but | 87/102 | 0/90 | 1/2 | 0/2 |
| cause | 95/95 | 0/100 | 1/3 | 1/3 |
| definition | 143/145 | 7/141 | 0/4 | 0/4 |
| enumeration | 92/93 | 0/99 | 2/2 | 2/2 |
| incise | 121/153 | 40/146 | 3/4 | 1/4 |
| opposition | 84/85 | 51/100 | 1/2 | 1/2 |
| passif | 106/167 | 0/212 | 1/4 | 1/4 |
| retenue | 51/51 | — | 1/2 | 1/2 |
| sequence | 108/109 | 0/112 | 1/2 | 0/2 |

## Défauts détectés

| Jeu | Défauts | Différents de la référence sans défaut détecté |
|---|---|---|
| Mots inédits (synthétique) | oubli : 57, ajout : 48, nombre : 1 | 56 |
| Tournures inédites (synthétique) | ajout : 515, oubli : 505, nombre : 123, rôles inversés : 105, répétition : 90, négation : 10 | 93 |
| Phrases réelles, partie analysée | oubli : 7, ajout : 1 | 7 |
| Phrases réelles, partie scellée | oubli : 8, ajout : 2, répétition : 1, nombre : 1 | 9 |

## Phrases réelles, partie analysée

Les sorties de la partie scellée ne sont pas publiées.

| Consigne | Source | Sortie du modèle | Référence | Défauts |
|---|---|---|---|---|
| simple | La lumière est absorbée par la chlorophylle. | ✅ La chlorophylle absorbe la lumière. | identique | — |
| simple | L'oxygène est transporté par les globules rouges. | Les globules rouges rouges rouges rouges rouges. | Les globules rouges transportent l'oxygène. | oubli |
| simple | Le pouvoir législatif est exercé par le Parlement. | Le Le parlement législatif le pouvoir législatif. | Le Parlement exerce le pouvoir législatif. | oubli |
| simple | Les roches sont lentement transformées par la chaleur et la pression. | La chaleur distribue lentement les roches. | La chaleur et la pression transforment lentement les roches. | ajout, oubli |
| simple | La photosynthèse est un processus qui permet aux plantes de fabriquer du glucose. | La photosynthèse est un processus. Ce processus permet aux aux de fabriquer glucose. | La photosynthèse est un processus. Ce processus permet aux plantes de fabriquer du glucose. | oubli |
| simple | On appelle érosion un phénomène qui use les roches et les sols. | Érosion est un phénomène. Ce phénomène use les roches et les sols. | L'érosion est un phénomène. Ce phénomène use les roches et les sols. | — |
| vocabulaire | L'évaporation est un changement d'état qui transforme un liquide en gaz. | Évaporation : changement qui état qui transforme transforme liquide en gaz. | Évaporation : changement d'état qui transforme un liquide en gaz. | — |
| vocabulaire | Un verbe est un mot qui exprime une action ou un état. | Verbe : mot qui exprime une action ou. | Verbe : mot qui exprime une action ou un état. | oubli |
| simple | Les feuilles sont vertes parce que la chlorophylle réfléchit la lumière verte. | ✅ La chlorophylle réfléchit la lumière verte. C'est pourquoi les feuilles sont vertes. | identique | — |
| simple | Le désert est aride parce que les pluies y sont très rares. | Les pluies y sont très rares. C'est pourquoi le désert est aride. | Les pluies sont très rares dans le désert. C'est pourquoi le désert est aride. | — |
| simple | Comme la Terre tourne sur elle-même, le jour et la nuit se succèdent. | La La terre tourne sur elle-même. C'est pourquoi le jour se se succèdent. | La Terre tourne sur elle-même. C'est pourquoi le jour et la nuit se succèdent. | oubli |
| resume | Les poumons, qui contiennent des millions d'alvéoles, permettent les échanges gazeux. | ✅ Les poumons permettent les échanges gazeux. | identique | — |
| resume | L'estomac, qui se trouve sous le diaphragme, brasse les aliments. | ✅ L'estomac brasse les aliments. | identique | — |
| simple | La Lune, qui tourne autour de la Terre, réfléchit la lumière du Soleil. | La lune lune tourne autour de la terre. Elle réfléchit la lumière du soleil soleil. | La Lune tourne autour de la Terre. Elle réfléchit la lumière du Soleil. | — |
| simple | Le foie, qui pèse environ 1,5 kg, fabrique la bile. | ✅ Le foie pèse environ 1,5 kg. Il fabrique la bile. | identique | — |
| etapes | La fleur comprend quatre parties : les sépales, les pétales, les étamines et le pistil. | ✅ La fleur comprend quatre parties : 1. les sépales 2. les pétales 3. les étamines 4. le pistil | identique | — |
| etapes | La matière existe sous trois états : l'état solide, l'état liquide et l'état gazeux. | ✅ La matière existe sous trois états : 1. l'état solide 2. l'état liquide 3. l'état gazeux | identique | — |
| etapes | D'abord les dents broient les aliments, puis l'estomac les brasse, enfin l'intestin absorbe les nutriments. | 1. Les dents broient les aliments. 2. L'estomac brasse les brasse. 3. L'intestin absorbe les nutriments. | 1. Les dents broient les aliments. 2. L'estomac les brasse. 3. L'intestin absorbe les nutriments. | — |
| etapes | D'abord la graine absorbe l'eau, puis la racine perce l'enveloppe, enfin la tige sort de terre. | ✅ 1. La graine absorbe l'eau. 2. La racine perce l'enveloppe. 3. La tige sort de terre. | identique | — |
| simple | Les plantes ouvrent leurs stomates pour absorber le dioxyde de carbone. | Les plantes ouvrent leurs stomates. Le but est de absorber le dioxyde de carbone. | Les plantes ouvrent leurs stomates. Le but est d'absorber le dioxyde de carbone. | — |
| simple | Les banques prêtent de l'argent afin de financer les entreprises. | ✅ Les banques prêtent de l'argent. Le but est de financer les entreprises. | identique | — |
| simple | Le cuivre conduit l'électricité, mais le plastique ne conduit pas l'électricité. | ✅ Le cuivre conduit l'électricité. Mais le plastique ne conduit pas l'électricité. | identique | — |
| simple | Le son se propage dans l'air, mais il ne se propage pas dans le vide. | Le son se propage dans l'air. Mais ne se propage pas le propage. | Le son se propage dans l'air. Mais il ne se propage pas dans le vide. | oubli |
| simple | Les virus ne sont pas des cellules. | ✅ Les virus ne sont pas des cellules. | identique | — |
| simple | La Révolution française commence en 1789. | La révolution révolution française commence en 1789. | La Révolution française commence en 1789. | — |

## Courbe d'entraînement

| Pas | Perte | Perte de validation | Exact en validation |
|---|---|---|---|
| 250 | 0.4195 | 0.2946 | 25,3 % |
| 500 | 0.1425 | 0.1307 | 57,7 % |
| 750 | 0.1304 | 0.1046 | 66,3 % |
| 1000 | 0.1005 | 0.0856 | 68,0 % |
| 1250 | 0.1009 | 0.077 | 71,3 % |
| 1500 | 0.0719 | 0.0721 | 74,0 % |
| 1750 | 0.0574 | 0.0612 | 77,3 % |
| 2000 | 0.0314 | 0.05 | 80,7 % |
| 2250 | 0.0546 | 0.042 | 86,0 % |
| 2500 | 0.0404 | 0.0394 | 86,7 % |
| 2750 | 0.0368 | 0.0361 | 88,0 % |
| 3000 | 0.0292 | 0.0359 | 89,0 % |

## Comparaison avec les expériences précédentes

| Référence | Jeu | Avant | Maintenant | Écart (points) |
|---|---|---|---|---|
| 001 | Mots inédits (synthétique) | 38,0 % | 88,7 % | +50,7 |
| 001 | Tournures inédites (synthétique) | 19,2 % | 9,8 % | -9,4 |
| 001 | Phrases réelles, partie analysée | 8,0 % | 44,0 % | +36,0 |
| 001 | Phrases réelles, partie scellée | 8,0 % | 28,0 % | +20,0 |

**Régressions (plus de 3 points) :** Tournures inédites (synthétique) : recul par rapport à 001
