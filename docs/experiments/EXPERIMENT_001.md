# Expérience 001 : Témoin : petit Transformer avec copie

Rapport généré par `models/training/report.py` à partir des mesures de [`metrics/001.json`](metrics/001.json). Les commentaires humains sont dans [l'analyse des erreurs](../reports/ERROR_ANALYSIS.md).

- **Date :** 2026-12-31 00:41 UTC
- **Code :** `3f377b08ad1cac4e9a78087ef18a719c66b305a5`
- **Exécution :** https://github.com/divinio28/DivNova/actions/runs/52868730253
- **Hypothèse :** Un modèle d'environ deux millions de paramètres apprend les transformations de forme du dataset v1. Entraîné sans masquage, il risque de mal traiter les mots absents de son vocabulaire : cette expérience sert de témoin pour mesurer ce défaut.
- **Changement :** Première expérience.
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
| hide_rate | 0.0 |
| Graine | 1 |
| Dataset | v1, SHA-256 `a6dde284036d89b3077a4e16cd13fe9b8ca9a37f7a6e5b8752c68937d89da3ff` |
| Exemples, test_gabarits_inedits | 1000 |
| Exemples, test_mots_inedits | 1000 |
| Exemples, train | 24000 |
| Exemples, validation | 1000 |
| Machine | 4 cœurs, GPU : non, Linux-7.0.0-1024-azure-x86_64-with-glibc2.43, PyTorch 2.16.0+cpu |
| Durée | 21,5 min en 2 session(s) : pas 0 à 1500, pas 1500 à 3000 |
| Meilleur checkpoint | pas 1250 |
| SHA-256 du modèle | `2c9c3582db1b17361d903383cf46b163bca80b1ef92beaa207ba47e76f91094a` |
| Taille du fichier | 10,5 Mo, non quantifié |

## Résultats

| Jeu | Phrases | Exact | Sans défaut détecté | Utile | Utile, copie seule |
|---|---|---|---|---|---|
| Mots inédits (synthétique) | 1000 | 38,0 % | 46,2 % | 46,2 % | 5,1 % |
| Tournures inédites (synthétique) | 1000 | 19,2 % | 33,1 % | 33,1 % | 0,0 % |
| Phrases réelles, partie analysée | 25 | 8,0 % | 20,0 % | 20,0 % | 8,0 % |
| Phrases réelles, partie scellée | 25 | 8,0 % | 20,0 % | 20,0 % | 8,0 % |

Longueur moyenne des phrases sur la partie scellée : 10,9 mots avant, 6,0 après.

Temps par phrase sur un cœur de cette machine : 15 ms (médiane), 37 ms (maximum). Ce n'est pas une mesure Android.

**Limites de ces mesures :** le contrôle automatique repère des mots ajoutés, oubliés, des nombres, des négations et certains rôles inversés. Il ne juge ni la grammaire ni le sens. **Aucune évaluation humaine n'a encore été faite.** Chaque partie réelle ne compte que quelques dizaines de phrases : un écart de quelques points n'est pas significatif.

## Réponses exactes par phénomène

| Phénomène | Mots inédits (synthétique) | Tournures inédites (synthétique) | Phrases réelles, partie analysée | Phrases réelles, partie scellée |
|---|---|---|---|---|
| but | 37/102 | 0/90 | 0/2 | 0/2 |
| cause | 30/95 | 18/100 | 0/3 | 0/3 |
| definition | 94/145 | 68/141 | 0/4 | 0/4 |
| enumeration | 63/93 | 0/99 | 1/2 | 2/2 |
| incise | 80/153 | 63/146 | 0/4 | 0/4 |
| opposition | 29/85 | 42/100 | 1/2 | 0/2 |
| passif | 7/167 | 0/212 | 0/4 | 0/4 |
| retenue | 39/51 | — | 0/2 | 0/2 |
| sequence | 1/109 | 1/112 | 0/2 | 0/2 |

## Défauts détectés

| Jeu | Défauts | Différents de la référence sans défaut détecté |
|---|---|---|
| Mots inédits (synthétique) | oubli : 529, ajout : 141, nombre : 28, répétition : 17, négation : 10, rôles inversés : 5, sujet perdu : 2 | 82 |
| Tournures inédites (synthétique) | oubli : 611, ajout : 200, répétition : 121, nombre : 120, rôles inversés : 105, négation : 31, sujet perdu : 1 | 139 |
| Phrases réelles, partie analysée | oubli : 19, ajout : 3, répétition : 3, négation : 2, rôles inversés : 1 | 3 |
| Phrases réelles, partie scellée | oubli : 20, ajout : 2, répétition : 2, nombre : 2, rôles inversés : 1 | 3 |

## Phrases réelles, partie analysée

Les sorties de la partie scellée ne sont pas publiées.

| Consigne | Source | Sortie du modèle | Référence | Défauts |
|---|---|---|---|---|
| simple | La lumière est absorbée par la chlorophylle. | La chlorophylle transporte la lumière. | La chlorophylle absorbe la lumière. | ajout, oubli |
| simple | L'oxygène est transporté par les globules rouges. | Les globules rouges rouges rouges. | Les globules rouges transportent l'oxygène. | oubli |
| simple | Le pouvoir législatif est exercé par le Parlement. | Le parlement cultive le pouvoir. | Le Parlement exerce le pouvoir législatif. | ajout, oubli |
| simple | Les roches sont lentement transformées par la chaleur et la pression. | La pression éclaire lentement les roches. | La chaleur et la pression transforment lentement les roches. | ajout, oubli, rôles inversés |
| simple | La photosynthèse est un processus qui permet aux plantes de fabriquer du glucose. | La photosynthèse est un processus. Ce processus aux aux aux de fabriquer. | La photosynthèse est un processus. Ce processus permet aux plantes de fabriquer du glucose. | oubli |
| simple | On appelle érosion un phénomène qui use les roches et les sols. | Érosion est un phénomène. Ce phénomène use les roches. | L'érosion est un phénomène. Ce phénomène use les roches et les sols. | oubli |
| vocabulaire | L'évaporation est un changement d'état qui transforme un liquide en gaz. | Évaporation : changement qui transforme liquide en liquide en en en en en en en en Ce. | Évaporation : changement d'état qui transforme un liquide en gaz. | oubli, répétition |
| vocabulaire | Un verbe est un mot qui exprime une action ou un état. | Verbe : action qui exprime ou ou. | Verbe : mot qui exprime une action ou un état. | oubli |
| simple | Les feuilles sont vertes parce que la chlorophylle réfléchit la lumière verte. | La lumière réfléchit la lumière. C'est pourquoi les feuilles sont vertes sont vertes. | La chlorophylle réfléchit la lumière verte. C'est pourquoi les feuilles sont vertes. | oubli |
| simple | Le désert est aride parce que les pluies y sont très rares. | Les pluies sont très rares. C'est pourquoi le désert est désert est aride. | Les pluies sont très rares dans le désert. C'est pourquoi le désert est aride. | — |
| simple | Comme la Terre tourne sur elle-même, le jour et la nuit se succèdent. | La nuit La terre elle-même elle-même jour. C'est pourquoi le se et la nuit. | La Terre tourne sur elle-même. C'est pourquoi le jour et la nuit se succèdent. | oubli |
| resume | Les poumons, qui contiennent des millions d'alvéoles, permettent les échanges gazeux. | Les poumons échanges les gazeux. | Les poumons permettent les échanges gazeux. | — |
| resume | L'estomac, qui se trouve sous le diaphragme, brasse les aliments. | L'estomac, les aliments. | L'estomac brasse les aliments. | — |
| simple | La Lune, qui tourne autour de la Terre, réfléchit la lumière du Soleil. | La lune tourne autour de la terre Elle réfléchit la lumière du lumière. | La Lune tourne autour de la Terre. Elle réfléchit la lumière du Soleil. | oubli |
| simple | Le foie, qui pèse environ 1,5 kg, fabrique la bile. | Le foie pèse 1,5 kg kg. Il fabrique la bile. | Le foie pèse environ 1,5 kg. Il fabrique la bile. | oubli |
| etapes | La fleur comprend quatre parties : les sépales, les pétales, les étamines et le pistil. | ✅ La fleur comprend quatre parties : 1. les sépales 2. les pétales 3. les étamines 4. le pistil | identique | — |
| etapes | La matière existe sous trois états : l'état solide, l'état liquide et l'état gazeux. | La matière sous trois états : 1. l'état solide 2. l'état 3. l'état | La matière existe sous trois états : 1. l'état solide 2. l'état liquide 3. l'état gazeux | oubli |
| etapes | D'abord les dents broient les aliments, puis l'estomac les brasse, enfin l'intestin absorbe les nutriments. | 1. Les dents aliments aliments. 2. L'estomac brasse brasse brasse brasse brasse brasse les intestin. 3. Les estomac nutriments. | 1. Les dents broient les aliments. 2. L'estomac les brasse. 3. L'intestin absorbe les nutriments. | oubli, répétition |
| etapes | D'abord la graine absorbe l'eau, puis la racine perce l'enveloppe, enfin la tige sort de terre. | 1. La graine absorbe l'eau. 2. La racine perce perce perce enveloppe enveloppe. 3. La tige de terre. | 1. La graine absorbe l'eau. 2. La racine perce l'enveloppe. 3. La tige sort de terre. | oubli |
| simple | Les plantes ouvrent leurs stomates pour absorber le dioxyde de carbone. | Les plantes leurs stomates stomates. Le but est de dioxyde le carbone le carbone de. | Les plantes ouvrent leurs stomates. Le but est d'absorber le dioxyde de carbone. | oubli |
| simple | Les banques prêtent de l'argent afin de financer les entreprises. | Les banques de l'argent argent. Le but est de financer les entreprises. | Les banques prêtent de l'argent. Le but est de financer les entreprises. | oubli |
| simple | Le cuivre conduit l'électricité, mais le plastique ne conduit pas l'électricité. | ✅ Le cuivre conduit l'électricité. Mais le plastique ne conduit pas l'électricité. | identique | — |
| simple | Le son se propage dans l'air, mais il ne se propage pas dans le vide. | Le son propage propage air air dans il. Mais ne propage ne propage ne dans dans dans dans dans. | Le son se propage dans l'air. Mais il ne se propage pas dans le vide. | oubli, négation, répétition |
| simple | Les virus ne sont pas des cellules. | Les virus ne sont des cellules. | Les virus ne sont pas des cellules. | négation |
| simple | La Révolution française commence en 1789. | La révolution commence commence 1789 en | La Révolution française commence en 1789. | oubli |

## Courbe d'entraînement

| Pas | Perte | Perte de validation | Exact en validation |
|---|---|---|---|
| 250 | 0.2771 | 0.3387 | 20,3 % |
| 500 | 0.0925 | 0.2227 | 33,7 % |
| 750 | 0.0588 | 0.3125 | 30,3 % |
| 1000 | 0.0659 | 0.3405 | 24,3 % |
| 1250 | 0.0489 | 0.2639 | 42,3 % |
| 1500 | 0.0411 | 0.3016 | 32,0 % |
| 1750 | 0.0292 | 0.4271 | 14,3 % |
| 2000 | 0.0079 | 0.4866 | 11,0 % |
| 2250 | 0.0136 | 0.5629 | 7,0 % |
| 2500 | 0.0087 | 0.4846 | 10,0 % |
| 2750 | 0.0065 | 0.5164 | 7,0 % |
| 3000 | 0.0041 | 0.5166 | 7,0 % |

## Comparaison avec les expériences précédentes

Première expérience : aucune comparaison possible.

**Régressions (plus de 3 points) :** aucune.
