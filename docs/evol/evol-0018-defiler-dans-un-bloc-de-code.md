# evol-0018 : défiler dans un long bloc de code

**Date :** 2027-01-01
**Concerne :** le bloc-notes, un bloc de code dans la note : F-91, nouvelle. Remplace RG-344, RG-433 et RG-434.
**Statut :** fait (0.39.0), essayé sous Windows le 2027-01-01.

## Pourquoi

Un long bloc ne montre que ses 20 premières lignes. Pour lire la suite, il faut tout afficher, et le reste de la note part très loin.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-91** | Défiler dans un long bloc de code, et choisir sa hauteur |
| **RG-669** | Un bloc plus long que sa hauteur défile sur place, avec sa propre barre. Son en-tête et sa dernière rangée restent en place. Remplace RG-344 |
| **RG-670** | Sur un bloc, la molette fait défiler le bloc. Arrivée à son début ou à sa fin, elle fait défiler la note. Un défilement commencé dans la note y reste, même si un bloc passe sous la souris, jusqu'à une courte pause |
| **RG-671** | La dernière rangée a une liste déroulante, « Lignes visibles » : 3, 5, 10, 20, 30, 50 ou 100. Elle montre au départ la valeur du réglage (RG-434). À côté, « Tout afficher » montre tout le bloc, puis devient « Réduire » |
| **RG-672** | La hauteur se compte en lignes à l'écran : une ligne trop longue, coupée en deux, en prend deux. La taille et la place du bloc ne changent donc à aucun moment du défilement, à la molette comme à la barre |
| **RG-673** | La hauteur choisie est gardée avec la note, à côté du langage et de la tabulation du bloc, comme la case de RG-676. « Tout afficher » n'est pas gardé : à la réouverture, le bloc reprend sa hauteur. Un fichier Markdown ouvert depuis le disque n'est jamais modifié par ces choix |
| **RG-674** | Le curseur, la sélection et la recherche font défiler le bloc au lieu de l'ouvrir. Remplace RG-433. Sélectionner au-delà du bord fait défiler le bloc |
| **RG-675** | « Copier », « Formater » et « Agrandir » portent toujours sur tout le bloc. Le bloc agrandi et le code source d'une note ne changent pas |
| **RG-676** | Une case, « Réduire en écrivant ailleurs », est à côté. Chaque bloc a la sienne : un petit bloc peut rester ouvert pendant qu'un grand se réduit. Cochée, le bloc affiché en entier se réduit dès que je commence à écrire hors de lui, et ce que j'écris reste à la même hauteur. Elle est décochée au départ |
| **RG-434** | Le réglage « Lignes affichées d'un bloc de code » a les mêmes nombres : 3, 5, 10, 20, 30, 50 ou 100. « Toutes » n'existe plus. Un ancien réglage « Toutes » devient 100 |

## Livraisons

1. **Le visuel :** le bloc défile, avec sa barre, la molette et sa dernière rangée (RG-669 à RG-672, RG-676). À essayer avant la suite.
2. **Le reste :** la hauteur gardée avec la note, la sélection au-delà du bord, les cas particuliers et les tests.

## Critères d'acceptation

- [x] La molette montre la dernière ligne d'un long bloc sans déplacer la note, puis la note reprend (RG-669, RG-670).
- [x] Traverser une note d'un seul geste ne s'arrête pas sur un bloc (RG-670).
- [x] Changer le nombre change la hauteur de ce seul bloc, et la note rouverte la garde (RG-671, RG-673).
- [x] La taille du bloc ne change pas pendant le défilement, même avec des lignes coupées (RG-672).
- [x] `↓`, une recherche et une sélection à la souris atteignent une ligne cachée sans ouvrir le bloc (RG-674).
- [x] La case cochée, écrire hors d'un bloc affiché en entier le réduit. Écrire dedans ne le réduit pas (RG-676).
- [x] « Copier » prend tout le bloc, lignes cachées comprises (RG-675).
- [x] Un bloc de 150 000 lignes défile sans relire tout le bloc à chaque image.
- [x] Une note qui commence par un long bloc défilé ne fige pas l'appli.
- [x] À la main : une vraie note, avec plusieurs longs blocs.

## Conséquences

- La note garde une information de plus par bloc dont la hauteur a été changée. Une version plus ancienne de l'appli la lirait comme une partie du nom du langage.
- C'est un changement important de l'éditeur : aujourd'hui, une note n'a qu'un seul défilement.
- Aucune nouvelle dépendance.
