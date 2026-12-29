# 0027 : modifier un vault, cas que la fiche ne tranche pas

**Date :** 2026-12-29
**Complète :** la fiche [03-ansible-vault](../cadrage/03-ansible-vault.md) (RG-185, RG-190, RG-192, RG-201).

## Pourquoi

Avant de coder la livraison 2, quatre cas n'avaient pas de réponse dans la fiche : taper dans « Clair » alors que le vault collé n'est pas ouvert, le texte qui entoure un vault modifié, un nom collé que RG-192 n'autorise pas, et l'état à afficher quand le vault ne peut pas suivre le texte.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-222** | Tant que le vault de « Chiffré » n'est pas ouvert, « Clair » est en lecture seule : un vault dont le contenu n'a pas été lu n'est jamais écrasé. « Effacer » permet d'en créer un autre |
| **RG-223** | Si un seul vault est collé au milieu d'autres lignes YAML, seul son bloc change. Les autres lignes, et un commentaire sur la ligne `!vault`, restent identiques, comme RG-207 le prévoit pour plusieurs vaults |
| **RG-224** | Un nom collé est accepté tel quel, même entre guillemets, tant que je ne le modifie pas. Les caractères de RG-192 ne sont imposés qu'à un nom modifié |
| **RG-225** | Si « Chiffré » ne peut pas suivre « Clair » (vault collé dans « Clair », nom ou étiquette avec un caractère interdit), l'état est « Pas à jour ». Le message précis est à côté du champ concerné |

## Conséquences

- Avec « Fichier », seul le vault est écrit : Ansible refuse un fichier qui contient autre chose. Revenir à « Valeur YAML » ramène les lignes autour.
- **Écarté :** un nouvel état rouge « Impossible à chiffrer ». Le message près du champ dit déjà quoi corriger.
