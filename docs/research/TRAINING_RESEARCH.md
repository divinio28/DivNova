# Étude : entraînement

31 décembre 2026. Les services gratuits sont comparés dans [CLOUD_INFRASTRUCTURE](CLOUD_INFRASTRUCTURE.md).

- **De zéro ou à partir d'un modèle existant ?** De zéro, seulement pour un très petit modèle de forme. Un modèle de français général demanderait des données et des calculs hors de portée ; on adaptera un modèle ouvert.
- **Mots ou morceaux de mots ?** Mots entiers avec copie : l'orthographe des termes du cours est conservée. En contrepartie, une forme verbale jamais vue ne peut pas être conjuguée.
- **Masquage** : remplacer au hasard des mots par des inconnus pendant l'entraînement oblige à les copier. C'est l'objet de l'expérience 002, comparée à un témoin sans masquage.
- **Quantification** INT8 puis INT4 : à mesurer quand un modèle méritera d'être intégré.
- **Distillation** : utile après l'adaptation d'un modèle plus grand.
