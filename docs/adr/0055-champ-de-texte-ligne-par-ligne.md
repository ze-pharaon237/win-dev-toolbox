# 0055 : un champ de texte ligne par ligne

**Date :** 2026-12-31
**Complète :** l'[evol-0013](../evol/evol-0013-champ-ligne-par-ligne.md). Remplace, dans l'[ADR 0017](0017-modifier-un-tres-gros-texte.md) et l'[ADR 0019](0019-retours-essai-jwt.md), ce qui décrit la lenteur et la RAM d'un gros texte modifiable.
**Statut :** accepté.

## Pourquoi

Le champ d'egui met tout son texte en page à chaque frappe : environ 0,15 s et plus de 200 Mo pour 1 Mo de texte. Après la suppression du texte, Windows ne montrait pas de retour sous 100 Mo.

## Décision

- Le JWT et Ansible Vault ont leur propre champ, dans `ui/components/text_field/`. Il sert aux textes modifiables comme aux textes en lecture seule. Les petits champs d'une ligne ailleurs dans l'appli restent ceux d'egui.
- La police est à chasse fixe et toutes les rangées ont la même hauteur. Le champ retient seulement où commence chaque rangée : il sait donc lesquelles se voient sans mettre le reste en page.
- Une modification ne recalcule que les rangées touchées. Une rangée très longue n'est mise en page que là où elle se voit.
- La sélection appartient au champ et se compte en octets : la retrouver ne demande pas de relire le texte.
- Les déplacements par lettre et par mot, déjà écrits pour le bloc-notes, passent dans `core/letters.rs`.
- **Écarté :** reprendre l'éditeur du bloc-notes. Ses lignes ont des hauteurs différentes, des styles et des blocs, et un outil n'utilise jamais le code d'un autre (RG-20).

## Conséquences

- Mesuré sous Linux, avec un JSON de 0,75 Mo modifiable dans le JWT : 5,6 Mo de mémoire au lieu de 224, et 4 Mo une fois le texte supprimé. Une frappe prend de 2 à 6 ms dans un JSON de 5 Mo.
- Une ligne trop longue se coupe après un espace, ou au bord du champ. egui coupait aussi après un tiret ou un signe.
- `Page précédente` et `Page suivante` déplacent le curseur.
- Pour un lecteur d'écran, un texte de plus de 250 Ko n'est décrit que par sa partie affichée.
