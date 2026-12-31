# Chronologie · Timeline

[Français](#français) · [English](#english)

**Statut : expérimental.** / **Status: experimental.**

## Français

`rust/chronology-engine` lit les dates d'un cours, place les événements sur une frise et propose des exercices d'ordre. Il ne contient **aucune liste d'événements connus** : tout vient du document, donc il sert aussi en géologie, en informatique, en droit ou pour les étapes d'une expérience.

### Règles

1. **Une date garde son imprécision.** « En 1789 » couvre un an, « au XVIIIe siècle » cent ans, « vers 1450 » dix ans de plus de chaque côté.
2. **Rien n'est complété.** « Le 14 juillet » sans année, « 03/04/1789 » en anglais, « avant 1789 », « deux ans plus tard » : la phrase est montrée à part, avec la raison. Aucune année n'est calculée à la place du cours.
3. **Un événement est un extrait exact**, avec sa page. La date en est retirée pour les exercices ; « … » marque sa place.
4. **On ne compare que ce qui est sûr.** « En 1789 » et « le 14 juillet 1789 » ne sont jamais demandés ensemble.
5. **Plusieurs dates dans une phrase** : si on ne peut pas dire laquelle va avec quoi, la phrase reste à lire dans le texte.
6. **Liens** : « pendant » vient des dates ; « suite de » seulement si la phrase suivante du cours le dit (« En conséquence… »).
7. **Étapes sans date** : « Étape 1 », « D'abord… Ensuite… Enfin… » gardent l'ordre du cours.

### Exercices

Lequel vient en premier, remettre dans l'ordre (glisser une poignée ou utiliser les flèches), donner à chaque événement sa date. La correction explique chaque paire inversée, avec les deux dates, puis montre les phrases du cours. Ce qui a été manqué revient.

### Mesures (1er janvier 2027)

Les échantillons ont été tirés au hasard et relus un par un. Une date est juste si son texte et son sens le sont.

| Textes | Dates justes |
|---|---|
| Cours d'histoire français jamais vus, première lecture | 98 sur 100 |
| Cours d'histoire anglais jamais vus, première lecture | 107 sur 110 |
| Autre manuel anglais, jamais vu, après correction | 99 sur 100 ; la dernière laissée « sans année » à tort |
| Autre cours français, après correction | 100 sur 100, mais 14 lignes de cette source avaient été vues |

- **Erreurs de la première lecture** : des périodes lues à moitié (« du XVIe au début du XIXe siècle »), un verbe pris dans la date. Corrigées.
- **Dates manquées** : environ 5 % des phrases qui contiennent une année, estimé sur 100 phrases relues. Surtout des lignes de tableau et des tournures comme « as 1861 progressed ».
- **Page citée** : dans 109 vrais PDF, 1 479 phrases sur 1 490 retrouvées à la page annoncée par un autre lecteur de PDF. Les 11 autres sont surtout des morceaux de tableaux d'une même fiche.
- **Autres matières** : dates trouvées dans des cours de droit, biologie, informatique et anthropologie. Échantillon lu : 19 en français, 45 en anglais.

```bash
cd rust
cargo run --release -p chronology-engine --example timeline -- mon-cours.pdf
cargo run --release -p chronology-engine --example timeline -- mon-cours.pdf --all
```

### Limites

- **Une date juste ne fait pas toujours un événement.** Dans le dernier manuel anglais, environ une phrase sur six était une référence de livre ou un objectif pédagogique.
- Une fiche très mise en page (encadrés, schémas) donne des textes mélangés. Ils sont écartés des exercices quand cela se voit, pas toujours.
- Deux dates pour un même fait dans deux chapitres donnent deux événements.
- Pas de calendrier républicain, ni de dates écrites en toutes lettres (« dix-sept cent quatre-vingt-neuf »).
- Les cartes, tableaux et images ne sont pas lus.

## English

`rust/chronology-engine` reads the dates of a course, draws a timeline and asks about the order. It holds **no list of known events**, so any subject works: history, geology, computing, law, the steps of an experiment.

- A date keeps its imprecision: a year covers a year, a century a hundred years.
- Nothing is completed. A missing year, "03/04/1789", "before 1789" or "two years later" are listed apart with the reason.
- An event is an exact extract with its page. Only events whose order is certain are compared.
- Exercises: which came first, put back in order by dragging or with arrows, give each event its date. The correction explains every reversed pair.

| Texts, random samples read one by one | Right dates |
|---|---|
| Unseen French history courses, first reading | 98 of 100 |
| Unseen English history courses, first reading | 107 of 110 |
| Another unseen English textbook, after fixes | 99 of 100 |
| Pages quoted, 109 real PDFs, checked with another reader | 1,479 of 1,490 |

**Limits:** a right date is not always an event (about one in six in the last textbook was a book title or a learning objective). About 5% of sentences holding a year are missed, mostly rows of tables. Pages full of boxes and drawings give mixed texts.
