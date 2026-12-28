# 0020 : trois dispositions des blocs du JWT

**Date :** 2026-12-28
**Remplacé par :** l'[ADR 0023](0023-etats-au-dessus-des-blocs.md).
**Complète :** la fiche [02-jwt](../cadrage/02-jwt.md) (F-35, F-37, RG-138, section « Écran »).

## Pourquoi

La disposition prévue ne convient pas à tous les usages : selon le travail, on veut le contenu à droite, à gauche, ou en bas sur une plus grande largeur.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-156** | La disposition des blocs se choisit parmi trois, dans les réglages du JWT. Elle est retenue d'une ouverture à l'autre. En changer ne modifie aucun texte |

| Disposition | Gauche ou haut | Droite ou bas |
|---|---|---|
| **Token à gauche** (par défaut) | À gauche : token, puis signature | À droite : en-tête, puis contenu |
| **Token à droite** | À gauche : en-tête, puis contenu | À droite : token, puis signature |
| **Token en haut** | En haut : token, et signature à sa droite | En bas : en-tête, et contenu à sa droite |

- Les séparations se tirent dans les trois (RG-138). Chaque disposition retient ses propres tailles.
- Le panneau des pages reste à gauche dans tous les cas.
- **Livraison 3**, avec les réglages de l'outil.
- **Écarté :** déplacer les blocs librement à la souris. C'est beaucoup plus de code, pour un besoin couvert par trois choix.
