# 0040 : précisions de la livraison 3 du bloc-notes

**Date :** 2026-12-30
**Complète :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (RG-326, RG-340, RG-350 à RG-355, RG-357 à RG-363), l'[ADR 0037](0037-precisions-livraison-1-bloc-notes.md) et l'[ADR 0038](0038-precisions-livraison-2-bloc-notes.md).

## Pourquoi

La fiche place « Corbeille » en bas du panneau sans dire ce qu'un clic affiche. Elle ne donne ni l'ordre des épinglées entre elles, ni l'effet d'« Aujourd'hui » quand des notes existent mais qu'aucun onglet n'est ouvert. Elle ne dit pas non plus ce que deviennent une note illisible ou un dossier non modifiable, maintenant qu'il y a une liste.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-414** | La corbeille s'affiche à la place de la note, comme la vue des tâches, et `Échap` en revient. La dernière supprimée est en haut, avec le nombre de jours avant son effacement. Une note restaurée revient dans la liste, sans onglet ni épingle |
| **RG-415** | Les épinglées gardent l'ordre d'épinglage, comme dans le JWT (RG-163) : la dernière se place en bas du groupe. Elles ne bougent pas pendant que j'écris |
| **RG-416** | Sans aucune note, « Aujourd'hui » (bouton ou raccourci) crée « Journal ». S'il y a des notes mais aucun onglet ouvert, il ne fait rien et n'est pas affiché |
| **RG-417** | Une note illisible reste dans la liste, sous le nom de son fichier. L'ouvrir affiche la raison, sans rien modifier. On peut la supprimer, pas la renommer ni la dupliquer |
| **RG-418** | Si le dossier de l'appli n'est pas modifiable, les notes restent en mémoire, même onglet fermé. L'épingle est grisée, et supprimer demande confirmation, car il n'y a pas de corbeille |
| **RG-419** | Un nouvel onglet se place à la fin. Fermer celui qui est affiché montre son voisin de droite, sinon celui de gauche. Une nouvelle note jamais modifiée disparaît avec son onglet. Une note qui n'a pas pu être enregistrée retrouve le sien |
| **RG-420** | Une note libérée de la mémoire (RG-353) garde son historique d'annulation, tant que son onglet est ouvert (RG-326) |
| **RG-421** | Quand la place manque, la barre de mise en forme passe sur deux lignes. Aucun bouton n'en cache un autre |

Le découpage de la fiche se lit ainsi :

| Sujet | Livraison |
|---|---|
| « Exporter » dans le clic droit, « Chercher partout » dans le panneau | 4, avec leur fonction |
| Durée de la corbeille (RG-363) | 30 jours. Le réglage vient en 4 |
| Bouton des tâches restantes (RG-373) et `Alt` + `N` | 3, à droite des onglets, et avec « Nouvelle » |

## Conséquences

- À la première ouverture, l'outil n'a plus de « Note 1 » toute prête : il propose d'en créer une, ou « Aujourd'hui ».
- Épingles, onglets et dates de suppression sont dans `session/notes/index.json`. S'il manque, les notes sont toutes retrouvées, mais sans épingle, et les 30 jours de la corbeille repartent de zéro.
- La date d'une note est celle de son fichier. La renommer compte donc comme une modification, l'épingler non.
- Avec « Garder ma version » (RG-358), l'autre version apparaît dans la liste.
- La ligne d'une liste et le champ « renommer » du JWT deviennent communs (`ui/components/list_row.rs` et `name_field.rs`).
