# 0051 : retenir la taille et la position de la fenêtre

**Date :** 2026-12-30
**Complète :** la fiche [01-fondations](../cadrage/01-fondations.md) (F-09, RG-04).
**Statut :** fait (0.24.0), essayé sous Windows. Pas essayés à la main : un second écran avec un autre zoom, un écran débranché, et la réouverture après une mise à jour.

## Pourquoi

La fenêtre s'ouvre toujours en 1100 × 720, là où Windows la place. Il faut la remettre en place à chaque ouverture.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-486** | À la fermeture, l'appli retient la taille de la fenêtre, sa position et si elle est agrandie. À l'ouverture suivante, elle les reprend, sans saut visible |
| **RG-487** | Agrandie, elle se rouvre agrandie sur le même écran, et « Restaurer » lui rend sa taille d'avant. Fermée alors qu'elle était réduite dans la barre des tâches, elle se rouvre visible |
| **RG-488** | Si sa barre de titre n'est plus sur aucun écran, par exemple un écran débranché, la fenêtre s'ouvre au centre de l'écran principal. Plus grande que l'écran, elle est ramenée à sa taille, sans descendre sous 900 × 600 (RG-04) |
| **RG-489** | Sans valeur retenue, ou avec une valeur impossible, RG-04 s'applique, sans message |

Ces valeurs vont dans `settings.toml`, section `[window]`. Il n'y a pas de réglage à l'écran.

## Critères d'acceptation

- [x] Taille et position reprises, y compris à gauche de l'écran principal, où la position est négative (RG-486).
- [x] Agrandie puis restaurée, et fermée réduite (RG-487).
- [x] Écran absent, fenêtre à cheval sur deux écrans, écran devenu plus petit (RG-488).
- [x] Section absente, incomplète, ou avec du texte à la place d'un nombre : les autres réglages restent (RG-489).
- [ ] À la main : deux écrans, dont un avec un autre zoom de Windows. Second écran débranché. Mise à jour, puis réouverture.

## Conséquences

- Aucun code `unsafe` : la bibliothèque de fenêtre donne la liste des écrans.
- `egui-winit` devient une dépendance directe. Elle est déjà dans l'exe, à la même version : eframe s'en sert. Elle agrandit la fenêtre encore cachée sans montrer un éclair blanc.
- La position est retenue en pixels, la taille en points : la fenêtre garde sa taille apparente sur un écran qui a un autre zoom.
- **Limite :** après un plantage ou une coupure, la fenêtre reprend la place de la dernière fermeture normale.
- **Limite :** ramenée à la taille d'un écran plus petit, la fenêtre peut passer sous la barre des tâches.
- **Limite :** si le dossier de l'appli n'est pas modifiable, rien n'est retenu.
