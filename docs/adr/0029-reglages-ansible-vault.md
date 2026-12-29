# 0029 : réglages d'Ansible Vault, et contenu gardé à la fermeture

**Date :** 2026-12-29
**Remplace :** dans la fiche [03-ansible-vault](../cadrage/03-ansible-vault.md), « rien n'est gardé après la fermeture » (RG-196, Q1), « L'outil n'a pas de réglage », les limites fixes de RG-203, la pause fixe de RG-176 et RG-183, et le nom « Fichier » de RG-191.
**Remplacé en partie par :** l'[ADR 0030](0030-garder-le-mot-de-passe-ansible-vault.md), qui permet de garder le mot de passe.
**Complète :** l'[ADR 0014](0014-reglages-des-outils.md), l'[ADR 0015](0015-question-a-la-fermeture.md) et l'[ADR 0027](0027-precisions-livraison-2-ansible-vault.md) (RG-223).

## Pourquoi

À l'essai de la livraison 3, l'outil n'avait pas les réglages du JWT : taille maximale, délai, et contenu retrouvé à l'ouverture suivante. « Fichier » laissait aussi croire qu'il fallait ouvrir un fichier.

## Décision

**F-49** : un groupe « Ansible Vault » dans la page Réglages.

| Réglage | Choix | Par défaut |
|---|---|---|
| À la fermeture | Demander, garder, ne pas garder | Demander |
| Délai avant mise à jour | Aucun, 150 ms, 300 ms, 500 ms, 1 s | 300 ms |
| Taille maximale d'un texte | 25, 50, 100, 250, 500 Ko, 1, 2, 5, 10 Mo, sans limite | 1 Mo |

| N° | Règle ajoutée |
|---|---|
| **RG-230** | « Garder » enregistre seulement le contenu de « Chiffré », tel qu'il est affiché, dans `session/ansible-vault/`. Le mot de passe et les valeurs déchiffrées ne sont jamais écrits. À l'ouverture suivante, le vault ou le YAML est là, et il suffit de saisir le mot de passe |
| **RG-231** | Un texte de « Chiffré » où aucun vault n'est reconnu n'est pas gardé : ce peut être un secret collé au mauvais endroit |
| **RG-232** | Si une modification n'est pas encore dans « Chiffré » (calcul en cours, mot de passe manquant), l'appli prévient avant de fermer, même avec « Garder ». L'avertissement de RG-199 reste entier avec « Ne pas garder » |
| **RG-233** | « Effacer » supprime aussi le contenu gardé |
| **RG-234** | La taille maximale vaut pour « Clair » et le mot de passe. Celle de « Chiffré » est cinq fois plus grande |
| **RG-235** | « Fichier » s'appelle « Vault brut » : le vault seul, sans nom ni `!vault` autour |

## Conséquences

- Dans un YAML gardé, les lignes qui n'étaient pas chiffrées restent en clair sur le disque, comme dans le fichier d'origine. L'aide du réglage le dit.
- Le cache temporaire ne change pas : il est chiffré, et sa clé disparaît avec l'appli (RG-211). Après un plantage, le travail non gardé est toujours perdu.
- **Écarté :** garder aussi le mot de passe ou les valeurs déchiffrées, comme le réglage des secrets du JWT. Les vaults gardés à côté ne protégeraient plus rien.
