# evol-0004 : Trivy, un affichage plus aéré

**Date :** 2026-12-30
**Concerne :** Trivy, le détail d'un résultat (RG-270 à RG-272, RG-314), puis la liste des projets (RG-262, RG-263). Aucune règle n'est supprimée.
**Statut :** proposé. À faire après l'[evol-0001](evol-0001-blocs-en-cartes.md).

## Pourquoi

Le détail est un long texte serré. Où finit une bibliothèque et où commence la suivante ne se voit pas d'un coup d'œil, et la version à installer se perd dans la ligne.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-512** | Chaque bibliothèque est une carte : sa ligne de titre sur un fond distinct, puis ses vulnérabilités. Un espace sépare deux cartes, et une ligne fine deux vulnérabilités |
| **RG-513** | Le bord gauche de chaque vulnérabilité a la couleur de sa gravité. Le nom de la pire gravité reste écrit sur la ligne de la bibliothèque : la couleur n'est jamais seule |
| **RG-514** | La version à installer ressort, en couleur, juste après la version installée |
| **RG-515** | Le titre du résultat, son état et ses boutons sont dans une barre. Les gravités du filtre sont des boutons avec un bord de leur couleur |
| **RG-516** | Dans la liste, chaque projet est une carte qui contient ses lignes |

La version à installer n'est pas alignée à droite. Le détail est un seul texte (RG-312), ce qui permet de sélectionner d'une ligne à l'autre (RG-281). Les cartes sont dessinées derrière lui, comme celles des accordéons du bloc-notes.

## Critères d'acceptation

- [ ] Sélection d'une bibliothèque à l'autre, copie et clavier : même texte qu'avant (RG-281, RG-312, RG-512).
- [ ] Carte repliée, dépliée, avec une vulnérabilité dépliée, puis coupée par le défilement (RG-512, RG-513).
- [ ] Bibliothèque sans correctif, et avec une partie sans correctif (RG-514).
- [ ] Un résultat de 1 000 vulnérabilités défile sans ralentir (RG-512).
- [ ] Contraste et taille minimale, dans les deux thèmes et les deux langues (RG-515, RG-516).
- [ ] À la main : **mon essai décide si l'évolution est gardée.**

## Livraisons

| Livraison | Contenu | Statut |
|---|---|---|
| **1** | Le détail d'un résultat (RG-512 à RG-515) | Prévu |
| **2** | La liste des projets (RG-516) | Prévu |

## Conséquences

- Seul l'affichage change : les scans, les résultats gardés et l'export CSV restent les mêmes.
