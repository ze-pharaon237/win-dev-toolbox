# 0001 : la CI est réservée aux tests unitaires

**Date :** 2026-12-27
**Remplace :** dans la fiche [01-fondations](../cadrage/01-fondations.md), la colonne « Où » du tableau des tests et le titre « Automatiques, sur Windows dans GitHub Actions » des critères.

## Décision

- La CI lance les contrôles du code (formatage, lint, dépendances) et les tests unitaires (niveau 1). Elle ne compile pas l'exe et n'utilise aucune machine Windows.
- Les tests d'interface et de confidentialité (niveaux 2 et 3) se font pendant le développement, avec `make check`.
- Les tests de l'exe Windows (niveau 4) se font pendant le développement, à la main, sous Windows.

## Conséquences

- Les critères prévus « sur Windows dans GitHub Actions » restent à vérifier, mais à la main.
- À l'arrivée des tests de niveaux 2 et 3, la CI aura sa propre commande, sans eux.
- La publication des versions par GitHub Actions (RG-55 à RG-57) ne change pas.
