# Données de l'élève · Learner data

[Français](#français) · [English](#english)

**Statut : implémenté, testé sur émulateurs Android 8 et 14** ([résultats](TESTING.md)), pas encore sur un téléphone. / **Status: implemented, tested on Android 8 and 14 emulators** ([results, in French](TESTING.md)), not on a phone yet.

## Français

Règle : aucune réponse, aucun niveau et aucun cours ne se perd en silence.

### Une notion garde son identité

Le nom d'une notion est sa forme la plus fréquente dans le cours. Une meilleure lecture peut donc le changer. Avant, la progression suivait ce nom et pouvait disparaître. Chaque notion a maintenant un numéro, dans la table `notions`, et les réponses y renvoient.

Après chaque analyse, le moteur retrouve les notions déjà connues, du signe le plus sûr au moins sûr :

1. les mêmes mots, quelle que soit leur forme (« cellule », « cellules ») ;
2. la même phrase de définition, si elle ne laisse aucun choix ;
3. le même nom.

Une notion qui n'est plus dans le cours est gardée avec ses réponses, et retrouvée si elle revient.

### Mise à jour des anciennes bases

La version 6 ajoute une table et trois colonnes ; elle ne réécrit aucune ligne. Les anciennes réponses gardent leur texte et reçoivent leur numéro à l'ouverture du cours, car seul son contenu dit de quelle notion il s'agit. Un ancien nom qui ne correspond à rien devient une notion à part.

### Supprimer, importer, s'interrompre

- **Supprimer** : cours, réponses, niveaux, chronologie et notions partent ensemble ou pas du tout. Le document est d'abord mis de côté, et il revient si la suppression échoue.
- **Importer** : le document est copié sous un nom provisoire et ne prend sa place qu'une fois le cours enregistré. Un import annulé ne laisse rien.
- **Au démarrage**, une interruption est réparée : un import enregistré est terminé, une suppression non enregistrée est annulée, une copie provisoire sans cours est effacée.
- **Un document complet qui n'appartient à aucun cours n'est jamais effacé d'office.** Il est relu et rendu à la bibliothèque. Il n'est retiré que si DivNova ne peut pas le lire, ou si sa lecture avait fermé l'application.

### Limites

- Si deux notions deviennent une seule, les réponses de l'autre sont gardées mais ne comptent plus dans le niveau.
- Si les mots et la phrase de définition d'une notion changent en même temps, elle est prise pour une nouvelle.
- Les exercices d'ordre de la chronologie suivent le texte de l'événement, pas un numéro : une autre lecture de ce texte peut les détacher.
- Un document rendu à la bibliothèque a perdu son nom de fichier : il porte le titre de son premier chapitre.
- Il n'y a pas d'export : un téléphone perdu emporte la progression.

## English

Rule: no answer, no level and no course is ever lost silently.

### A notion keeps its identity

The name of a notion is its most frequent form in the course. A better reading can therefore change it. Progress used to follow that name and could disappear. Each notion now has a number, in the `notions` table, and answers refer to it.

After each analysis, the engine finds the known notions again, from the surest sign to the least sure:

1. the same words, whatever their form ("market", "markets");
2. the same defining sentence, when it leaves no choice;
3. the same name.

A notion that is no longer in the course is kept with its answers, and found again if it comes back.

### Updating older databases

Version 6 adds one table and three columns; it rewrites no row. Older answers keep their text and get their number when the course is opened, because only its content says which notion is meant. An old name that matches nothing becomes a notion of its own.

### Deleting, importing, being interrupted

- **Deleting**: course, answers, levels, chronology and notions go together or not at all. The document is set aside first, and comes back if the deletion fails.
- **Importing**: the document is copied under a temporary name and only takes its place once the course is stored. A cancelled import leaves nothing.
- **At start**, an interruption is repaired: a stored import is finished, an unrecorded deletion is undone, a temporary copy without a course is removed.
- **A complete document that belongs to no course is never removed outright.** It is read again and given back to the library. It is only removed when DivNova cannot read it, or when reading it had closed the application.

### Limits

- When two notions become one, the answers of the other are kept but no longer count in the level.
- When the words and the defining sentence of a notion change at the same time, it is taken for a new one.
- Exercises about the order of events follow the text of the event, not a number: another reading of that text can detach them.
- A document given back to the library has lost its file name: it gets the title of its first chapter.
- There is no export: a lost phone takes the progress with it.
