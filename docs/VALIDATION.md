# Validation continue · Continuous validation

[Français](#français) · [English](#english) · [Dernier rapport](reports/validation/LATEST.md)

## Français

Les tests unitaires disent qu'une fonction fait ce que son auteur voulait. La validation pose une autre question : **un élève obtiendrait-il la bonne réponse ?** Les réponses attendues sont écrites avant de regarder ce que fait DivNova, et le programme qui interroge le moteur ne les connaît pas.

### Trois niveaux

| Niveau | Quand | Contenu |
|---|---|---|
| Rapide | À chaque changement du moteur | Documents, élèves simulés, 1 000 fichiers abîmés, porte des modèles. Tests Rust et Kotlin dans `ci.yml` |
| Complet | À chaque étape | Le précédent, et tous les parcours sur émulateurs Android 8 et 14 |
| Approfondi | Chaque dimanche, ou à la demande | 20 000 fichiers abîmés, vrais cours suivis par un élève simulé, 100 000 calculs refaits par un autre programme |

Tout tourne sur les machines gratuites de GitHub, en lecture seule. Rien n'est publié.

### Documents

`validation/build.py` fabrique 13 PDF, tous écrits pour DivNova : cours, exercices et corrigés, tableaux, courbes, formules, carte, image scientifique, diagramme UML, page scannée, 400 pages. `validation/corpus.json` contient les questions. Certaines n'emploient aucun mot du cours : elles distinguent la compréhension de la recherche de mots. D'autres portent sur une information absente : DivNova doit le dire.

Seul le premier passage montré compte, car c'est lui que l'élève lit.

### Sept élèves simulés

Primaire et fractions, CEPE, physique au lycée, bases de données à l'université, UML, administration réseau, anglais. Chaque scénario est joué trois fois : l'élève prévu, un élève perdu, un expert. On vérifie que ce qui est nouveau est expliqué, que l'explication n'est pas une copie du cours, que les exercices ressemblent à ceux de la discipline, que les corrections sont justifiées, que la difficulté et les niveaux séparent le débutant de l'expert.

### Règles

- **Un contrôle qui échoue est toujours affiché**, avec ce que DivNova a répondu.
- L'exécution devient rouge dès qu'un contrôle qui réussissait échoue (`validation/baseline.json`), ou qu'une limite de temps ou de mémoire est dépassée. Ce que DivNova n'a jamais su faire est une lacune listée, pas un accident.
- `--accept` met à jour la référence et refuse d'en perdre un seul contrôle.
- Un barème faux se corrige, mais la correction est écrite dans le [journal](../CHANGELOG.md).

### Quand un test échoue

1. Le reproduire seul, avec la commande affichée.
2. Trouver la cause avant de changer quoi que ce soit.
3. Corriger, et ajouter un test qui échouait avant la correction.
4. Relancer le test concerné, puis toute la validation.
5. Noter le résultat et les limites dans [TESTING.md](TESTING.md). Un échec garde sa trace.

### Modèles de langue

`validation/model_gate.py` lit les mesures d'un modèle et l'admet ou le refuse. Français et anglais sont jugés séparément, sur au moins 200 phrases réelles chacun : fidélité d'au moins 99 %, réponses utiles d'au moins 90 %, net progrès sur la phrase d'origine, taille, mémoire et vitesse. Une mesure absente suffit à refuser, celle d'un vrai téléphone comprise. **Les trois modèles essayés sont refusés.**

### Ce que cela ne montre pas

- Un élève simulé ne dit pas si un vrai élève comprend.
- Treize documents écrits par le projet sont plus propres que de vrais cours.
- Un émulateur n'est pas un téléphone. [L'essai réel](PHONE_TRIAL.md) reste nécessaire.

### Lancer

```bash
pip install -r validation/requirements.txt
python3 validation/run.py --corpus /tmp/corpus --report /tmp/validation.md
python3 validation/damage.py /tmp/corpus 1000
python3 validation/model_gate.py docs/experiments/metrics/*.json
```

## English

Unit tests say that a function does what its author meant. Validation asks another question: **would a learner get the right answer?** Expected answers are written before looking at what DivNova does, and the program that questions the engine does not know them.

| Level | When | Content |
|---|---|---|
| Quick | At each change of the engine | Documents, simulated learners, 1,000 damaged files, model gate. Rust and Kotlin tests are in `ci.yml` |
| Full | At each step | The above, and every journey on Android 8 and 14 emulators |
| Deep | Each Sunday, or on request | 20,000 damaged files, real courses followed by a simulated learner, 100,000 calculations redone by another program |

Everything runs on the free machines of GitHub, read-only. Nothing is published.

- **Documents**: 13 PDFs written for DivNova, with lessons, worked exercises, tables, charts, formulas, a map, a picture, a UML diagram, a scanned page and a 400-page file. Some questions use no word of the course, to tell understanding from word matching. Others ask for something absent: DivNova must say so. Only the first passage shown counts.
- **Seven simulated learners**, each played as expected, lost, and expert.
- **A failing check is always shown.** The run turns red as soon as a check that passed no longer does, or when time or memory goes over its limit. What DivNova has never known how to do is a listed gap.
- **Language models** enter only if French and English each reach 99% fidelity and 90% useful answers on 200 real sentences, within the limits of a phone, and only with a measurement on a real phone. **The three models tried so far are refused.**
- **Limits**: a simulated learner does not prove that a person understands, thirteen clean documents are not real courses, and an emulator is not a phone.
