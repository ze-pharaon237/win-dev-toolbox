# 0028 : toutes les valeurs d'un YAML, cas que la fiche ne tranche pas

**Date :** 2026-12-29
**Complète :** la fiche [03-ansible-vault](../cadrage/03-ansible-vault.md) (RG-181, RG-193, RG-201, RG-204, RG-208 à RG-215).

## Pourquoi

Avant de coder la livraison 3, quatre cas n'avaient pas de réponse dans la fiche : modifier une valeur de plusieurs lignes dans une liste, écrire en clair une valeur qui n'est pas déchiffrée, présenter plusieurs vault IDs, et savoir quelles valeurs suivent un mot de passe quand une valeur s'ouvre avec celui d'une autre étiquette.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-226** | La liste montre une ligne par valeur. Cliquer sur une valeur l'ouvre en entier dessous, dans un champ modifiable. La séparation entre les deux se tire, et sa place est retenue |
| **RG-227** | Dans la vue « YAML » et avec « Copier tout », une valeur impossible à déchiffrer, ou qui n'est pas du texte, garde son bloc `!vault` tel quel. Un avertissement donne le nombre de valeurs restées chiffrées |
| **RG-228** | Avec plusieurs valeurs, chaque étiquette a sa ligne : son nom, son nombre de valeurs et son mot de passe. L'étiquette ne se modifie pas. « Vault ID », « Fichier », « Valeur YAML » et « Nom » ne concernent qu'un vault seul, et sont masqués |
| **RG-229** | Une valeur suit le champ de mot de passe qui l'a ouverte, quelle que soit son étiquette. Remplir le champ d'une étiquette dont les valeurs sont déjà ouvertes par un autre ne modifie rien. RG-214 s'applique toujours |

## Conséquences

- RG-214 est pris à la lettre : une valeur abîmée compte comme une valeur qui manque. Le mot de passe de son étiquette ne se change pas tant qu'elle est dans le fichier, et un message le dit.
- RG-181 : un vault qui n'est pas une valeur `!vault` ne peut pas être remplacé dans un YAML. Seul au milieu d'autres valeurs, il a sa propre erreur dans la liste. Si aucun vault n'est une valeur YAML, le message de la livraison 1 reste.
- RG-190 : un vault tapé dans une valeur de la liste n'est pas chiffré, et l'état est « Pas à jour ». « Déplacer dans Chiffré » n'est pas proposé : il effacerait le fichier.
- RG-210 : passer par le cache vide l'historique d'annulation (`Ctrl` + `Z`) des champs. Il est dans la mémoire que le cache sert à libérer.
- RG-213 : si le cache est abîmé, les mots de passe sont vidés aussi, puisque la page est vide.
