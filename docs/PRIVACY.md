# Vie privée et sécurité

- **Aucune permission Android n'est déclarée, pas même Internet.** L'application ne peut donc rien envoyer.
- **Aucune IA distante**, ni aujourd'hui ni plus tard : [règle permanente](LOCAL_AI.md), vérifiée à chaque envoi.
- Ni compte, ni statistiques d'usage, ni publicité.
- Un cours importé est copié dans le stockage privé de l'application. Le supprimer efface la copie, pas l'original.
- Les sauvegardes automatiques vers le cloud sont désactivées.
- Les réponses aux exercices et la progression qui en découle sont enregistrées sur le téléphone, jamais envoyées. Elles sont effacées avec le cours, en une seule fois ([détail](LEARNER_DATA.md)). Celles du calcul ne dépendent d'aucun cours : elles partent avec les données de l'application.
- La matière d'un cours est reconnue sur le téléphone. Elle est enregistrée avec vos corrections et effacée avec le cours.
- Un seul cours est analysé à la fois ; son analyse reste en mémoire et n'est pas écrite sur le téléphone.

## Limites

- Les cours ne sont pas chiffrés par l'application. Ils dépendent du chiffrement et du verrouillage du téléphone.
- Un téléphone déverrouillé, débridé ou compromis donne accès aux fichiers.
- Un PDF fabriqué pour nuire est refusé avant d'épuiser la mémoire, avec des [limites mesurées](PDF_LIMITS.md). Un défaut encore inconnu de la bibliothèque PDF reste possible.
- L'affichage des pages utilise le lecteur PDF d'Android, dont la sécurité dépend des mises à jour du téléphone.
