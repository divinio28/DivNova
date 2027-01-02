# Feuille de route

✅ terminé et testé · 🟡 en développement · 🧪 implémenté, tests incomplets · 🔬 expérimental · ⬜ planifié

| Phase | État | Détail |
|---|---|---|
| 1. Fondations | ✅ | Rust, UniFFI, documentation, compilation Android, CI avec émulateurs |
| 2. Documents | 🟡 | ✅ PDF texte, TXT, pagination, colonnes, repérage des tableaux et formules · 🧪 import Android · ⬜ DOCX, OCR, contenu des images |
| 3. DivCore | 🟡 | ✅ NLP, notions, relations, recherche lexicale · 🧪 matière reconnue et corrigeable, objectif de 90 % [pas encore atteint](benchmarks/SUBJECT_RECOGNITION.md) · ⬜ recherche sémantique (exige un modèle) |
| 4. Compréhension | 🟡 | ✅ résumés, fiches, passages pour une question, leçons progressives · 🔬 petit modèle de reformulation, hors de l'application · 🔬 [corpus pédagogique vérifié](research/EDUCATIONAL_DATA.md), modèle adapté pas encore entraîné |
| 5. Salle de classe | 🟡 | 🧪 Comprendre, Pratiquer, lecteur avec surlignage · ⬜ Observer, tableau interactif |
| 6. Images, graphiques et diagrammes | 🟡 | **Prochaine priorité** : comprendre images, graphiques, courbes, tableaux, cartes et schémas des PDF, avec des exercices interactifs selon la matière · 🧪 diagrammes de classes UML : trois exercices avec correction visuelle, séances adaptées, niveaux et courtes leçons, deux langues · ⬜ autres diagrammes UML, graphiques, images des PDF ([étude](research/VISUAL_ARCHITECTURE.md)) |
| 7. Mathématiques | 🔬 | 🔬 [calcul exact](CALCULATION.md) : fractions, priorités, pourcentages, unités, équations du premier degré, problèmes · 🔬 [lecture des fractions](benchmarks/MATH_READING.md), non terminée · ⬜ [vrais exercices tirés du cours](research/EXERCISE_FORMATS.md) : étapes, tableaux, graphiques, géométrie, devoirs |
| 8. Exercices et progression | 🟡 | ✅ QCM, vrai/faux, textes à compléter, associations, retour sur les erreurs · 🔬 [progression adaptative](PROGRESSION.md), en attente d'un essai sur téléphone · 🧪 [identité stable des notions](LEARNER_DATA.md) · 🔬 [chronologie](CHRONOLOGY.md) · ⬜ évaluations, fiches |
| 9. Optimisation et sécurité | 🟡 | 🧪 [validation continue](VALIDATION.md) : documents et élèves simulés à réponses connues · ✅ fichiers abîmés ou [piégés](PDF_LIMITS.md), import annulable, temps d'analyse sur ordinateur, audit Rust · ⬜ mesures sur téléphone |
| 9 bis. Tous les téléphones | ⬜ | [Étude](research/DEVICE_TIERS.md) : moteurs sans IA pour tous, modèle local seulement s'il tient et s'il est validé. [IA locale, ou pas d'IA](LOCAL_AI.md) |
| 10. Publication | ⬜ | Signature et APK, sur autorisation uniquement |

## Français et anglais

Exigence permanente : chaque fonction, chaque test et chaque modèle vaut dans les deux langues, et les résultats sont donnés **séparément**.

| Langue | État |
|---|---|
| De l'interface | ✅ français ou anglais, au choix dans les réglages |
| Du document | 🧪 reconnue automatiquement ; un cours anglais s'analyse avec une interface en français, et l'inverse |
| De la réponse pédagogique | ⬜ aujourd'hui, DivCore cite le cours, donc répond dans sa langue. Expliquer un cours anglais en français demande une traduction : il faudra un modèle plus capable, et montrer la phrase d'origine à côté |

| Domaine | Français | Anglais |
|---|---|---|
| Définitions, exercices et leçons tirés du texte | ✅ | ✅ |
| Matière du cours | 🧪 | 🧪 |
| Progression pédagogique | 🔬 | 🔬 |
| Calcul exact | 🔬 | 🔬 |
| Chronologie | 🔬 | 🔬 |
| Exercices sur les diagrammes de classes | 🧪 | 🧪 |
| Dataset et benchmark de reformulation | 🔬 v1 et v2 | 🔬 v2 |
| Réponse quand le cours ne contient pas l'information | ✅ mots absents signalés | ✅ mots absents signalés |
| Documentation | ✅ | 🟡 README et guide de contribution |

**Plan multidisciplinaire en 13 étapes, avec critères d'acceptation : [audit par matière](research/AUDIT_SUBJECTS.md).** Ordre validé : reconnaissance de la matière, progression, calcul et chronologie (étapes faites, à l'état expérimental), puis images, graphiques, tableaux, cartes et schémas des PDF. Aucune matière n'est encore déclarée prise en charge.
