# 0047 : déposer un fichier dans le bloc-notes

**Date :** 2026-12-30
**Complète :** l'[ADR 0044](0044-ouvrir-un-fichier-externe.md) (F-78, RG-443 à RG-448).
**Statut :** prévu, dans la livraison de l'[ADR 0046](0046-enregistrement-automatique-au-choix.md). Rien n'est codé.

## Pourquoi

« Ouvrir » passe toujours par la fenêtre de Windows. Quand le fichier est déjà sous les yeux dans l'explorateur, le glisser dans l'appli est plus rapide. Trivy l'accepte déjà (RG-240).

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-453** | Un fichier `.md`, `.markdown` ou `.txt` déposé sur le bloc-notes s'ouvre comme avec « Ouvrir » : l'appli demande s'il faut importer une copie ou modifier le fichier lui-même. Un fichier déjà ouvert s'affiche sans question (RG-443) |
| **RG-454** | Un autre type de fichier, ou un dossier, est refusé avec un message. Plusieurs fichiers à la fois aussi : « Dépose un seul fichier à la fois » |
| **RG-455** | Tant qu'un fichier est tenu au-dessus du bloc-notes, un cadre « Dépose le fichier ici » s'affiche |

## Conséquences

- Aucune dépendance et aucun code `unsafe` : la bibliothèque de fenêtre donne déjà les fichiers déposés.
- Les limites de l'ADR 0044 restent valables : un fichier sur le réseau peut seulement être importé, et rien ne s'ouvre si le dossier de l'appli n'est pas modifiable.
- **Limite :** seuls des fichiers peuvent être déposés. Un texte venu d'une autre appli se colle ([ADR 0019](0019-retours-essai-jwt.md)).
