# 0019 : retours du premier essai du JWT

**Date :** 2026-12-28
**Remplace :** dans la fiche [02-jwt](../cadrage/02-jwt.md), la bulle d'une date non valable (RG-128), la présentation du choix « Lecture seule » ou « Modifiable » (RG-125) et le token toujours en lecture seule au-delà de 250 Ko (RG-143). Dans l'[ADR 0017](0017-modifier-un-tres-gros-texte.md), l'exclusion du token.
**Complète :** RG-73, RG-74, RG-98, RG-139 et l'[ADR 0018](0018-menu-du-clic-droit.md).

## Pourquoi

Après un collage de 1 Mo, le token restait en lecture seule, sans moyen de le modifier ni de vider la page : l'outil était bloqué. D'autres gestes courants manquaient aussi, et il fallait compter les lignes pour trouver une erreur dans un JSON.

## Décision

| N° | Règle modifiée |
|---|---|
| **RG-125** | Au-delà de 250 Ko, un texte s'ouvre en lecture seule. Un avertissement au-dessus du bloc donne sa taille, prévient que le modifier peut ralentir l'appli et estime la RAM nécessaire. Le choix se fait avec le cadenas (RG-150) |
| **RG-128** | Si la valeur d'une date connue n'est pas valable, ou est en millisecondes, une icône rouge s'affiche devant sa ligne. Le détail s'affiche au survol de la ligne |
| **RG-143** | Le choix vaut pour la page et peut être changé à tout moment, pour l'en-tête, le contenu et le token. Il est retenu avec la page, et redemandé si un autre token y est collé. En lecture seule, un texte reste lu, vérifié et copiable |

| N° | Règle ajoutée |
|---|---|
| **RG-150** | L'en-tête, le contenu et le token ont chacun un cadenas sur leur ligne de titre. Il est toujours visible, quelle que soit la taille du texte, et bascule entre lecture seule et modifiable. Il est désactivé pour un contenu qui n'est pas du JSON (RG-72) |
| **RG-151** | Les boutons d'un bloc sont des icônes. Leur nom s'affiche au survol |
| **RG-152** | Un bouton « Coller » remplace tout le texte du bloc par celui du presse-papiers, avec les mêmes contrôles que `Ctrl` + `V`. `Ctrl` + `Z` l'annule dans un champ modifiable |
| **RG-153** | « Copier » donne le texte exactement comme il est affiché, sans rien nettoyer |
| **RG-154** | Pendant une sélection à la souris, le texte défile quand le curseur dépasse le haut ou le bas du champ, plus vite s'il s'en éloigne |
| **RG-155** | L'en-tête et le contenu ont des numéros de ligne à gauche du texte, pour retrouver la ligne d'une erreur (RG-93). Une ligne coupée à l'écran n'a qu'un numéro. Ils ne sont ni sélectionnés ni copiés |

- **« Effacer la page » (RG-98)** arrive dès la livraison 1, avec un bouton toujours visible à côté des états. Il ne demande pas de confirmation. À la livraison 3, il videra aussi le fichier et les anciens tokens.
- Si `exp` ou `nbf` n'est pas valable, aucun des quatre états de RG-74 n'est affiché : l'icône rouge suffit.
- Une date non valable n'empêche pas la mise à jour du token (RG-89) : on peut ainsi vérifier qu'une API le refuse.
- En anglais, une date s'écrit `2026-12-28 12:48` (RG-73).
- **Écarté :** glisser-déposer un texte dans un champ. La bibliothèque de fenêtre n'accepte que des fichiers, il faudrait du code `unsafe` propre à Windows. Coller couvre le besoin.

## Conséquences

- Un token de 1 Mo rendu modifiable demande environ 380 Mo de RAM, contre 260 Mo pour un JSON, et une frappe y prend environ 0,15 s. C'est l'exception à RG-07 déjà acceptée par l'ADR 0017.
- **RAM mesurée sous Linux** avec un contenu de 0,8 Mo, coupé puis collé huit fois : 73 Mo vide et 338 Mo rempli, identiques à chaque tour. La mémoire est rendue et ne monte pas.
- En lecture seule, un texte ne peut toujours pas être sélectionné en partie.
