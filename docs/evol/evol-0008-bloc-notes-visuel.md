# evol-0008 : bloc-notes, un affichage plus simple

**Date :** 2026-12-31
**Concerne :** le bloc-notes, son affichage et sa liste. Remplace les onglets (RG-351, RG-419), l'ordre de la liste (RG-350, RG-415) et la barre sur deux lignes (RG-421). Précise RG-355, RG-373, RG-392 et RG-451. RG-582 touche aussi le JWT et Ansible Vault, et précise RG-40 et RG-155.
**Statut :** fait (0.33.0), validé le 2026-12-31 et essayé sous Windows.

## Pourquoi

Les notes ouvertes sont affichées deux fois : dans les onglets et dans la liste. Avec beaucoup de notes, les onglets débordent. Deux rangées de boutons prennent la place de la note.

## La barre du haut

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-568** | Il n'y a plus d'onglets ni de « + ». Les notes ouvertes sont dans la liste (RG-574) |
| **RG-569** | Une seule barre, sur une seule ligne et toute la largeur, au-dessus de la liste et de la note. Les notes et « Aujourd'hui » sont à gauche, suivis de la mise en forme. Le reste est tout à droite |
| **RG-592** | Les boutons de la barre n'ont ni fond ni cadre, sauf sous la souris ou quand ils sont actifs. Un trait vertical sépare les groupes, et un trait horizontal la barre du reste. « Aujourd'hui » n'est plus à la couleur du thème |
| **RG-570** | À gauche : « Masquer la liste », « Nouvelle » et « Ouvrir » en icônes, avec leur nom au survol, puis « Aujourd'hui » et sa flèche. Ils restent là quand la liste est masquée |
| **RG-571** | Ensuite : la taille, la mise en forme, le lien, les couleurs, puis les types de ligne. À droite : « Enregistrer » s'il existe (RG-451), le code source, la recherche, l'export, l'aide, puis les tâches restantes |
| **RG-593** | « Nouvelle », « Ouvrir », « Aujourd'hui », le lien, la corbeille et les épingles d'« Ouvertes » sont des emojis en couleur, ceux de Windows. Les autres icônes gardent la couleur du texte |
| **RG-572** | Plus la fenêtre est étroite, plus la partie de droite se rapproche des autres, sans jamais se superposer. Ensuite, dans cet ordre : les tâches restantes n'ont plus que leur nombre, « Aujourd'hui » n'a plus que son icône, puis les boutons se resserrent. Le texte retiré est au survol. Si cela ne suffit toujours pas, les boutons forment une seule suite, qui passe à la ligne |
| **RG-588** | Un bouton avec un menu (« Aujourd'hui », couleur, surlignage, bloc de code) est un seul bouton à l'écran : son contenu, puis une flèche. Les deux zones gardent leur rôle (RG-387). Sous la souris, une seule bordure entoure le bouton entier, et seule la zone survolée s'éclaire. Il n'y a pas de trait entre les deux. La flèche reste éclairée tant que son menu est ouvert. La largeur ne change jamais. La flèche peut faire moins de 24 pixels de large (RG-392) |
| **RG-573** | Dans la corbeille, la vue des tâches ou sans note, la barre reste en place. Ce qui n'a pas de sens est grisé |

## La liste des notes

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-574** | La recherche, puis deux groupes : « Ouvertes » et « Toutes ». Une note ouverte est donc dans les deux, comme dans un éditeur de code. Chaque groupe a son nombre de notes et une flèche pour le replier. Son état est retenu. Une recherche montre aussi les résultats d'un groupe replié |
| **RG-575** | Dans « Ouvertes », une note a une croix à droite, toujours visible. La fermer suit les règles de fermeture d'un onglet (RG-419, RG-457) : elle ne reste que dans « Toutes ». Un clic sur une note l'ouvre, ou l'affiche si elle est déjà ouverte |
| **RG-576** | La liste n'a plus de cadre et prend le fond de l'appli. Dans « Ouvertes », la note affichée a un trait à la couleur du thème, son nom en gras, et le fond de la page, qu'elle touche. Dans « Toutes », elle est seulement surlignée, et les autres sont plus pâles, épingles comprises, sans emoji. Les noms, les âges et les titres des groupes sont un peu plus petits que le texte de l'appli |
| **RG-590** | La largeur de la liste se règle à la souris et reste la même quand la fenêtre change de taille. Seulement dans le bloc-notes. Une fenêtre trop étroite la réduit sans oublier mon choix |
| **RG-577** | Sous le nom : l'âge, puis la taille de la note, comme « il y a 6 h · 12 Ko ». C'est la taille du fichier au dernier enregistrement : une note jamais enregistrée n'en a pas |
| **RG-578** | Une note se glisse à la souris pour changer l'ordre, sans jamais sortir de son groupe. Les épinglées restent en haut : une note lâchée du mauvais côté se place à la limite. Dans « Toutes », c'est l'ordre de tous les fichiers : il est retenu et remplace le tri par date. Dans « Ouvertes », l'ordre est provisoire et reste en mémoire. L'un ne change pas l'autre. Au démarrage, « Ouvertes » reprend l'ordre de « Toutes ». Rien ne se glisse pendant une recherche |
| **RG-579** | Une nouvelle note se place en haut des deux groupes, sous les épinglées. Une note qui s'ouvre, ou se rouvre, se place en haut de « Ouvertes ». Sa place dans « Toutes » ne change pas. Une note restaurée de la corbeille se place en haut de « Toutes ». Une note désépinglée reprend la place qu'elle avait avant, dans les deux groupes |
| **RG-580** | « Corbeille » est un bouton avec un cadre, à la hauteur de la barre du bas. Il fait partie de la liste et suit sa largeur |

## La page

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-581** | La note a des numéros de ligne dans sa marge, titres d'accordéon et lignes de code compris. Une ligne coupée à l'écran n'a qu'un numéro. Les lignes d'un accordéon replié gardent les leurs : la numérotation saute. Ils ne sont ni sélectionnés ni copiés |
| **RG-582** | Dans tous les outils, les numéros de ligne sont plus discrets qu'aujourd'hui : plus sombres et un peu plus petits, sans être plus gras. Leur contraste est d'au moins 3, au lieu de 4,5 (RG-40) : ils aident à se repérer, sans se lire comme le texte |
| **RG-583** | Un bloc de code a aussi ses propres numéros, à partir de 1, à l'intérieur du bloc. Ils sont plus petits et plus discrets que ceux de la marge. Le bloc agrandi n'a que ceux-là |
| **RG-589** | Le titre d'un accordéon du jour s'affiche à la taille H3, sauf si j'ai choisi une autre taille. Les autres accordéons ne changent pas |
| **RG-584** | La bordure de la note ne change plus de couleur quand le clavier est dedans : il n'y a qu'une zone de texte. Les autres outils ne changent pas |
| **RG-591** | « Agrandir » garde l'aspect du bloc : son fond, sa bordure et son en-tête, avec « Réduire » à la place d'« Agrandir ». Le bloc remplit la page, dont on voit encore le bord. Il n'y a plus de rangée de boutons au-dessus. Remplace la présentation de RG-345 |
| **RG-585** | Les boutons de la recherche dans la note (précédent, suivant, fermer) ont la même taille que ceux de la barre du haut. « Fermer » est juste à droite des deux flèches |

L'en-tête d'un bloc de code (langage, lignes, tabulation, « Copier », « Agrandir ») et les flèches fines des accordéons ne changent pas.

## La barre du bas et les marges

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-586** | Avec une sélection, la barre du bas donne aussi son nombre de caractères : « 12 sélectionnés sur 234 caractères ». Il est calculé une fois la sélection arrêtée depuis un court instant, jamais pendant le mouvement |
| **RG-587** | Les marges autour de l'outil sont plus étroites. La barre du bas est moins haute, et la date d'enregistrement et le nombre de caractères plus petits. « Enregistré » reste au bord gauche de la note, à droite de la corbeille. Liste masquée, le nom de la note le suit, en gris et plus discret |

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ [«][+][▤] [Aujourd'hui ▾]  Normal▾ G I S A▾ ab▾ ⊟ ☑ ☰ {}▾  ‹› ⌕ ⤓ ? ☑ 4  │
│ [Rechercher…    ] ┌─────────────────────────────────────────────────────┐│
│ ▾ Ouvertes      2 │  1  Titre de la note                                ││
│   Journal       ✕ │  2  ▾ Jeudi 31 décembre 2026                        ││
│   6 h · 12 Ko     │  3     ☐ Vérifier la sauvegarde                     ││
│ ▌ Commandes     ✕          ┌ Shell ▾ · 2 lignes ──── Copier · Agrandir ┐││
│ ▌ 1 min · 2 Ko       4     │ 1  echo "un"                              │││
│ ▾ Toutes        2 │  5     │ 2  echo "deux"                            │││
│   Idées           │        └───────────────────────────────────────────┘││
│   19 h · 1 Ko     │  6  Un texte en dehors                              ││
│                   └─────────────────────────────────────────────────────┘│
│ [   Corbeille   ]  ✓ Enregistré       12 sélectionnés sur 234 caractères │
└──────────────────────────────────────────────────────────────────────────┘
```

## Hors périmètre

Des styles réglables, comme dans Word (titre 1, citation…) : après la v1.

## Critères d'acceptation

- [x] Barre du haut à 900, 1 000 et 1 250 pixels, dans les deux langues, avec et sans « Enregistrer » : aucun bouton n'en cache un autre, et une seule ligne tant que la place suffit (RG-569 à RG-572).
- [x] Liste masquée, corbeille, vue des tâches, source et aucune note : la barre reste en place (RG-570, RG-573).
- [x] Ouvrir, fermer, renommer, et fermer une note non enregistrée depuis la liste (RG-575).
- [x] Groupes repliés, ordre et largeur de la liste retrouvés après un redémarrage (RG-574, RG-576, RG-578).
- [x] Les onglets et l'ordre d'une version précédente sont repris : rien n'est perdu à la mise à jour (RG-355, RG-574).
- [x] Glisser une note dans « Toutes » ne change pas « Ouvertes », et inversement (RG-578).
- [x] Élargir puis rétrécir la fenêtre : la liste retrouve la largeur choisie, y compris celle d'une version précédente (RG-590).
- [x] Bloc agrandi : langage, tabulation, copie, format JSON et `Échap` (RG-591).
- [x] Fermer puis rouvrir une note : elle est en haut de « Ouvertes » (RG-579).
- [x] Glisser une note dans son groupe, au-dessus d'une épinglée, et une épinglée sous les autres (RG-578).
- [x] Âge et taille : note ouverte, fermée, chiffrée, et fichier modifié sur place (RG-577).
- [x] Numéros avec une ligne coupée, un accordéon replié, un bloc de code long et replié. Copier ne les prend pas (RG-581, RG-583).
- [x] Une note de 5 Mo défile et se tape sans ralentir, avec ses numéros (RG-581, RG-583).
- [x] Numéros lisibles dans les deux thèmes, dans le bloc-notes, le JWT et Ansible Vault (RG-582).
- [ ] Sélection à la souris, au clavier et `Ctrl` + `A` sur 5 Mo : aucun ralentissement (RG-586).
- [x] Bouton avec un menu : la même largeur sans la souris, sur une zone, sur l'autre, actif et menu ouvert (RG-588).
- [x] RAM mesurée avec la police des emojis chargée (RG-593).
- [x] À la main : **mon essai décide si l'évolution est gardée.**

## Livraisons

Comme pour les évolutions précédentes : le visuel d'abord, pour l'essayer vite.

| Livraison | Contenu | Statut |
|---|---|---|
| **1** | Le visuel : la barre du haut et sa version réduite, la liste en deux groupes avec la croix, les numéros de ligne, les bordures, les marges et la taille des boutons | Fait |
| **2** | Une fois le visuel validé : glisser une note, ordre et groupes retenus, taille des notes, caractères sélectionnés, cas particuliers, tests, et code remis au propre | Fait |

## Conséquences

- Une ligne de code a deux numéros : celui de la note et celui du bloc. À l'essai, ce n'est pas trop chargé.
- Les numéros de la note ne sont pas ceux du code source, qui a des lignes en plus, comme les balises.
- Le composant des numéros de ligne est commun : RG-582 le change une seule fois, pour tous les outils.
- L'index des notes retient l'ordre et les groupes repliés, en plus de ce qu'il contient déjà.
- RAM relevée avec le bloc-notes ouvert, le 2026-12-31 : entre 55 et 65 Mo, pour un budget de 50 Mo. Les polices de Windows, dont celle des emojis, étaient copiées en entier dans la mémoire de l'appli. Elles sont maintenant lues dans leur fichier, sans copie (complète les ADR 0005 et 0037) : environ 43 Mo.
- Aucune nouvelle dépendance, et le format des notes ne change pas.
