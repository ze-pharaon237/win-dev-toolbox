# 0017 : modifier un très gros texte, au choix de l'utilisateur

**Date :** 2026-12-28
**Complète :** RG-07 de la fiche [01-fondations](../cadrage/01-fondations.md), et la priorité « la fenêtre ne se fige jamais » de [projet.md](../projet.md).

## Pourquoi

Le champ modifiable d'egui met en page tout son texte à chaque frappe, sur le fil de l'interface. Au-delà d'une certaine taille, il dépasse les 100 ms de RG-07 et prend beaucoup de RAM. L'afficher en lecture seule règle le problème, mais empêche de travailler dessus.

## Décision

- Au-delà d'une taille fixée dans la fiche de l'outil, le texte s'ouvre en lecture seule. Un avertissement peut proposer de le rendre modifiable, en disant ce que cela coûte.
- La fiche peut exclure ce choix pour un texte trop coûteux. C'est le cas du token du JWT, qui tient sur une seule ligne : à 5 Mo, une frappe prend 1,2 s, contre 0,06 s dans un JSON sur plusieurs lignes.
- Si l'utilisateur choisit de modifier, les ralentissements sont acceptés : c'est la seule exception à RG-07. Elle ne vaut que pour l'ouverture et la saisie de ce texte. Les calculs qui en dépendent restent hors du fil de l'interface.

## Conséquences

- Le budget de RAM et la fluidité ne sont pas garantis dans ce cas.
- Un éditeur capable de modifier de gros textes sans ralentir reste lié au bloc-notes. S'il existe un jour, cette exception disparaît.
