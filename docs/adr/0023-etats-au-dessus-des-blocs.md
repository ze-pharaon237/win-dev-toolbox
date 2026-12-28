# 0023 : une seule disposition, états au-dessus des blocs du JWT

**Date :** 2026-12-28
**Remplace :** l'[ADR 0020](0020-dispositions-des-blocs.md) en entier. RG-156 est supprimée et son numéro n'est pas réutilisé. RG-157 de l'[ADR 0021](0021-token-original-et-generation.md) est remplacée par RG-168.
**Complète :** la fiche [02-jwt](../cadrage/02-jwt.md) (F-35, F-37, RG-117, RG-137, RG-138, section « Écran »).

## Pourquoi

À l'essai de la livraison 3, les états « Signature non vérifiée » et « Expiré » étaient dans la colonne du token : selon leur longueur, ils passaient sur deux lignes et le décalaient par rapport à l'en-tête. Le bouton qui rouvre le panneau des pages prenait une colonne à lui seul, sans être aligné sur rien. Le choix entre trois dispositions ne sert pas.

La ligne « Anciens » et « Original », entre le titre Token et son champ, faisait commencer ce champ plus bas que celui de l'en-tête.

## Décision

Une seule disposition : token puis signature à gauche, en-tête puis contenu à droite. Le choix disparaît des réglages.

| N° | Règle ajoutée |
|---|---|
| **RG-165** | Les états du token et « Effacer la page » sont sur une ligne au-dessus des deux colonnes, sur toute leur largeur. Token et En-tête commencent à la même hauteur, quel que soit l'état. Panneau masqué, le bouton qui le rouvre est au début de cette ligne, sans cadre |
| **RG-166** | Par défaut, le secret tient sur une ligne et le token prend le reste de la hauteur. Un message sous le secret agrandit son bloc vers le haut. Tirer la séparation fixe la taille, et un double-clic revient à ce réglage |
| **RG-167** | L'épingle d'une page est à la couleur d'accent du thème |
| **RG-168** | La liste déroulante des anciens tokens (RG-130) est sur la ligne des états, juste avant « Effacer la page ». « Original » est une icône parmi les boutons du bloc Token, visible comme eux au survol. Il recharge le token collé, tel quel, avec son en-tête et son contenu, et il est désactivé quand il n'y a rien à reprendre. Les champs Token et En-tête commencent à la même hauteur |

## Conséquences

- `settings.toml` ne retient que les tailles que j'ai changées. Une taille absente est celle par défaut.
- **Écarté :** garder les états dans la colonne du token, sur une seule ligne coupée. Un état doit se lire en entier (RG-76).
