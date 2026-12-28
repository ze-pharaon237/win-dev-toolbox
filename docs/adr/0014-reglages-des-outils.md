# 0014 : où vont les réglages d'un outil

**Date :** 2026-12-28
**Complète :** l'[ADR 0007](0007-reglages-par-outil.md), qui laissait à trancher la façon dont un outil déclare ses réglages. La fiche [01-fondations](../cadrage/01-fondations.md) (F-10, RG-18, RG-36).

## Pourquoi

Le JWT est le premier outil avec des réglages. À terme, la page Réglages pourrait devenir longue et demander un menu à gauche. Le décider maintenant, avec un seul outil, serait trop tôt.

## Décision

- Les réglages d'un outil forment un groupe à son nom dans la page Réglages actuelle, avec la même présentation que les autres. Les groupes des outils viennent après « Mises à jour » et avant « À propos », dans l'ordre des onglets.
- Un réglage qui a plus de cinq choix s'affiche en liste déroulante plutôt qu'en boutons.
- Un menu à gauche dans les Réglages est reporté. Il fera l'objet d'un autre ADR.
- Dans `settings.toml`, chaque outil a sa section, par exemple `[tools.jwt]`. Un réglage absent prend sa valeur par défaut, comme pour les autres.
- L'outil décrit lui-même son groupe, ses valeurs par défaut et ses textes, dans son dossier. La page Réglages ne connaît aucun outil en particulier : en ajouter un ne la modifie pas (RG-18).

## Conséquences

- Passer plus tard à un menu à gauche ne change que la page Réglages : ni les outils, ni `settings.toml`.
- Un outil sans réglage n'a pas de groupe.
