# 0045 : la tabulation et le JSON dans un bloc de code

**Date :** 2026-12-30
**Change :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (RG-334).

## Pourquoi

`Tab` écrit quatre espaces dans le code, et `Retour arrière` les enlevait un par un. Un code en deux espaces, ou en vraies tabulations, ne pouvait pas s'écrire avec `Tab`.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-441** | Chaque bloc de code a sa taille de tabulation, dans son en-tête : 1, 2, 3, 4 ou 8 espaces, ou une vraie tabulation. 4 espaces au départ. Un nouveau bloc reprend le dernier choix. Le changer ne modifie pas le code déjà écrit. `Tab` va jusqu'au prochain multiple de cette taille. Dans le retrait d'une ligne, `Retour arrière` revient au multiple précédent. `Maj` + `Tab` enlève une fois cette taille |
| **RG-442** | Un bloc JSON a un bouton « Formater » : une valeur par ligne, avec le retrait du bloc. Les textes et les nombres restent écrits comme ils l'étaient, dans le même ordre. Un JSON incorrect ne change pas : un message donne le numéro de la ligne. Une seule action pour `Ctrl` + `Z` |

## Pourquoi pas toujours `\t`

- Le YAML interdit les tabulations dans le retrait. Python refuse un mélange des deux.
- Une tabulation collée ailleurs s'affiche avec une autre largeur.
- L'avantage attendu, effacer le retrait d'un coup, est obtenu avec des espaces.

Elle reste au choix, bloc par bloc.

## Conséquences

- La taille est écrite après le langage dans le fichier `.note`, si ce n'est pas quatre espaces : ` ```java tab=2 `. Les exports ne l'écrivent pas.
- Les autres langages n'ont pas de bouton « Formater » : il faudrait un outil pour chacun.
