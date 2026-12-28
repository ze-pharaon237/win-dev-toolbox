# 0007 : chaque outil a ses propres réglages

**Date :** 2026-12-27
**Remplace :** dans la fiche [01-fondations](../cadrage/01-fondations.md), le réglage général « Garder le contenu, ou tout effacer » (F-13, RG-03, RG-30) et le groupe « À la fermeture » de l'écran Réglages. Dans [projet.md](../projet.md), le réglage unique qui efface tout à la fermeture.

## Pourquoi

Les outils n'ont pas tous la même logique : garder un brouillon n'a pas les mêmes conséquences que garder un token. Un seul réglage pour tous ne convient pas.

## Décision

- La page Réglages aura un bloc par outil, avec les réglages propres à cet outil, à la suite des réglages généraux.
- « Garder les données à la fermeture » devient un réglage de chaque outil concerné. RG-03 et RG-30 s'appliquent alors outil par outil.
- RG-28 ne change pas : un champ que l'outil ne déclare pas n'est jamais gardé.

## Conséquences

- À la livraison 3, la page Réglages ne contient rien sur le contenu gardé.
- À trancher avant la livraison 5 : la valeur par défaut, et la façon dont un outil déclare ses réglages. Les réglages de chaque outil sont définis dans sa fiche.
