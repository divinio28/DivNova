# DivNova sur tous les téléphones : étude et proposition

[English](#english) · 2 janvier 2027 · **Proposition. Rien n'est relié à l'application.** Règle de départ : [IA locale, ou pas d'IA](../LOCAL_AI.md).

Chaque chiffre est marqué : **mesuré** (par nous ou par la source citée), **calculé** (ordre de grandeur) ou **à mesurer**. Aucune mesure n'existe encore sur un téléphone avec DivNova et un modèle.

## Conclusion

1. **Le socle sans IA est le produit de base**, pour tous, et pas un mode dégradé.
2. Un modèle est un supplément, chargé seulement s'il tient **maintenant** dans la mémoire réellement libre.
3. Aujourd'hui, seul Gemma 4 E2B enseigne sans erreur grave dans nos essais, et il demande sans doute 8 Go physiques ou plus. Les modèles qui tiennent sur 3 à 6 Go se trompent trop souvent. **La compression ne règle pas ce problème ; l'entraînement sur des tâches étroites pourrait le réduire.**
4. Aucun modèle n'est validé : la décision correcte aujourd'hui, sur tout téléphone, est « moteurs seuls ».

## La mémoire : ce qui compte vraiment

| Nom | Ce que c'est | Compte pour un modèle ? |
|---|---|---|
| RAM annoncée | Chiffre commercial, parfois extension comprise | Non |
| `MemTotal` | RAM physique vue par Android, moins ce que le matériel réserve | Plafond |
| Extension virtuelle | Fichier sur le stockage, bien plus lent que la RAM | **Jamais** |
| `MemAvailable` | Ce qui est libre à cet instant | **Oui** |

- Android 17 limite la mémoire de chaque application visible : 2 Go sur un téléphone de 4 Go, 4 Go sur 6, 5 Go sur 8, et nettement moins en arrière-plan ([Android](https://source.android.com/docs/core/perf/memory-limiter)). L'application ne peut pas lire sa limite. Un arrêt forcé se reconnaît après coup dans `ApplicationExitInfo` ([Android](https://android-developers.googleblog.com/2026/08/app-broader-memory-limits.html)).
- Le fichier d'un modèle peut être lu directement depuis le stockage. Android peut alors reprendre ces pages sans tuer l'application, mais il faut les relire : la génération devient très lente. « Il ne plante pas » ne veut pas dire « il fonctionne ».

## Catégories de téléphones

| RAM **physique** | Android et processeur courants | Limites | Proposition |
|---|---|---|---|
| **2 Go** | Android Go jusqu'à la version 15, souvent 32 bits | Android et un PDF occupent presque tout | **Moteurs seuls.** Alléger : un cours ouvert, images de page réduites |
| **3 à 4 Go** | Android Go fréquent, processeurs d'entrée de gamme | Environ 1 à 2 Go libres **à mesurer**. Seul un modèle de 0,5 Go environ tient | Moteurs seuls **par défaut**. Plus tard, un petit modèle spécialisé, s'il réussit l'évaluation |
| **6 à 8 Go** | Redmi Note 11 et nombreux milieux de gamme | 2 Go tient sur 6 Go si peu d'applications sont ouvertes. Gemma est au bord sur 8 Go | Modèle moyen si validé ; Gemma à essayer sur 8 Go physiques |
| **12 Go et plus** | Milieu et haut de gamme | Chaleur et batterie plutôt que mémoire | Gemma, contexte plus long |

Ces téléphones modestes sont le cœur du public visé : en 2025, 59 % des smartphones d'Afrique avaient moins de 4 Go ([Omdia](https://omdia.tech.informa.com/-/media/tech/omdia/marketing/commissioned-research/pdfs/ai-roadmap-for-smartphone-vendors-in-africas-emerging-markets.pdf)).

**Votre Redmi Note 11.** La version internationale a été vendue avec 4 ou 6 Go ; « 8 Go » comprend donc très probablement une extension, par exemple 6 + 2. À confirmer par l'[outil de mesure](../../tools/phone-bench). Il est à traiter comme un téléphone de 6 Go au plus.

## Modèles candidats

Évaluation : [référence du 2 janvier 2027](../reports/models/2027-01-02-baseline/README.md), 40 réponses lues à l'aveugle par modèle, en 4 bits. Un seul lecteur, pas un enseignant : c'est un tri, pas une validation.

| Modèle (Apache 2.0) | Fichier 4 bits | Mémoire de pointe | Erreurs graves sur 40 | Avis |
|---|---:|---:|---:|---|
| Qwen3.5-0,8B | 0,53 Go | 0,8 Go, calculé | **27** | Tient presque partout, n'enseigne pas. À spécialiser |
| Qwen3.5-2B | 1,28 Go | 1,6 Go, calculé | **16** | Deuxième choix, après entraînement |
| Gemma 4 E2B | 3,11 Go | 3,4 Go au pire, calculé | **0** | Le seul crédible aujourd'hui |
| Gemma 4 E2B, format LiteRT | 2,58 Go | **1,73 Go, mesuré** par l'[éditeur](https://huggingface.co/litert-community/gemma-4-E2B-it-litert-lm) sur un Galaxy S26 Ultra, contexte 2 048 | Pas évalué dans ce format | **Piste la plus prometteuse pour 6 et 8 Go** |

À examiner ensuite : Qwen3-0,6B et SmolLM3-3B. Écarté : LFM2, à cause de sa [licence](../LOCAL_AI.md).

**Niveaux de compression**, tailles publiées en Go :

| | 2 bits | 3 bits | 4 bits | 6 bits | 8 bits |
|---|---:|---:|---:|---:|---:|
| Qwen3.5-2B | 0,94 | 1,11 | **1,28** | 1,57 | 2,01 |
| Gemma 4 E2B | 2,40 | 2,54 | **3,11** | 4,50 | 5,05 |

Passer Gemma de 4 à 2 bits ne gagne que 0,7 Go. Chaque compression est un autre modèle : elle repasse **toute** l'évaluation, en français et en anglais.

**Vitesse.** Sur un Snapdragon 680, la puce du Redmi Note 11, un modèle de 0,49 Go écrit 14,8 jetons par seconde et en lit 25 ([mesure publiée](https://huggingface.co/datasets/neykosa/phone-llamacpp-bench), Galaxy A05s, 4 Go). En proportion de la taille, **calculé** : environ 6 jetons par seconde pour Qwen 2B, 4 pour Gemma. Un exercice avec corrigé prendrait donc **deux à trois minutes**. Il faut le préparer pendant que l'élève lit, et pouvoir l'arrêter.

## Architecture proposée

```
Écran → moteurs Rust ─────────────────────────→ réponse vérifiée
             │ texte à proposer (facultatif)        ↑
             ↓                                      │ refus = réponse du moteur
   model-policy : tient-il maintenant ? → processus du modèle → contrôle
```

- **Un processus séparé.** S'il est tué, l'élève garde son cours et sa réponse. Sans permission Internet, pas de serveur local : la bibliothèque est appelée directement, le dialogue passe par Android (Binder).
- **Choisir.** RAM physique, mémoire libre, processeur 64 bits, mode Android Go, puis chaleur et batterie. Le meilleur modèle validé qui tient en laissant une réserve ; sinon un contexte plus court ; sinon un modèle plus petit ; sinon les moteurs.
- **Contexte limité** : 1 024 à 4 096 jetons. Le modèle reçoit le passage utile, jamais tout le PDF.
- **Décharger** dès que la mémoire manque, que le téléphone chauffe, que la batterie passe sous 10 %, quand DivNova quitte l'écran ou après quelques minutes sans usage.
- **Après un arrêt forcé**, un modèle plus petit la fois suivante ; après deux, moteurs seuls jusqu'à ce que l'élève réessaie.
- **Le modèle propose, le moteur décide.** Un calcul vient toujours du moteur exact.
- **Installer un modèle** : DivNova n'a pas Internet. Le fichier est téléchargé par le navigateur ou **copié d'un autre téléphone** (carte SD, Bluetooth, partage proche), puis importé. Son empreinte est vérifiée. Une seule connexion suffit pour une classe entière.

### Ce qui fonctionne sans aucun modèle

Lecture des cours, notions et relations, recherche, leçons par étapes, exercices du document avec corrigé, calcul vérifié et variantes, chronologie, UML, progression. C'est l'application actuelle : **aucune fonction n'est retirée**.

Manquent sans modèle : explications reformulées, exemples nouveaux, exercices ouverts rédigés.

## Prototype

Deux morceaux, séparés de l'application :

1. [`tools/phone-bench`](../../tools/phone-bench) mesure sur un vrai téléphone : mémoire, vitesse, démarrage, chaleur, batterie, arrêt forcé, seul puis avec DivNova ouverte.
2. [`rust/model-policy`](../../rust/model-policy) prend la décision. 5 tests : rien n'est chargé sans validation, l'extension virtuelle ne change **jamais** la décision, la réserve est toujours laissée.

Ce qu'il déciderait **si tous les modèles étaient validés**, avec les mémoires calculées ci-dessus majorées d'un tiers, selon la part de RAM libre (hypothèse) :

| `MemTotal` | 25 % libre | 40 % | 50 % | 65 % |
|---:|---|---|---|---|
| 1 900 Mo | moteurs | moteurs | moteurs | moteurs |
| 2 800 Mo | moteurs | moteurs | moteurs | Qwen 0,8B |
| 3 700 Mo | moteurs | moteurs | Qwen 0,8B | Qwen 0,8B |
| 5 600 Mo | moteurs | Qwen 0,8B | Qwen 2B | Qwen 2B |
| 7 500 Mo | moteurs | Qwen 2B | Qwen 2B | Gemma, 3 bits |
| 11 300 Mo | Qwen 0,8B | Qwen 2B | Gemma, 3 bits | Gemma, 4 bits |
| 15 200 Mo | Qwen 0,8B | Gemma, 3 bits | Gemma, 4 bits | Gemma, 4 bits |

Refaire le tableau : `cargo run -p model-policy --example matrix`.

## Matrice de tests

| Appareil | Sans modèle | Avec modèle | Moyen gratuit |
|---|---|---|---|
| Émulateur 2 Go, Android 8 | Parcours complets, mémoire de pointe, démarrage | Doit refuser | GitHub Actions |
| Émulateur 3 Go, Android 14 | Idem | Doit refuser | GitHub Actions |
| Émulateur 4 puis 6 Go | Idem | Chargement, arrêt forcé, retour aux moteurs | GitHub Actions |
| Redmi Note 11 | Parcours, un PDF de 100 pages | 2 modèles, seuls puis avec DivNova | Mainteneur |
| Téléphone réel de 2 à 3 Go | Parcours, un PDF de 100 pages | Doit refuser | **À trouver** : proche, école |
| Téléphone réel de 8, puis 12 Go | Parcours | Gemma | **À trouver** |

| Mesure | Comment | Seuil proposé |
|---|---|---|
| RAM maximale, sans modèle | `VmHWM`, PDF de 100 pages ouvert | 300 Mo sur 2 Go |
| RAM maximale, modèle | `RssAnon`, `VmSwap`, pages du fichier | Moitié de la RAM physique |
| Démarrage de DivNova | Mesure d'Android, à froid | 3 s |
| Génération | Premier mot, jetons par seconde | 20 s, puis 5 par seconde |
| Énergie | Compteur de charge, débranché, 15 min | 5 % de batterie |
| Température | Batterie et état thermique, 15 min | 42 °C, jamais « sévère » |
| Stabilité | 50 chargements et déchargements, 20 ouvertures | 0 arrêt de DivNova |
| Hors ligne | Mode avion, tous les parcours | 100 % |

Les seuils sont des propositions, à fixer **avant** les mesures. Un émulateur ne mesure ni vitesse, ni chaleur, ni énergie, et ne remplace pas un vrai téléphone.

## Étapes proposées

1. Mesurer le Redmi Note 11. Sans ces chiffres, la suite reste un calcul.
2. Mesurer et alléger le socle sur émulateur de 2 Go. Utile à tous, sans aucun modèle.
3. Auditer et évaluer Gemma au format LiteRT, face à `llama.cpp`.
4. Spécialiser un petit modèle sur une ou deux tâches étroites, et l'évaluer.
5. Relier `model-policy` et le processus séparé, **derrière** la validation pédagogique.

**Décisions du mainteneur** : ordre des étapes ; import du modèle par fichier, pour garder l'application sans Internet ; seuils ci-dessus.

## English

Study and proposal; nothing is wired into the app. **The engines without AI are the base product for everyone.** A model is an extra, loaded only if it fits in the memory that is really free now. The virtual extension is never counted.

| **Physical** RAM | Proposal |
|---|---|
| 2 GB | Engines only |
| 3 to 4 GB | Engines only by default; later perhaps a small specialised model, if it passes the evaluation |
| 6 to 8 GB | Medium model if approved; Gemma to be tried on 8 GB |
| 12 GB and more | Gemma 4 E2B, longer context |

Only Gemma 4 E2B made no serious mistake in our 40 blind-read answers (Qwen3.5-2B: 16, 0.8B: 27). Its LiteRT form was measured at 1.73 GB by its publisher on a flagship phone, against 3.4 GB at worst (computed) with our current format, so it is the best lead for 6 and 8 GB phones. Stronger compression saves little: 0.7 GB from 4 to 2 bits. **No model is approved, so the right decision today on every phone is "engines only".**

On the Snapdragon 680 of the Redmi Note 11, an exercise with its solution would take two to three minutes (computed from a published measure). It must be prepared while the learner reads.

Design: a separate process, a decision from real free memory, heat and battery, a limited context, quick unloading, and the Rust engines as the only fallback. The model proposes, the engine decides. The app keeps no Internet permission: the model file is imported, and can be copied from another phone.

Prototype, apart from the app: a measuring tool for real phones, and a decision crate with 5 tests. Thresholds above are proposals, to be fixed before measuring. Emulators measure neither speed, heat nor energy.
