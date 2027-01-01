# evol-0001 : des blocs en cartes, et des boutons toujours visibles

**Date :** 2026-12-30
**Concerne :** le JWT et Ansible Vault. Remplace RG-139 pour l'affichage des boutons, et la phrase de RG-168 « visible comme eux au survol ».
**Statut :** fait (0.26.0), essayé sous Windows.

## Pourquoi

Les boutons d'un bloc n'apparaissent qu'au survol : il faut savoir qu'ils existent. D'autres sont posés seuls dans la page, sans lien visible avec ce qu'ils commandent. Rien n'entoure un bloc : titre, boutons et champ semblent placés au hasard.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-497** | Un bloc est une carte : un fond distinct de celui de la page, une bordure et des coins arrondis. Son titre, ses boutons, son champ et ses messages sont tous à l'intérieur. Un trait sépare la ligne de titre du reste. Un grand texte est directement sur la carte, sans second cadre : la bordure de la carte change de couleur quand le clavier est dedans. Un petit champ, comme un secret ou un mot de passe, garde son cadre |
| **RG-498** | Les boutons d'un bloc sont toujours visibles, sur sa ligne de titre. Un bouton inutilisable est grisé, jamais caché. Leurs icônes, leur ordre et leur nom au survol ne changent pas (RG-151). Ils sont plus étroits, pour tenir dans la carte la moins large |
| **RG-499** | Aucun bouton n'est isolé dans la page. Il est dans une carte, dans une barre, ou collé au champ qu'il commande, comme l'œil d'un mot de passe. Un message à fermer, en haut du JWT, est une barre avec sa croix |
| **RG-500** | La ligne des états et « Effacer » forment une barre, avec le même fond qu'une carte et sur toute la largeur des blocs. Dans le JWT, le bouton qui rouvre le panneau et les anciens tokens sont dans cette barre |
| **RG-540** | Un titre trop long est coupé par « … », et s'affiche en entier au survol. Il ne passe jamais sous les boutons |

```text
┌─────────────────────────────────────────────────────────────────────────┐
│ ✔ Signature valide  ⏱ 48 min                  [Anciens (2) ▾] [Effacer] │
└─────────────────────────────────────────────────────────────────────────┘
┌──────────────────────────────────────┐ ┌────────────────────────────────┐
│ Token   [Orig][Bear][Coll][Cop][Cad] │ │ En-tête       [Coll][Cop][Cad] │
├──────────────────────────────────────┤ ├────────────────────────────────┤
│ eyJhbGci…                            │ │ { "alg": "HS256" }             │
└──────────────────────────────────────┘ └────────────────────────────────┘
```

Les noms entre crochets sont des icônes. « Cad » est le cadenas.

## Cas particuliers

| Cas | Ce qui s'affiche |
|---|---|
| JWT, algorithme sans secret ni clé, ou token chiffré | L'œil, « Coller » et « Copier » de la signature sont grisés. Aujourd'hui, ils disparaissent |
| JWT, clé reconnue et remplacée par son résumé (RG-86) | La croix « Retirer la clé » prend la place de l'œil, comme aujourd'hui : il n'y a rien à afficher |
| JWT, page en cours d'ouverture | La barre des états est là, avec son message. Les cartes arrivent ensuite, comme aujourd'hui |
| Ansible Vault, valeur ouverte sous la liste (RG-226) | Deux cartes : la liste, puis la valeur. Son titre contient un nom venu du YAML, d'où RG-540 |
| Ansible Vault, mot de passe et vault ID | Rien ne change ici : ils rejoignent la barre avec l'[evol-0003](evol-0003-ansible-vault-etat-et-largeur.md) (RG-511) |
| Panneau des pages du JWT | Rien ne change : c'est déjà une carte |

## Critères d'acceptation

- [x] Sans souris ni clavier dans un bloc, tous ses boutons sont visibles (RG-498).
- [x] À la taille minimale de la fenêtre, dans les deux langues, aucun bouton n'est coupé ni ne recouvre le titre, colonnes tirées au plus étroit (RG-497, RG-498).
- [x] Un nom de valeur très long est coupé par « … », et les boutons restent à leur place (RG-540).
- [x] Algorithme sans secret : les boutons de la signature sont présents et grisés (RG-498).
- [x] Par défaut, le secret tient encore sur une ligne, et un message ne le cache pas (RG-166).
- [x] Le contraste des textes sur le fond d'une carte respecte RG-40, dans les deux thèmes (RG-497).
- [x] À la main, sous Windows : aucun bouton ne flotte dans le JWT et Ansible Vault, et tout tient à la taille minimale avec Segoe UI, que les tests n'ont pas (RG-498 à RG-500). **Mon essai décide si l'évolution est gardée.**

## Livraisons

JWT et Ansible Vault ensemble, car ils partagent le même bloc.

| Livraison | Contenu | Statut |
|---|---|---|
| **1** | Le visuel seulement, vite fait, pour l'essayer | Fait, essayé sous Windows |
| **2** | Une fois le visuel validé : comportement, cas particuliers, tests, et code remis au propre | Fait, essayé sous Windows |

## Conséquences

- L'essentiel est dans `ui/components/block.rs`, commun aux deux outils. Le cadre d'une carte, aujourd'hui recopié à plusieurs endroits, devient un élément commun : `ui/components/card.rs`. Les réglages l'utilisent aussi, sans changer à l'écran.
- La carte la moins large fait 280 points, déjà remplis par la ligne de titre de « Signature ». La marge de la carte en prend environ 20 : d'où les boutons plus étroits (RG-498).
- La marge prend aussi de la hauteur. Les hauteurs minimales de la signature et des deux cartes de valeurs d'Ansible Vault augmentent d'autant. Les séparations déjà tirées gardent leur place (RG-138).
- Le test qui vérifie que les boutons sont cachés sans survol (RG-139) est remplacé par celui de RG-498.
- Les couleurs viennent du thème actuel, sans thème clair et sombre dans une même page.
- Trivy est traité par l'[evol-0004](evol-0004-trivy-detail-en-cartes.md).
- Dans le bloc-notes, les boutons au survol d'un accordéon (RG-384) ne changent pas.
