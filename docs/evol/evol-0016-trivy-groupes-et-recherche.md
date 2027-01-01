# evol-0016 : Trivy, grouper les projets et chercher dans la liste

**Date :** 2027-01-01
**Concerne :** Trivy, la liste des projets : F-88 et F-89, nouvelles. Complète RG-262, RG-264, RG-268, RG-277 et RG-556.
**Statut :** fait (0.38.0), essayé sous Windows.

## Pourquoi

Après le scan de plusieurs dossiers, la liste est longue. Les modules d'un même projet sont dans des cartes séparées, et rien ne permet d'aller droit à un fichier.

## Les groupes

| N° | Règle ajoutée |
|---|---|
| **F-88** | Grouper les projets qui sont dans le même dossier |
| **RG-653** | À partir de deux projets dans le même dossier, une seule carte les réunit, avec le nom de ce dossier pour titre. Ce nom n'est pas répété sur leurs lignes. Il n'y a qu'un niveau de groupe. Un projet de plusieurs lignes garde son accordéon, à l'intérieur |
| **RG-654** | Un fichier placé directement dans le dossier du groupe en fait partie, et vient en premier, sans nom de dossier. Un seul autre projet suffit alors à former le groupe |
| **RG-655** | Le titre montre le nombre de fichiers, la taille et la pire gravité de ses lignes. Ses trois boutons portent sur toutes ses lignes. La confirmation de suppression parle du groupe et donne le nombre de fichiers |
| **RG-656** | Un groupe replié le reste à la réouverture, et après la suppression d'une ligne. Replier un groupe ne change pas ses projets. Une liste de la 0.37.0 se relit sans changement |
| **RG-657** | Deux groupes du même nom montrent leur chemin, comme deux projets (RG-264) |
| **RG-664** | Les titres qui se replient, groupe ou projet, sont en gras, comme les dossiers d'un projet seul dans sa carte. Dans un groupe, une ligne de fichier écrit ses dossiers sans gras |

## La recherche

| N° | Règle ajoutée |
|---|---|
| **F-89** | Chercher dans la liste des projets |
| **RG-658** | Un champ « Rechercher » est dans la barre du haut, après le tag, dès que la liste a une ligne. `Ctrl` + `F` y place le curseur et `Échap` l'efface |
| **RG-659** | La recherche garde les lignes dont le chemin affiché ou le tag contient le texte, sans tenir compte des majuscules. Le chemin affiché va du premier dossier au fichier, et s'écrit avec ou sans espaces : « dossier/module » trouve « dossier / module ». Le nom d'un groupe garde donc tout le groupe. Ce qui est trouvé est surligné |
| **RG-660** | Pendant une recherche, les groupes et les projets trouvés sont dépliés. Effacée, chacun revient comme avant |
| **RG-661** | « Tout rescanner », « Tout mettre à jour » et « Tout supprimer » portent sur toute la liste. Pendant une recherche, ils ne portent que sur les lignes affichées, et leur nombre est écrit sur le bouton : « Tout rescanner (3) ». Les boutons d'un groupe et d'un projet suivent la même règle. Une ligne cachée n'est jamais supprimée, et la confirmation donne le nombre de fichiers |
| **RG-662** | Si rien ne correspond, la liste affiche « Aucun fichier ne correspond » |
| **RG-663** | La recherche reste quand un résultat est ouvert puis refermé. Le scan de nouveaux fichiers l'efface, pour qu'ils soient visibles. Elle n'est pas gardée à la fermeture |

## Hors périmètre

- Chercher une bibliothèque ou une CVE dans tous les projets : il faudrait lire tous les résultats gardés.
- Plusieurs niveaux de groupes.

## Critères d'acceptation

- [x] Deux projets du même dossier sont groupés, un projet seul ne l'est pas (RG-653).
- [x] Un fichier à la racine du dossier rejoint le groupe (RG-654).
- [x] Les boutons du titre portent sur toutes les lignes du groupe (RG-655).
- [x] Un groupe replié le reste après une suppression et une réouverture. Une liste de la 0.37.0 se relit (RG-656).
- [x] La recherche trouve un dossier, un fichier et un tag, et déplie ce qu'elle trouve, puis tout revient (RG-659, RG-660).
- [x] « Tout supprimer (1) » pendant une recherche ne supprime que la ligne affichée. Sans recherche, le bouton n'a pas de nombre (RG-661).
- [x] À la taille minimale de la fenêtre, rien ne se chevauche, dans les deux langues.
- [x] À la main : la liste réelle, avec des groupes et une recherche.

## Conséquences

- La barre du haut a un champ de plus : les trois boutons de droite passent plus tôt en icônes (RG-556).
- Aucune nouvelle dépendance. La recherche dans un résultat (RG-553) ne change pas.
