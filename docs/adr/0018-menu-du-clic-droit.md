# 0018 : menu du clic droit dans les champs de texte

**Date :** 2026-12-28
**Complète :** la fiche [02-jwt](../cadrage/02-jwt.md) (F-26, RG-139) et RG-14 de la fiche [01-fondations](../cadrage/01-fondations.md).

## Pourquoi

Au premier essai sous Windows, coller avec le clic droit a été le premier réflexe. egui ne fournit pas ce menu.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-149** | Un clic droit dans un champ de texte ouvre un menu : « Couper », « Copier », « Coller » et « Tout sélectionner ». Un clic droit sur la sélection la garde. En lecture seule, le menu propose « Copier », pour tout le texte, et « Coller », qui le remplace |

- « Coller » suit les mêmes règles que `Ctrl` + `V` : taille maximale, mise en forme du JSON. L'appli ne lit le presse-papiers qu'à ce moment-là (RG-14).
- Le presse-papiers de Windows passe par `arboard`, la bibliothèque prévue par egui, activée par l'option `clipboard` d'eframe. Elle n'utilise pas le réseau.

## Conséquences

- Les tests d'interface n'ont pas de vrai presse-papiers. `make build` vérifie donc que l'exe demande bien celui de Windows. L'échange avec une autre appli se vérifie à la main.
