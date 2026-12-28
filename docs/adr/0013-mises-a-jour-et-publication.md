# 0013 : mises à jour et publication

**Date :** 2026-12-28
**Complète :** la fiche [01-fondations](../cadrage/01-fondations.md) (F-16, F-19, RG-45, RG-49 à RG-57), l'[ADR 0003](0003-version-et-pr.md) et l'[ADR 0012](0012-installeur-et-zip.md).
**Remplace :** dans l'[ADR 0008](0008-precisions-livraison-3.md), le groupe « Mises à jour » grisé.

## Publication

- Chaque fusion dans `main` qui apporte un nouveau numéro de version le publie, sans autre geste. Si le tag `vX.Y.Z` existe déjà, rien n'est publié : c'est le cas d'une PR `sans-release`.
- Le tag (RG-55) est créé par le workflow, sur le commit construit, au moment de la publication.
- Fichiers publiés : l'installeur et le `.zip`, chacun avec son attestation (RG-56).
- Le verrouillage (RG-57) est un réglage du dépôt GitHub, à activer à la main avant la première version. Le workflow échoue après coup si la version publiée n'est pas verrouillée.

## Programme de mise à jour

`updater.exe` est à côté de l'appli, qui le lance et lit sa réponse. Il a trois actions : chercher, télécharger, installer.

| Sujet | Précision |
|---|---|
| Connexion (RG-45) | WinHTTP, le composant réseau de Windows : il suit le proxy et les certificats du PC. Un proxy qui demande son propre mot de passe n'est pas géré |
| Adresses (RG-45) | `api.github.com`, `github.com` et `release-assets.githubusercontent.com`, en HTTPS. Chaque redirection est contrôlée avant d'être suivie |
| Ce qui est envoyé (RG-45) | Une demande de lecture et un nom de programme fixe, exigé par GitHub. Ni la version en place, ni identifiant |
| Fichier accepté (RG-51) | L'installeur de la dernière version publiée du dépôt, si son numéro est supérieur. 100 Mo au plus. L'empreinte SHA-256 est contrôlée après le téléchargement, puis juste avant l'installation |
| Installation (RG-52) | Le nouvel installeur est lancé sans fenêtre, dans le dossier de l'appli. Le même chemin sert à une copie installée et à une copie `.zip` |
| Copie `.zip` (RG-48) | L'installeur a un mode « mise à jour », qui ne crée ni raccourci ni entrée de désinstallation. Pour une copie installée, il met à jour l'entrée existante et ne touche pas aux raccourcis |
| Retour en arrière (RG-52) | Les programmes en place sont copiés dans `cache/update/` avant l'installation, et remis si elle échoue |
| Fichiers temporaires (RG-13) | Dans `cache/update/`, ceux de l'installeur compris. Supprimés au démarrage suivant |

## Dans l'appli

| Sujet | Précision |
|---|---|
| Recherche automatique (RG-49) | Après l'affichage de la fenêtre. Le jour de la dernière recherche, même manuelle ou ratée, est noté dans `settings.toml` (`last_update_check`). S'il ne peut pas être noté, il n'y a pas de recherche automatique |
| Annonce (RG-50, RG-54) | Recherche automatique : un message sous la barre de titre, si une version existe ou si la recherche échoue. Recherche manuelle : le résultat est dans les réglages |
| « Installer » (RG-50) | Télécharge et contrôle le fichier pendant que l'appli reste utilisable. Ensuite l'appli se ferme, s'installe et se rouvre. Si l'installation échoue, l'ancienne version se rouvre et le dit |
| Fermer pendant une recherche ou un téléchargement | L'arrête, sans question. Rien n'est installé |
| Dossier non modifiable (RG-41) | « Installer » est grisé |
| Confirmation si un traitement est en cours (RG-53) | Arrive avec le premier outil ([ADR 0010](0010-sans-outil-exemple.md)) |

## Dépendances

Pour `updater.exe` seulement. L'appli n'en reçoit aucune.

| Bibliothèque | Raison |
|---|---|
| `sha2` (MIT ou Apache 2.0) | Calculer l'empreinte : jamais de cryptographie maison |
| `serde_json` (MIT ou Apache 2.0) | Lire la réponse de GitHub |
| `windows-sys`, partie WinHTTP | Déjà utilisée. Les appels `unsafe` sont dans un seul fichier. Écartée : `ureq`, qui ajoute beaucoup de bibliothèques et ne suit pas le proxy de Windows |

## Conséquences

- Fusionner une PR sans le label `sans-release` rend la version publique, définitivement.
- La connexion, l'installation et le retour en arrière se vérifient à la main, sous Windows (ADR 0001). Les décisions (adresse, version, empreinte, copie et remise en place) ont des tests.
- Passer vraiment d'une version à la suivante demande deux versions publiées.
