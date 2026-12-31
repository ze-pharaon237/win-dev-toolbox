# evol-0010 : le logo de l'appli

**Date :** 2026-12-31
**Concerne :** les fondations. Aucune règle n'est remplacée : la barre de titre reste sans logo (RG-27).
**Statut :** fait (0.35.0), essayé sous Windows.

## Pourquoi

L'exe n'a pas d'icône, et la fenêtre montre celle d'egui.

## Ce qui change

| N° | Règle ajoutée |
|---|---|
| **RG-618** | L'exe a le logo pour icône, dans l'Explorateur et sur les raccourcis |
| **RG-619** | La fenêtre a le même logo, dans la barre des tâches et avec `Alt` + `Tab` |

Les fichiers sont dans `crates/app/assets/` :

| Fichier | Rôle |
|---|---|
| `logo.png` | L'original, 640 × 640, fond transparent. Les deux autres en viennent |
| `logo.ico` | L'icône de l'exe, en neuf tailles, de 16 à 256 pixels |
| `window-icon.png` | L'icône de la fenêtre, 256 × 256 : l'original prendrait six fois plus de mémoire |

## Critères d'acceptation

- [x] À la main : le logo est visible dans l'Explorateur, sur un raccourci, dans la barre des tâches et avec `Alt` + `Tab` (RG-618, RG-619).
- [x] À la main : il reste lisible sur une barre des tâches claire et sur une sombre.

## Conséquences

- L'exe grossit d'environ 0,2 Mo. Aucune nouvelle dépendance : eframe sait déjà lire un PNG, et `windres` ajouter une icône.
- L'installeur et `updater.exe` gardent leur icône actuelle.
