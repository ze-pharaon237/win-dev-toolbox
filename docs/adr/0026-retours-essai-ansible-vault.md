# 0026 : retours du premier essai d'Ansible Vault

**Date :** 2026-12-28
**Remplace :** RG-202 de la fiche [03-ansible-vault](../cadrage/03-ansible-vault.md), et la partie « non modifiable » de son critère d'acceptation.
**Complète :** la même fiche (F-43, RG-198, RG-203) et RG-143 de la fiche [02-jwt](../cadrage/02-jwt.md).

## Pourquoi

À l'essai de la livraison 1, « Chiffré » n'acceptait que le collage. On s'attend à une zone de texte : y placer le curseur, sélectionner, corriger. Passer d'un bloc à l'autre semblait aussi lent : un champ en lecture seule ne réagissait qu'au relâchement de la souris, et ignorait un clic un peu long.

Quatre cas n'étaient pas tranchés par la fiche : la copie du mot de passe affiché, une copie hors historique qui échoue, la taille maximale du mot de passe, et la copie de « Clair » pendant un calcul.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-216** | « Chiffré » est une zone de texte ordinaire : on y tape, on y sélectionne, et coller insère à l'endroit du curseur. Le vault est relu après la même pause que le mot de passe (RG-176), ou aussitôt après un collage. Le bouton « Coller » remplace tout, et « Copier » prend tout. Au-delà de 250 Ko, le cadenas du JWT s'applique (RG-125, RG-143, RG-150) |
| **RG-217** | Le mot de passe affiché se copie comme un secret, hors de l'historique de Windows (RG-198) |
| **RG-218** | Si la copie hors historique échoue, la copie ordinaire la remplace, et un message prévient que le secret peut apparaître dans l'historique de Windows |
| **RG-219** | Un champ en lecture seule prend le clavier dès l'appui sur le bouton de la souris, comme un champ modifiable. Cela vaut pour tous les outils |
| **RG-220** | Le mot de passe a la même limite de collage que le texte clair : 1 Mo (RG-203) |
| **RG-221** | Le bouton « Copier » de « Clair » est désactivé pendant un calcul, pour ne pas copier un ancien texte |

## Conséquences

- Coller un vault dans « Chiffré » sans sélectionner l'ancien donne deux vaults à la suite, et le message de RG-181 l'indique. Collé au milieu de l'ancien, il l'abîme, et le message le dit aussi.
- « Clair » devient modifiable avec la livraison 2 : y taper doit chiffrer de nouveau le vault (F-39, F-40).
- **Écarté :** ne rien copier quand la copie hors historique échoue. La copie est demandée, et le message suffit à prévenir.
