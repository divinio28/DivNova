# Étude : images, graphiques et UML

31 décembre 2026. Étude faite à partir des documentations et publications citées. **Aucun modèle visuel n'a été exécuté par DivNova** : les chiffres des modèles sont ceux de leurs auteurs. Coût prévu : 0 €.

## Point de départ

| | État dans DivNova |
|---|---|
| Texte, titres, pages, positions | Terminé et testé |
| Images d'un PDF | Comptées et signalées, ni extraites ni comprises |
| Tableaux | Repérés, leurs cellules ne sont pas encore interprétées |
| Exercices | Tirés du texte, avec contrôle de fidélité |
| Diagrammes UML | Diagrammes de classes, dans l'application ; sujets pas encore tirés du cours |

## Principe retenu

Ce qui peut être calculé n'est pas confié à un réseau. Un modèle sert seulement à **lire** une image, et son résultat est contrôlé avant usage.

| Besoin | Moyen | Modèle |
|---|---|---|
| Générer, vérifier, dessiner et corriger un diagramme | Structure en Rust | non |
| Générer un graphique et ses questions | Données du cours, calculs exacts en Rust | non |
| Extraire une image, sa page et sa position | Lecteur PDF en Rust | non |
| Lire un graphique dessiné en vectoriel dans le PDF | Tracés et textes du PDF en Rust, sans deviner | non |
| Reconnaître le type d'une image | Petit classifieur | oui |
| Lire les mots d'une image ou d'un scan | OCR | oui |
| Lire les valeurs d'un graphique en pixels | OCR des axes, puis géométrie ; modèle spécialisé en dernier recours | en partie |
| Décrire un schéma scientifique | Modèle image-texte ; faisabilité non établie | oui |

## Modèles comparés

| Modèle | Rôle | Taille | Licence | Avis |
|---|---|---|---|---|
| DocumentFigureClassifier v2.5 | Type d'image, 26 classes | v1 : 4,07 M de paramètres, 16,3 Mo | MIT | **À essayer en premier.** Classes inégales : précision 0,57 pour l'une d'elles selon sa fiche |
| PP-OCRv5 mobile, écriture latine | Lire le texte, dont le français | 7,5 à 8 Mo, plus la détection | Apache 2.0 | **À essayer.** 84,7 % annoncés sur 3 111 images. Mémoire de 1,8 à 2,2 Go dans la mesure de l'éditeur sur serveur : à revérifier absolument sur téléphone |
| Granite-Docling 258M | Page → structure, graphiques compris | 133 Mo (Q4) plus la partie image | Apache 2.0 | Anglais surtout. Un essai publié : 310 s pour 2 pages sur processeur. **Trop lent pour un téléphone modeste en l'état** |
| SmolVLM-256M | Questions sur une image | 256 M de paramètres | Apache 2.0 | Anglais. Risque d'inventer : seulement avec un contrôle. Moins de 1 Go de mémoire GPU annoncé |
| DePlot | Graphique → tableau | non vérifiée | à vérifier | Une étude de 2026 rapporte des modèles généralistes meilleurs sur 6 types de graphiques |

Les modèles ne seront pas dans l'APK : téléchargement facultatif, puis usage hors ligne.

## PlantUML, Mermaid ou moteur propre

| | PlantUML | Mermaid | Moteur Rust de DivNova |
|---|---|---|---|
| Technique | Java, avec Graphviz ou son équivalent Java Smetana | JavaScript, dans un navigateur | Rust, déjà dans l'application |
| Hors ligne sur Android | Conçu pour Java de bureau ; portage non essayé | Possible dans une WebView | oui |
| Types UML | Les sept demandés | Classes, séquence, états ; pas de type dédié aux cas d'utilisation, composants et déploiement dans les documents consultés | Classes aujourd'hui, les autres à écrire |
| Corriger la réponse d'un élève | non | non | oui, par comparaison des structures |
| Montrer une erreur sur le dessin | à ajouter | à ajouter | oui |
| Licence | Au choix : GPL, LGPL, Apache, EPL, MIT… | MIT | Apache 2.0 |

**Choix : moteur propre**, car l'exercice a besoin de la structure, pas seulement de l'image. Mermaid sert de contrôle extérieur : la version 13.0.0 a lu sans erreur le diagramme d'exemple exporté.

## Jeux de données possibles

| Jeu | Contenu | Licence | Remarque |
|---|---|---|---|
| AI2D | Environ 5 000 schémas scolaires annotés, en anglais | CC BY-SA | Images recueillies sur Google Images : leurs droits propres sont incertains. Évaluation seulement, sans les republier |
| Images UML (Applied Sciences, 2024) | 2 626 images, 6 types | à vérifier | Pour reconnaître un type de diagramme |
| Graphiques produits par DivNova | Image et données exactes | Apache 2.0 | Vérité connue par construction ; à compléter par de vrais graphiques |

Aucun PDF d'utilisateur ni aucune de ses images n'y entrera.

## Architecture visée

```
PDF → document-parser → texte et positions  → divcore
                      → images et tracés    → lecture visuelle (facultative) → contrôle ┐
                                                                                       ↓
              diagram-engine, chart-engine ← structures vérifiées ← divcore (page source)
                      ↓
              scène dessinée par Compose, exercice, correction visuelle
```

Une information lue dans une image est une **déduction** : elle garde sa page, sa zone et son degré de certitude, et n'est jamais présentée comme écrite dans le cours.

## Étapes et conditions de réussite

1. **Diagrammes de classes** : moteur. *Fait, voir [TESTING](../TESTING.md).*
2. **Dans l'application** : dessin zoomable, trouver l'erreur, compléter, correction visuelle. Condition : testé sur Android 8 et 14.
3. **Énoncé tiré du cours** : seulement quand les relations du cours sont établies par une phrase ; sinon l'application le dit et propose un exercice du domaine, présenté comme tel.
4. **Autres diagrammes UML** : séquence, états, activité, cas d'utilisation, composants, déploiement.
5. **Graphiques** : courbes, barres, secteurs, nuages, histogrammes, avec questions calculées.
6. **Images du PDF** : extraction avec page et position, puis exercices d'identification à partir des légendes écrites dans le PDF.
7. **Modèles de lecture** : essais dans le cloud, puis mesure de la mémoire et du temps sur un vrai téléphone avant toute intégration.

## Risques

- Un modèle image-texte peut inventer. Sans contrôle possible, le résultat n'est pas montré.
- La mémoire est la limite principale des téléphones modestes. Aucune mesure n'a encore été faite.
- Un cours d'informatique ne contient pas toujours de quoi construire un diagramme cohérent.

## Sources

- Classifieur : https://huggingface.co/docling-project/DocumentFigureClassifier-v2.5
- OCR : https://huggingface.co/PaddlePaddle/latin_PP-OCRv5_mobile_rec, https://paddlepaddle.github.io/PaddleOCR/main/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5.html, https://huggingface.co/monkt/paddleocr-onnx
- Granite-Docling : https://huggingface.co/ibm-granite/granite-docling-258M, https://huggingface.co/infil00p/granite-docling-258M-GGUF, essai sur processeur : https://docling.org/vlm/
- SmolVLM : https://huggingface.co/HuggingFaceTB/SmolVLM-256M-Instruct, https://arxiv.org/abs/2504.05299
- Graphiques : https://arxiv.org/abs/2212.10505, https://arxiv.org/abs/2605.06021
- AI2D : https://allenai.org/data/diagrams, https://arxiv.org/abs/1603.07396
- Images UML : https://www.mdpi.com/2076-3417/14/23/10873
- PlantUML : https://plantuml.com/download, https://plantuml.com/layout-engines ; Mermaid : https://github.com/mermaid-js/mermaid
