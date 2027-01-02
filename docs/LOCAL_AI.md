# Intelligence artificielle : locale, ou pas d'IA

[English](#english)

**Règle permanente, décidée par le mainteneur le 2 janvier 2027. Elle vaut pour toutes les fonctions, tous les moteurs et toutes les versions.**

> DivNova est un professeur numérique personnel, autonome, gratuit à utiliser et capable de fonctionner hors ligne.

1. Tout modèle est un fichier qu'on peut télécharger et exécuter **sur le téléphone**.
2. L'inférence fonctionne sans connexion.
3. Aucun appel à une API d'IA distante.
4. Aucun abonnement, aucun paiement à la requête, aucun service d'inférence payant.
5. Aucun document ni aucune réponse d'un élève n'est envoyé à un serveur.
6. La licence de chaque modèle est vérifiée à la source et permet l'usage et la distribution prévus.
7. L'entraînement peut utiliser le quota gratuit de Kaggle. L'exécution est toujours locale.
8. Plusieurs tailles et plusieurs compressions de modèles sont prévues pour les téléphones modestes.
9. Modèle incompatible : les moteurs Rust travaillent seuls. **Il n'existe pas de repli vers un service distant.**
10. Toute nouvelle dépendance d'IA passe l'audit ci-dessous avant d'entrer dans le dépôt.

## Comment elle est vérifiée

| Contrôle | Où |
|---|---|
| Permission réseau, bibliothèque réseau, appel réseau, adresse d'un service d'IA dans le code ou les dépendances | `scripts/check-local-only.py`, à chaque envoi. Il vérifie aussi qu'il sait attraper 7 infractions fabriquées |
| Paquets Rust réellement livrés, pour les trois processeurs Android | Même script, avec `cargo tree` |
| Permissions de l'application assemblée, bibliothèques comprises | Même script, après la compilation |
| Application installée : Android lui refuse Internet | `LocalOnlyTest`, sur Android 8 et 14 |
| Le choix d'un modèle ne connaît que deux réponses : un modèle local, ou les moteurs | Type `Choice` du prototype `model-policy` |

Ces contrôles reconnaissent des noms connus. Ils ne remplacent pas l'audit d'une dépendance nouvelle. La vraie barrière est Android : sans la permission Internet, l'application ne peut pas ouvrir de connexion.

## Audit d'une dépendance d'IA

À remplir avant tout ajout : origine et version fixée · licence du code **et** des poids, lue à la source · restrictions d'usage ou de chiffre d'affaires · communications (téléchargement automatique, statistiques, mise à jour) et option de compilation qui les retire · services Google Play exigés ou non · coût caché · taille ajoutée · fonctionnement en mode avion.

| Dépendance | Licence | Communications | Décision |
|---|---|---|---|
| `llama.cpp` b12939 | MIT | Sait télécharger un modèle et ouvrir un serveur local. À exclure de la compilation : serveur, outils, `LLAMA_OPENSSL` | Candidate. Utilisée par l'outil de mesure, **pas par DivNova** |
| LiteRT-LM | Apache 2.0, à confirmer pour chaque composant | À auditer | Candidate, pas encore auditée |
| Gemma 4 E2B | Apache 2.0 | Un fichier, aucune | Candidat |
| Qwen3.5 0,8B et 2B | Apache 2.0 | Un fichier, aucune | Candidats |
| Gemini Nano par AICore, ML Kit GenAI | Conditions de Google | Services Google Play, modèle géré à distance, peu de téléphones | **Refusé** |
| LFM2 | Licence propre, seuil de chiffre d'affaires | Un fichier | **Écarté** |

L'outil [`tools/phone-bench`](../tools/phone-bench) a la permission Internet, pour télécharger les modèles à mesurer. C'est une autre application, réservée aux essais, jamais livrée avec DivNova. Les réponses y sont calculées sur le téléphone.

## English

**Permanent rule, set by the maintainer on 2 January 2027, for every feature, engine and version.**

Every model is a file that can be downloaded and run **on the phone**. Inference works offline. No remote AI API, no subscription, no pay-per-request, no document or answer sent to a server. Licences are checked at the source. Training may use the free Kaggle quota; running is always local. Several sizes and compressions are planned for modest phones. When a model does not fit, the Rust engines work alone: **there is no fallback to a remote service**. Every new AI dependency is audited first: origin, licence of code and weights, network traffic, Google Play services, hidden cost, size, behaviour in flight mode.

It is checked on every push by `scripts/check-local-only.py` (permissions, libraries, calls, addresses, Rust packages really shipped, merged manifest), which also proves it catches 7 made-up violations, and by `LocalOnlyTest` on the installed app. These look for known names and do not replace an audit. The real barrier is Android: without the Internet permission, the app cannot open a connection.

`tools/phone-bench` does have that permission, to fetch the models it measures. It is a separate test app, never shipped with DivNova.
