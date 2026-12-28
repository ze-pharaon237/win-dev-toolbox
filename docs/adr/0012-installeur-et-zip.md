# 0012 : installeur NSIS et `.zip`

**Date :** 2026-12-28
**Complète :** la fiche [01-fondations](../cadrage/01-fondations.md) (F-15, RG-21, RG-46 à RG-48) et l'[ADR 0001](0001-ci-tests-unitaires.md).
**Remplace :** dans la fiche, le nom du dossier de l'appli, `NgBlays-DevToolBox/`, et dans RG-46 le raccourci unique du menu Démarrer.

## Décision

L'installeur est fabriqué avec NSIS : un seul `.exe`, en français et en anglais, sans droits administrateur. Le parcours est celui de mes autres applis Windows.

- **Installation :** accueil, dossier, composants, installation, fin avec une case « Lancer ».
- **Désinstallation :** confirmation, composants, suppression.

| Sujet | Précision |
|---|---|
| Dossier proposé (RG-46) | `%LOCALAPPDATA%\Programs\ngblays-dev-toolbox`, modifiable. Une réinstallation propose le dossier déjà utilisé |
| Dossier refusé | Un dossier où l'on ne peut pas écrire, ou qui contient autre chose que l'appli. Sans cela, la désinstallation pourrait supprimer un dossier `logs` ou `cache` qui n'est pas à elle |
| Fichiers temporaires (RG-46) | NSIS utilise le dossier temporaire de Windows pendant l'installation et la désinstallation. C'est accepté, pour l'installeur seulement : RG-13 ne change pas pour l'appli |
| Raccourcis (RG-46) | Menu Démarrer et bureau, chacun avec une case à décocher. Les deux sont cochées au départ |
| Windows 32 bits | Refusé avec un message : l'exe est en 64 bits |
| Appli ouverte | Un message demande de la fermer, avec « Réessayer » ou « Annuler », dès la page du dossier. Rien n'est arrêté de force |
| Réinstaller par-dessus | L'exe est remplacé. Réglages, contenu gardé et journaux restent |
| Désinstaller (RG-47) | Seuls les fichiers connus de l'appli sont supprimés, puis le dossier s'il est vide. Les données ont leur propre case, décochée au départ : elles sont gardées. Une désinstallation silencieuse (`/S`) les garde aussi |
| Deux copies | Windows ne connaît qu'une installation, la dernière faite. Pour une seconde copie, par exemple dev, utiliser le `.zip` |
| Langue (RG-59, RG-60) | Celle de Windows, sinon l'anglais. `make build`, et non `make check`, échoue s'il manque un texte dans une langue |
| `.zip` (RG-48) | Un dossier `ngblays-dev-toolbox/`, avec l'exe et la licence |

`make build` produit dans `dist/` : l'exe, `NgBlays-DevToolBox-<version>-setup.exe` et `NgBlays-DevToolBox-<version>.zip`. `updater.exe` s'y ajoute à la livraison 7.

## Dépendance

NSIS (licence zlib) n'existe pas pour Alpine, la base de l'image de développement. Une seconde image, petite et basée sur Debian, ne sert qu'à fabriquer l'installeur et le `.zip`. Écartés :

- **MSI** : parfois bloqué en entreprise, et la question sur les données y est difficile à poser ;
- **installeur écrit en Rust** : beaucoup plus de code, dont des appels `unsafe` à Windows.

## Conséquences

- L'installeur n'est pas signé : SmartScreen avertit, comme pour l'appli.
- L'installation, la réinstallation et la désinstallation se vérifient à la main, sous Windows (ADR 0001).
