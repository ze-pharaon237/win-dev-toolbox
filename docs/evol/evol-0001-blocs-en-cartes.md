# evol-0001 : des blocs en cartes, et des boutons toujours visibles

**Date :** 2026-12-30
**Concerne :** le JWT et Ansible Vault. Remplace RG-139 pour l'affichage des boutons, et la phrase de RG-168 « visible comme eux au survol ».
**Statut :** proposé.

## Pourquoi

Les boutons d'un bloc n'apparaissent qu'au survol : il faut savoir qu'ils existent. D'autres sont posés seuls dans la page, sans lien visible avec ce qu'ils commandent. Rien n'entoure un bloc : titre, boutons et champ semblent placés au hasard.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-497** | Un bloc est une carte : un fond distinct de celui de la page, une bordure et des coins arrondis. Son titre, ses boutons, son champ et ses messages sont tous à l'intérieur |
| **RG-498** | Les boutons d'un bloc sont toujours visibles, sur sa ligne de titre. Un bouton inutilisable est grisé, jamais caché. Leurs icônes, leur ordre et leur nom au survol ne changent pas (RG-151) |
| **RG-499** | Aucun bouton n'est isolé dans la page. Il est dans une carte, dans une barre, ou collé au champ qu'il commande, comme l'œil d'un mot de passe |
| **RG-500** | La ligne des états et « Effacer » forment une barre, avec le même fond qu'une carte et sur toute la largeur |

## Critères d'acceptation

- [ ] Sans souris ni clavier dans un bloc, tous ses boutons sont visibles (RG-498).
- [ ] À la taille minimale de la fenêtre, dans les deux langues, aucun bouton n'est coupé ni ne recouvre le titre (RG-497, RG-498).
- [ ] Le contraste des textes sur le fond d'une carte respecte RG-40, dans les deux thèmes (RG-497).
- [ ] À la main : aucun bouton ne flotte dans le JWT et Ansible Vault (RG-499, RG-500). **Mon essai décide si l'évolution est gardée.**

## Conséquences

- Le changement est dans `ui/components/block.rs`, commun aux deux outils.
- Les couleurs viennent du thème actuel, sans thème clair et sombre dans une même page.
- Trivy est traité par l'[evol-0004](evol-0004-trivy-detail-en-cartes.md).
- Dans le bloc-notes, les boutons au survol d'un accordéon (RG-384) ne changent pas.
