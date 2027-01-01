# Progression sur de vrais PDF

1er janvier 2027, serveur Linux. Un élève **simulé** suit de vrais cours. Cela vérifie le fonctionnement, pas l'efficacité de l'apprentissage.

## Choix des documents

136 PDF pris dans 28 dépôts GitHub publics, au plus 6 par dépôt français et 12 par dépôt anglais, choisis par empreinte du nom de fichier et non à la main. Leurs textes ne sont pas dans le projet. Certains ne sont pas des cours : plannings, corrigés, notices.

## Résultats

| | Français | Anglais |
|---|---|---|
| Documents | 98 | 38 |
| Refusés avec une raison (scan ou image sans texte, format) | 22 | 15 |
| Lus, mais **aucune notion clairement définie** | 40 | 8 |
| Suivis du diagnostic aux révisions | 36 | 15 |
| Pages de ces cours | 1 452 | 2 143 |
| Notions | 225 | 241 |
| Exercices joués | 538 | 453 |
| Révisions arrivées à leur date | 253 | 132 |
| Anomalies du parcours | 0 | 0 |
| Phrases montrées, retrouvées à la page annoncée | **330 sur 330** | **508 sur 508** |

**Limite principale : 48 documents lisibles sur 99 ne donnent aucune progression**, surtout des formulaires de mathématiques, des énoncés et des corrigés. L'application le dit au lieu d'inventer.

## Ce qui est vérifié pour chaque cours

1. Import et analyse, ou refus motivé.
2. Notions : chaque extrait est relu à sa place dans le document.
3. Diagnostic : autant de questions que de notions, 12 au plus, jamais deux fois la même.
4. Exercices : la question est une phrase exacte, et le mot caché est bien la réponse.
5. Reprise : la séance suivante commence par une notion manquée, expliquée d'abord.
6. Révision : à la date prévue, la notion due est demandée.
7. Pages : chaque phrase montrée est recherchée à la page annoncée par `pdftotext`, qui ne partage aucun code avec DivNova.

Contrôle du contrôle : avec des pages décalées de 3, 14 phrases sur 838 seulement semblent encore à leur place. 808 phrases sont identiques lettre pour lettre ; pour les 30 autres, coupées par une note ou une colonne, au moins 90 % des mots sont sur la page.

## Défaut trouvé et corrigé

Des PDF réels déclarent de fausses largeurs de lettres. DivNova mélangeait alors deux mots voisins (« Rememb eAr:ticle » pour « Remember: Article »). Avant la correction, 43 des 821 phrases montrées étaient illisibles, presque toutes dans trois documents.

| Mots relus à l'identique par un autre lecteur, 136 PDF | Avant | Après |
|---|---|---|
| Ensemble | 95,2 % | 99,3 % |
| Cahier d'électronique (LaTeX) | 91,1 % | 99,2 % |
| Notes de droit constitutionnel | 84,9 % | 99,9 % |
| Notes de droit des contrats | 84,3 % | 99,9 % |

Aucun document n'a perdu plus de 0,3 point.

## Nouvelle mesure après la correction des pieds de page

Plus tard le 1er janvier 2027, un pied de page qui nomme le chapitre est reconnu. Mêmes 136 PDF : français, **34 suivis** au lieu de 36, 328 phrases sur 328 à la bonne page ; anglais inchangé, 508 sur 508. Les deux fiches perdues devaient leur unique notion à un en-tête. Toujours 0 anomalie. Le tableau du haut garde la première mesure.

## Refaire

```bash
cd rust
cargo run --release -p progress-engine --example journey -- *.pdf > /tmp/journey.txt
python3 ../scripts/progress/verify_pages.py /tmp/journey.txt --wrong
```

Deux de ces cours sont aussi suivis dans l'application, sur émulateur : `scripts/fetch-real-pdfs.sh`, [résultats](../TESTING.md).

## Reste à faire

Un essai sur un vrai téléphone, par une vraie personne : [guide](../PHONE_TRIAL.md).
