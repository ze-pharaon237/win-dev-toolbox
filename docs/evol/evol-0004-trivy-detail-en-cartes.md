# evol-0004 : Trivy, un affichage plus aéré

**Date :** 2026-12-31
**Concerne :** Trivy, le détail d'un résultat et la liste des projets. Précise RG-248, RG-262, RG-263, RG-270 à RG-274 et RG-314. Remplace la place de la date de la base (RG-280), de la phrase de RG-309 et du message de RG-315.
**Statut :** fait (0.29.0), essayé sous Windows. Suit l'[evol-0001](evol-0001-blocs-en-cartes.md).

## Pourquoi

Le détail est un long texte serré : où finit une bibliothèque ne se voit pas, la version à installer se perd dans la ligne, et « Moyenne » et « Basse » se ressemblent. Pour revenir à la liste, il faut chercher le bouton à l'autre bout de l'écran. Dans la liste, deux rangées de boutons précèdent les projets, et rien ne montre qu'une ligne se clique.

## Ce qui change dans les deux écrans

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-551** | Chaque gravité a sa couleur : rouge, orange, jaune, et gris-bleu pour « Basse ». « Inconnue » garde la couleur pâle du texte. Un texte et un trait n'ont pas exactement la même teinte, pour que le texte reste lisible dans le thème clair (RG-40) |
| **RG-552** | Le nom d'un projet s'écrit « dossier / module » à l'écran. Le nom lui-même ne change pas (RG-248) |

## Le détail d'un résultat

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-512** | Chaque bibliothèque est une carte : sa ligne de titre, puis ses vulnérabilités. Un espace sépare deux cartes, et une ligne fine deux vulnérabilités. Les identifiants, les titres et les versions sont alignés d'une ligne à l'autre |
| **RG-513** | Une pastille avec le nom de la pire gravité est devant la bibliothèque. Un point de la couleur de sa gravité est devant chaque vulnérabilité, avec le nom au survol. Son identifiant garde l'aspect d'un lien (RG-273) |
| **RG-514** | Les versions sont à droite. Sur la ligne de la bibliothèque : la version installée, une flèche, celle à installer en vert sur un fond, puis le nombre de vulnérabilités affichées (« 3 CVE »). Sur la ligne d'une vulnérabilité : la version qui la corrige, en pâle, ou « sans correctif » |
| **RG-515** | Une barre de deux lignes. En haut : « Retour » à gauche, puis « dossier / module / fichier » et le tag, et à droite « Rescanner » et « Mettre à jour ». En dessous : les gravités, qui servent de filtre, puis la recherche, « Tout déplier » et « Exporter… ». `Échap` revient toujours à la liste |
| **RG-560** | Les boutons du filtre n'ont plus d'œil. Un trait de la couleur de la gravité est sur leur bord gauche. Une gravité masquée est barrée et pâle, son trait aussi : la couleur n'est jamais seule |
| **RG-561** | À l'ouverture, toutes les bibliothèques sont repliées, sauf s'il n'y en a qu'une. Une recherche déplie celles qui correspondent. Effacée, chacune revient comme avant |
| **RG-553** | Une recherche garde les vulnérabilités dont l'identifiant, le titre ou la bibliothèque contient le texte, sans tenir compte des majuscules. Ce qui est trouvé est surligné. Elle s'ajoute au filtre par gravité. `Ctrl` + `F` y place le curseur. `Échap` l'efface d'abord, puis revient à la liste. Elle ne change jamais la version à installer. L'export contient ce qui est affiché (RG-274) |
| **RG-554** | Un titre qui commence par le nom de sa bibliothèque, comme « vite: vite-plus: Vite: … », est affiché sans ce début. Il reste entier au survol et dans l'export |
| **RG-555** | Sous la barre, une ligne pâle donne le nombre de vulnérabilités, de corrigeables, et l'âge du scan. La phrase de RG-309 passe au survol de la version à installer. Les autres messages restent sous la barre |

```text
┌──────────────────────────────────────────────────────────────────────────┐
│ [← Retour] demo / boutique / package-lock.json (latest)  [Resc.] [MàJ]   │
│ ┃Critique 4  ┃Haute 3  ┃Moyenne 3  ┃Basse 1  [Rechercher] [Dépl.][Exp.]│
└──────────────────────────────────────────────────────────────────────────┘
  11 vulnérabilités · 10 corrigeables · scan il y a 9 h
┌──────────────────────────────────────────────────────────────────────────┐
│ ▸ [Critique] exemple-modeles                     4.7.9 → 4.7.10   3 CVE  │
└──────────────────────────────────────────────────────────────────────────┘
┌──────────────────────────────────────────────────────────────────────────┐
│ ▾ [Haute] exemple-identifiants                  3.3.11 → 3.3.18   2 CVE  │
├──────────────────────────────────────────────────────────────────────────┤
│ ▾ ● CVE-0000-0009   Déni de service                              3.3.18  │
│                     Description, sur une largeur limitée.                │
├──────────────────────────────────────────────────────────────────────────┤
│ ▸ ● CVE-0000-0010   Identifiants prévisibles             sans correctif  │
└──────────────────────────────────────────────────────────────────────────┘
```

## La liste des projets

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-516** | Chaque projet est une carte, avec les titres des colonnes au-dessus de la première. L'icône et le nom de sa pire gravité, ou de son état, restent à côté de son nom, comme aujourd'hui, replié ou non (RG-263) |
| **RG-562** | Un projet d'un seul fichier tient sur une ligne, dans sa carte : « dossier / module / fichier », sa taille, son état, puis ses nombres. Il ne se replie pas. « Aucune vulnérabilité » et les états sans nombre s'écrivent à la place des nombres : seule leur icône est alors à côté du nom |
| **RG-556** | Une seule barre au-dessus de la liste : « Fichier… », « Dossier… » et le tag à gauche, l'espace occupé, « Tout rescanner », « Tout mettre à jour » et « Tout supprimer » à droite. Si les trois textes ne tiennent pas, les trois boutons n'ont plus que leur icône, avec leur nom au survol |
| **RG-557** | La date de la base passe dans la bulle de l'espace occupé, avec « Mettre à jour ». Si la base est périmée ou absente, le bouton de l'espace le signale en orange |
| **RG-558** | Le fichier est la première colonne, et le tag la deuxième. La colonne « Inconnue » n'apparaît que si un résultat en contient |
| **RG-559** | La souris devient une main sur tout ce qui se clique : une ligne avec un résultat et le titre d'un projet |

```text
   Fichier                                 Tag     Crit. Haute …  Corrig.
┌──────────────────────────────────────────────────────────────────────────┐
│   demo / boutique / package-lock.json  ⛨ Critique  latest  4  10 …  [···]│
└──────────────────────────────────────────────────────────────────────────┘
┌──────────────────────────────────────────────────────────────────────────┐
│ ▾ demo / catalogue   2 fichiers · 48 Mo   ⛨ Critique                [···]│
├──────────────────────────────────────────────────────────────────────────┤
│   gradle.lockfile                                  latest 11  40 …  [···]│
│   catalogue.jar                                    1.0     2   3 …  [···]│
└──────────────────────────────────────────────────────────────────────────┘
```

## Cas particuliers

| Cas | Ce qui s'affiche |
|---|---|
| Vulnérabilité dépliée | Sa description est alignée sous son titre, sur une largeur limitée pour rester lisible |
| Titre trop long | Il passe à la ligne sous lui-même, jamais sous la version |
| Projet sur une ligne, dans une fenêtre étroite | La taille et le nom de la gravité disparaissent, puis le premier dossier : « boutique / package-lock.json ». L'icône reste, et tout est au survol |
| Deux projets du même nom (RG-264) | Un titre et ses lignes, même avec un seul fichier, pour montrer leur chemin |
| Un projet d'une ligne reçoit un deuxième fichier ou un deuxième tag | Il retrouve son titre et ses lignes, dépliés |
| Gravité « Inconnue » présente, dans une fenêtre étroite | Le filtre a un bouton de plus : la recherche et les boutons de droite passent sur une troisième ligne |
| Rien ne correspond à la recherche | « Aucune vulnérabilité ne correspond », et la barre reste |
| Aucune vulnérabilité, ou rien à analyser | La première ligne de la barre et l'état, sans filtre, recherche ni carte |
| Chemin trop long dans la barre | Coupé par « … », en entier au survol (RG-540) |
| Ligne de la liste avec une note en dessous (échec, incomplet) | La note reste dans la carte, sous sa ligne |

## Critères d'acceptation

- [x] Sélection d'une bibliothèque à l'autre, copie et clavier : le texte copié est celui affiché, dans l'ordre, versions comprises (RG-281, RG-312, RG-512).
- [x] Carte repliée, dépliée, avec une vulnérabilité dépliée, puis coupée par le défilement (RG-512, RG-513).
- [x] Bibliothèque sans correctif, et avec une partie sans correctif (RG-514).
- [x] Titre long à la taille minimale : il ne touche pas la version (RG-514).
- [x] Recherche par identifiant, titre et bibliothèque, avec et sans filtre. Version à installer inchangée, et export identique à l'écran (RG-553).
- [x] `Échap` avec une recherche, sans recherche, puis avec une question ouverte (RG-515, RG-553).
- [x] Titres avec un, deux et aucun nom répété au début (RG-554).
- [x] Un résultat de 1 000 vulnérabilités défile sans ralentir, recherche comprise (RG-512, RG-553).
- [x] Projet d'un fichier, de deux fichiers, d'un fichier avec deux tags, puis deux projets du même nom (RG-516, RG-562).
- [x] À la taille minimale, deux projets d'une ligne se distinguent sans survol (RG-562).
- [x] Les trois actions de la liste : toutes en texte, ou toutes en icône (RG-556).
- [x] Recherche effacée : les bibliothèques repliées avant le sont encore (RG-561).
- [x] Base à jour, périmée, puis absente (RG-557).
- [x] Contraste et taille minimale, dans les deux thèmes et les deux langues (RG-515, RG-551, RG-556).
- [x] À la main : **mon essai décide si l'évolution est gardée.**

## Livraisons

Comme pour les évolutions précédentes : le visuel d'abord, pour l'essayer vite.

| Livraison | Contenu | Statut |
|---|---|---|
| **1** | Le visuel seulement : le détail et la liste. La recherche n'y est pas encore | Fait, essayé sous Windows |
| **2** | Une fois le visuel validé : recherche, titres allégés, cas particuliers, sélection et clavier, gros résultats, tests, et code remis au propre | Fait, essayé sous Windows |

## Conséquences

- Le détail reste un seul texte, pour sélectionner d'une ligne à l'autre. Les cartes sont dessinées derrière lui. Pour aligner les versions à droite, chaque ligne est mise en page à part, puis assemblée aux autres : egui le permet, mais c'est à confirmer dans la livraison 1.
- Le trait des boutons du filtre est dessiné par-dessus le bouton actuel : aucun nouveau composant.
- Les couleurs des gravités s'ajoutent aux deux thèmes.
- La barre et les cadres viennent de `ui/components/card.rs`, déjà commun au JWT et à Ansible Vault.
- Aucune nouvelle dépendance.
- Les scans et les résultats gardés ne changent pas.
