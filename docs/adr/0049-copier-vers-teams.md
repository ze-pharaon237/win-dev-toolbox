# 0049 : copier vers Teams

**Date :** 2026-12-30
**Complète :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (F-77, RG-327, RG-338).
**Statut :** reporté après la v1. Proposé, pas encore validé : l'essai avec Teams passe avant.

## Pourquoi

Copier ne donne que du texte simple (RG-327). Collée dans Teams, une note perd son gras, ses couleurs et ses liens, et ses tâches deviennent `- [ ] `. Le but est une conversion d'un format à l'autre, par une commande à part. D'autres destinations, comme Jira, pourront s'ajouter plus tard.

F-77 citait aussi Word : il n'est plus visé.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-470** | Un clic droit dans la note propose « Copier vers Teams », grisé sans sélection. `Ctrl` + `C` et « Copier » ne changent pas |
| **RG-471** | La sélection est convertie selon le tableau plus bas. Le contenu d'un accordéon replié est copié aussi (RG-338) |
| **RG-472** | Une sélection prise dans un bloc de code devient un bloc de code dans Teams |
| **RG-473** | Les couleurs copiées sont toujours celles du thème clair, même si l'appli est en sombre. Un texte surligné reçoit aussi une couleur foncée, pour rester lisible dans un Teams en sombre. Le reste du texte prend la couleur et la police de Teams |
| **RG-474** | La copie contient aussi le texte simple de RG-327. Recollée dans le bloc-notes, elle retrouve sa mise en forme |
| **RG-475** | Un message dit « Copié pour Teams ». Si la copie échoue, un message le dit |
| **RG-476** | Au-delà de 1 Mo de texte, la commande est refusée avec un message : un message Teams n'est jamais aussi long |
| **RG-477** | La commande n'existe ni dans le code source, ni dans un fichier `.txt`, ni dans un bloc agrandi |

| Dans la note | Dans Teams |
|---|---|
| Gras, italique, souligné, barré, couleur, surlignage | Pareil |
| Tailles « titre » et « grand » | Titres de Teams. « Petit » devient normal |
| Code dans le texte, lien, citation | Pareil |
| Puce | Vraie liste à puces, avec ses niveaux |
| Tâche | ☐ ou ☑ devant le texte. Terminée, elle est aussi barrée |
| Accordéon | Son titre en gras, puis son contenu en retrait. Rien ne se replie |
| Bloc de code | Bloc de code, retraits gardés, avec son langage si Teams le prend |

**Ce tableau est à confirmer par un essai avant le code :** Teams retire une partie de ce qu'il reçoit.

## Critères d'acceptation

- [ ] Chaque ligne du tableau, imbrications comprises. `<`, `>`, `&` et les guillemets restent du texte (RG-471, RG-472).
- [ ] `Ctrl` + `C` donne exactement la même chose qu'avant (RG-470).
- [ ] Mêmes couleurs depuis le thème clair et le thème sombre (RG-473).
- [ ] Texte simple présent, et mise en forme retrouvée dans le bloc-notes (RG-474).
- [ ] Copie refusée par Windows, et sélection juste sous et juste au-dessus de 1 Mo (RG-475, RG-476).
- [ ] Commande grisée sans sélection, absente là où RG-477 le dit.
- [ ] À la main : la même note d'essai collée dans Teams, en clair et en sombre.

## Conséquences

- Aucune dépendance nouvelle : la bibliothèque du presse-papiers, `arboard`, sait écrire du texte mis en forme avec son texte simple.
- Chaque destination a son propre fichier dans le `domain/` du bloc-notes. Ajouter Jira ne touchera pas à Teams.
