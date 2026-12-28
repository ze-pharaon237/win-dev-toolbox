# 0016 : `cache/` devient `.cache/`

**Date :** 2026-12-28
**Remplace :** le nom `cache/` dans la fiche [01-fondations](../cadrage/01-fondations.md) (« Dossier de l'appli », « Données ») et dans l'[ADR 0013](0013-mises-a-jour-et-publication.md).

## Pourquoi

Les outils vont y écrire leur travail en cours, en plus des fichiers temporaires et de la mise à jour. Le nom et l'extension des fichiers doivent montrer que rien n'y est gardé pour de bon.

## Décision

- Le dossier s'appelle `.cache/`. Son rôle ne change pas : il peut être supprimé, appli fermée, sans perdre ce que l'utilisateur a choisi de garder.
- Un outil y a son propre dossier, par exemple `.cache/jwt/`. Ses fichiers portent l'extension `.cache`, quel que soit leur format.
- Ce qui est gardé reste dans `session/`, avec l'extension de son vrai format.
- `.cache/update/` garde son fonctionnement (ADR 0013).

## Conséquences

- À changer ensemble, à la livraison 3 du JWT : l'appli, `updater.exe`, l'installeur, leurs tests et le `README.md`.
- **Passage depuis la 0.6.0 :** c'est l'ancien `updater.exe` qui installe la nouvelle version, et il utilise encore `cache/update/`. Au démarrage, la nouvelle version supprime donc l'ancien `cache/`.
- L'installeur refuse un dossier qui contient autre chose que l'appli (ADR 0012), et la désinstallation nettoie les dossiers connus : les deux noms y restent acceptés.
- Sous Windows, le point au début du nom ne cache pas le dossier.
