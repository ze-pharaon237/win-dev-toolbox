# evol-0017 : la couleur de la barre de défilement

**Date :** 2027-01-01
**Concerne :** les thèmes personnalisés : F-90, nouvelle. Complète RG-602 et RG-615.
**Statut :** reporté le 2027-01-01, sans date : trop de couleurs à régler décourage.

## Pourquoi

La barre de défilement n'a pas de couleur à elle. Dans les listes, elle prend celle du texte, et dans une note celle des bordures : la changer change aussi tout le reste.

## Ce qui change

| N° | Règle ajoutée |
|---|---|
| **F-90** | Choisir la couleur de la barre de défilement |
| **RG-665** | Un thème a une couleur de plus, « Barre de défilement », avec les couleurs générales d'Apparence. Elle se choisit comme les autres, avec son historique |
| **RG-666** | Toutes les barres de l'appli la prennent : pages, listes, menus, champs de texte et notes. Sous la souris, la barre se rapproche de la couleur du texte |
| **RG-667** | Dans les thèmes natifs, elle est au départ celle du texte secondaire. Un thème personnalisé déjà créé prend son propre texte secondaire |
| **RG-668** | Le format des thèmes passe à la version 2 (RG-615). Les thèmes de l'appli continuent de marcher. Un fichier exporté avant cette version est refusé à l'import, comme « version obsolète » |

## Critères d'acceptation

- [ ] La couleur est dans Apparence, et la changer ne change que les barres (RG-665, RG-666).
- [ ] Une liste, un champ de texte et une note ont la même couleur de barre (RG-666).
- [ ] Un thème personnalisé de la version 1 se relit, avec son texte secondaire pour la barre (RG-667).
- [ ] Un export en version 2 se réimporte. Un export en version 1 est refusé avec le bon message (RG-668).
- [ ] À la main : les barres se voient bien dans les trois thèmes natifs.

## Conséquences

- Les barres changent un peu d'aspect, même sans rien régler : dans une note, elles deviennent plus visibles.
- Pour réimporter un ancien export, il faut l'exporter à nouveau depuis l'appli.
- Aucune nouvelle dépendance.
