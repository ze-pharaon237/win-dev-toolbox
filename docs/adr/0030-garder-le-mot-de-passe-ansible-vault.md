# 0030 : garder aussi le mot de passe d'Ansible Vault

**Date :** 2026-12-29
**Remplace :** « Le mot de passe n'est jamais écrit sur le disque » (RG-196 de la fiche [03-ansible-vault](../cadrage/03-ansible-vault.md)), et la partie de l'[ADR 0029](0029-reglages-ansible-vault.md) qui l'écartait (RG-230).

## Pourquoi

Ressaisir les mots de passe à chaque ouverture enlève l'intérêt de garder la page. Comme pour les secrets du JWT, ce doit être un choix. Mais un mot de passe en clair à côté de ses vaults ne protège plus rien : il faut pouvoir le chiffrer.

## Décision

| Réglage | Choix | Par défaut |
|---|---|---|
| Garder aussi le mot de passe | Oui, non | Oui |
| Chiffrer le mot de passe gardé | Oui, non | Oui |

| N° | Règle ajoutée |
|---|---|
| **RG-236** | Quand la page est gardée (RG-230), les mots de passe saisis le sont aussi, dans un fichier à part. À l'ouverture suivante, tout est déchiffré sans rien saisir. Les valeurs déchiffrées, elles, ne sont toujours pas écrites |
| **RG-237** | Le chiffrement est celui de Windows (DPAPI), lié au compte de l'utilisateur. Le fichier est illisible depuis un autre compte ou un autre PC : le mot de passe est alors à ressaisir |
| **RG-238** | Si Windows refuse de chiffrer, le mot de passe n'est pas gardé. Il n'est jamais écrit en clair à la place |
| **RG-239** | Changer un de ces réglages agit tout de suite sur ce qui est déjà gardé : supprimé, chiffré ou remis en clair. Un échec est repris à la fermeture |

## Conséquences

- Pendant le travail, rien ne change : le cache temporaire ne contient aucun mot de passe (RG-196, RG-210).
- **Limite :** DPAPI protège d'une copie du dossier et des autres comptes, pas d'un programme lancé avec mon compte.
- Un peu de code `unsafe`, isolé dans `system/user_secret.rs` : Rust ne propose pas ce chiffrement, il faut appeler Windows. Aucune nouvelle dépendance, seulement une partie de plus de `windows-sys`.
- L'exe utilise `crypt32.dll`, fournie avec tous les Windows : elle est ajoutée aux DLL permises (RG-21).
- **Écarté :** une clé rangée dans le dossier de l'appli. Copier le dossier donnerait la clé avec le secret.
