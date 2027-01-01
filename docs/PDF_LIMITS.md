# Limites de lecture d'un PDF · Limits when reading a PDF

[Français](#français) · [English](#english)

## Français

Un PDF compressé peut demander des gigaoctets à partir de quelques kilooctets. Un manque de mémoire ferme l'application sans erreur à rattraper. Tout est donc mesuré **avant** que la bibliothèque PDF ne le décompresse, dans le moteur Rust (`rust/document-parser/src/guard.rs`).

1. **Avant d'ouvrir** : les tables du fichier, décompressées dans un espace borné.
2. **Pendant l'ouverture** : chaque objet est compté. Les images, les profils de couleur et les fichiers joints, jamais lus, ne sont pas décompressés.
3. **Après** : les conteneurs d'objets sont ouverts un par un.
4. **Avant chaque page** : instructions, dessins imbriqués et polices. Une page trop lourde est signalée, les autres sont lues. Si rien n'a pu être lu, le document est refusé.

Les caractères d'une page deviennent aussitôt des lignes : une seule page de caractères est en mémoire à la fois.

### Limites

Elles sont comparées au plus grand besoin rencontré dans 3 232 PDF, surtout des cours pris dans des dépôts publics.

| Limite | Valeur | Plus grand cas réel |
|---|---:|---:|
| Fichier | 64 Mo | 54 Mo |
| Pages | 2 000 | 1 283 |
| Objets | 400 000 | 83 519 |
| Valeurs dans ces objets | 2 500 000 | 684 844 |
| Conteneurs d'objets, décompressés | 64 Mo | 6,8 Mo compressés |
| Instructions d'un flux, décompressées | 16 Mo | 11,1 Mo |
| Mémoire des instructions d'une page, estimée | 384 Mo | sous la limite |
| Police, décompressée | 16 Mo | 8,4 Mo |
| Dessins les uns dans les autres | 16 | non mesuré |
| Caractères d'une page | 50 000 | 20 754 octets de texte |
| Texte du document | 6 Mo | 4,0 Mo |
| Lecture et analyse | 180 s | 27 s sur serveur |

### Résultats

Mesures du 1er janvier 2027, sur un serveur Linux à deux cœurs, **pas sur un téléphone**.

| Fichier | Avant | Maintenant |
|---|---|---|
| Piégé, 47 Ko | 2 259 Mo de mémoire | **refusé**, 48 Mo au plus |
| Piégé, 237 Ko | programme tué par le système | **refusé**, 47 Mo au plus |
| Code électrique de 1 017 pages | 702 Mo | 222 Mo |
| Livre de 386 pages | 144 Mo | 74 Mo |
| Cours de 232 pages | 45 Mo | 33 Mo |

- **3 232 vrais PDF relus avant et après** : 3 224 donnent exactement le même résultat, aucun n'est refusé. Dans les 8 autres, 19 pages changent. Presque toutes étaient perdues ou incomplètes parce que la bibliothèque lisait une image comme des instructions : 15 ont plus de texte, 3 ne sont plus signalées illisibles, une perd un octet.
- **17 tests de fichiers hostiles**, mémoire réellement comptée : décompression simple et double, dessins qui se dessinent eux-mêmes ou s'appellent en cascade, police de quatre milliards de lettres, tables sans fin, objets répétés, liens en rond, conteneur piégé dans un fichier chiffré.
- L'estimation de la mémoire d'une page est elle-même vérifiée sur onze sortes d'instructions.

### Sur Android

Les deux fichiers piégés sont refusés sur émulateurs Android 8 et 14, en français et en anglais, et l'application reste utilisable ([détail](TESTING.md)).

### Annulation

L'import se coupe avec **Annuler**. Le moteur s'arrête à son prochain contrôle : entre deux pages, ou entre deux étapes de l'analyse. Sur un texte de plusieurs mégaoctets, cela peut prendre quelques secondes.

### Ce qui n'est pas couvert

- Aucune mesure sur un vrai téléphone.
- L'image d'une page est dessinée par le lecteur d'Android, qui a ses propres limites.
- Un défaut encore inconnu de la bibliothèque PDF reste possible. Seul un processus séparé protégerait de tout ; il n'existe pas.

## English

A compressed PDF can ask for gigabytes from a few kilobytes. Running out of memory closes the application without any error to catch. So everything is measured **before** the PDF library decompresses it, inside the Rust engine (`rust/document-parser/src/guard.rs`).

1. **Before opening**: the tables of the file, decompressed in a bounded space.
2. **While opening**: each object is counted. Pictures, colour profiles and attached files, never read, are not decompressed.
3. **After**: object containers are opened one by one.
4. **Before each page**: instructions, nested drawings and fonts. A page that is too heavy is reported, the others are read. If nothing could be read, the document is refused.

The characters of a page become lines at once: only one page of characters is in memory at a time.

### Limits

They are compared with the largest need met in 3,232 PDFs, mostly courses taken from public repositories.

| Limit | Value | Largest real case |
|---|---:|---:|
| File | 64 MB | 54 MB |
| Pages | 2,000 | 1,283 |
| Objects | 400,000 | 83,519 |
| Values inside these objects | 2,500,000 | 684,844 |
| Object containers, decompressed | 64 MB | 6.8 MB compressed |
| Instructions of one stream, decompressed | 16 MB | 11.1 MB |
| Memory for the instructions of a page, estimated | 384 MB | below the limit |
| Font, decompressed | 16 MB | 8.4 MB |
| Drawings inside one another | 16 | not measured |
| Characters of a page | 50,000 | 20,754 bytes of text |
| Text of the document | 6 MB | 4.0 MB |
| Reading and analysis | 180 s | 27 s on a server |

### Results

Measured on 1 January 2027 on a two-core Linux server, **not on a phone**.

| File | Before | Now |
|---|---|---|
| Trap, 47 KB | 2,259 MB of memory | **refused**, 48 MB at most |
| Trap, 237 KB | program killed by the system | **refused**, 47 MB at most |
| Electrical code, 1,017 pages | 702 MB | 222 MB |
| Book of 386 pages | 144 MB | 74 MB |
| Course of 232 pages | 45 MB | 33 MB |

- **3,232 real PDFs read before and after**: 3,224 give exactly the same result, none is refused. In the other 8, 19 pages change. Nearly all were lost or incomplete because the library read a picture as if it were instructions: 15 have more text, 3 are no longer reported unreadable, one loses a byte.
- **17 tests with hostile files**, counting the memory really taken: single and double compression, drawings that draw themselves or call one another in cascade, a font with four billion letters, endless tables, repeated objects, circular links, a trapped container in an encrypted file.
- The memory estimate of a page is itself checked on eleven kinds of instructions.

### On Android

Both trap files are refused on Android 8 and 14 emulators, in French and in English, and the application stays usable ([details, in French](TESTING.md)).

### Cancelling

An import can be stopped with **Cancel**. The engine stops at its next check: between two pages, or between two steps of the analysis. On a text of several megabytes, this can take a few seconds.

### What is not covered

- Nothing was measured on a real phone.
- The picture of a page is drawn by the Android reader, which has its own limits.
- A defect of the PDF library that nobody knows yet remains possible. Only a separate process would protect from everything; there is none.
