# evol-0024 : Ansible Vault, un mot de passe ne sert qu'à son vault ID

**Date :** 2027-01-01
**Concerne :** Ansible Vault, un YAML avec plusieurs vault ID : RG-209, remplacée en partie. Précise RG-206, RG-214 et RG-228.
**Statut :** validé le 2027-01-01, fait le 2027-01-01 (0.41.0), vérifié par les tests. Une seule livraison, sans changement visuel. Faite avant l'[evol-0021](evol-0021-composants-de-saisie.md), car l'affichage actuel peut tromper.

## Pourquoi

Aujourd'hui, une valeur est essayée avec le mot de passe de son vault ID, puis avec tous les autres, comme le fait Ansible par défaut. Le même vault, collé sous `dev`, `prod` et `pprod` avec trois mots de passe différents, s'affiche donc « 3 valeurs déchiffrées sur 3 » : celui de `dev` ouvre les trois. Rien ne dit que ceux de `prod` et de `pprod` sont faux.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-730** | Une valeur n'est essayée qu'avec le mot de passe de son propre vault ID, jamais avec celui d'un autre. Une valeur sans vault ID n'est essayée qu'avec le champ « sans vault ID ». Remplace la seconde phrase de RG-209 |
| **RG-731** | Une valeur que son mot de passe n'ouvre pas affiche « Mot de passe incorrect », même si celui d'un autre vault ID l'ouvrirait. Sans mot de passe pour son vault ID, elle affiche « Mot de passe manquant », même si d'autres champs sont remplis |
| **RG-732** | Quand un autre texte est collé, le mot de passe d'un vault ID n'est repris que pour le même vault ID. Les autres champs sont vides |
| **RG-733** | Un mot de passe saisi avant de coller un YAML n'a pas encore de vault ID. Il va dans le champ du premier vault ID qu'il ouvre, et ne sert qu'à lui. Avec un vault seul, il n'y a qu'un champ : rien ne change |

## Critères d'acceptation

- [x] Le même vault sous trois vault ID, avec un seul bon mot de passe : 1 valeur déchiffrée sur 3, et les deux autres ont leur erreur (RG-730, RG-731).
- [x] Mots de passe inversés entre deux vault ID : aucune valeur ne s'ouvre (RG-730).
- [x] Une valeur sans vault ID, parmi d'autres qui en ont un, ne s'ouvre qu'avec son champ (RG-730).
- [x] Un champ vide : ses valeurs disent « Mot de passe manquant », pas « incorrect » (RG-731).
- [x] Un second YAML avec d'autres vault ID ne reprend aucun mot de passe. Avec les mêmes, il les reprend (RG-732).
- [x] Mot de passe saisi avant le fichier (RG-733).
- [x] Deux valeurs du même nom, avec le même vault ID ou non : chacune a son contenu, dans la liste, dans la vue « YAML » et une fois ouverte.
- [x] Deux mots de passe différents pour le même vault ID : RG-214 ne change pas.
- [ ] À la main : mon fichier à trois vault ID.

## Conséquences

- L'appli devient plus stricte qu'Ansible. Par défaut, il essaie tous les mots de passe qu'on lui donne : une valeur « incorrecte » ici peut donc s'ouvrir avec lui. Son réglage `vault_id_match` donne le même comportement que l'appli.
- Un vault dont le vault ID a été changé à la main ne s'ouvre plus avec le mot de passe de l'ancien. La fiche disait le contraire.
- Il y a moins d'essais, donc un long fichier s'ouvre plus vite.
- Aucune nouvelle dépendance.
