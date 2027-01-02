# Référence avant entraînement · Baseline before any training

2 janvier 2027. Trois modèles ouverts, compressés en 4 bits, sur les mêmes 400 questions. Rien n'a été entraîné. [Exécution](https://github.com/divinio28/DivNova/actions/runs/53224161252), `llama.cpp` b12939, processeur de GitHub.

## Cours → exercice avec corrigé, et explication

20 cours courts, 40 réponses par modèle, lues **sans connaître le modèle**. Pertinence, exactitude et clarté notées de 0 à 2.

| | Qwen3.5-0,8B | Qwen3.5-2B | Gemma 4 E2B |
|---|---:|---:|---:|
| Fichier | 0,53 Go | 1,28 Go | 3,11 Go |
| Note moyenne sur 6 | 1,8 | 3,8 | **5,4** |
| **Réponses avec une erreur grave, sur 40** | 27 | 16 | **0** |
| dont explications, sur 20 | 18 | 8 | 0 |
| Explications justes en français, sur 10 | 0 | 1 | 9 |
| Exercices justes en français, sur 10 | 2 | 5 | 9 |

Exemples d'erreurs graves : doubler la vitesse « double » l'énergie cinétique (0,8B) ; un bénéfice de 85 000 € au lieu de 75 000 € ; « l'autruche n'est pas un oiseau ».

## Ce qu'un calcul peut juger, sur 20

| | Qwen3.5-0,8B | Qwen3.5-2B | Gemma 4 E2B |
|---|---:|---:|---:|
| Calculs du moteur, français | 15 | 16 | 12 |
| Calculs du moteur, anglais | 14 | 15 | 15 |
| Compétences jamais montrées, français | 12 | 14 | 8 |
| Problèmes MGSM, français | 11 | 13 | 9 |
| Problèmes GSM8K, anglais | 9 | 12 | 16 |
| Problèmes SVAMP, anglais | 14 | 16 | 17 |
| Écrire une situation pour des calculs donnés | 0 | 2 | 8 |

Aucun modèle ne remplace le moteur de calcul. Gemma calcule même moins bien en français que les deux autres.

## Limites

- Lecture faite pour ce projet, **pas par un enseignant**, par un seul lecteur. Le style de Gemma est reconnaissable : l'aveugle n'est pas parfait.
- 20 cours, c'est peu. Les réponses sont coupées à 450 jetons.
- La programmation n'est pas comptée : la question ne donnait pas le nom de fonction attendu. Corrigé pour la suite.
- Après coup, le vérificateur reliait deux égalités séparées par une virgule ; toutes les réponses ont été renotées, une seule note a changé.
- Vitesse et mémoire d'un serveur, pas d'un téléphone.

Preuves : [notes](scores.json), [clé](key.json), [réponses](course_answers.jsonl), [comptes](marks.json).

## English

Three open models in 4-bit form, same 400 questions, nothing trained. On 20 short courses, 40 answers each read without knowing the model: average 1.8, 3.8 and **5.4** out of 6, and 27, 16 and **0 answers with a serious mistake** for Qwen3.5-0.8B, Qwen3.5-2B and Gemma 4 E2B. Gemma is the only one whose explanations can be considered, but its file is 3.11 GB and it calculates less well in French: the calculation engine stays in charge. One reader, not a teacher; only 20 courses; server figures, not a phone; programming left out because the question was badly put.
