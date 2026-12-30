# 0044 : ouvrir un fichier `.md` ou `.txt`

**Date :** 2026-12-30
**Change :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) : F-78 passe de « Plus tard » à la livraison 4.
**Change aussi :** la règle du projet « aucune écriture hors du dossier de l'appli, sauf un export demandé ». Un fichier que je choisis de modifier sur place s'y ajoute.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-443** | « Ouvrir », en haut du panneau des notes, fait choisir un fichier `.md`, `.markdown` ou `.txt`. L'appli demande ensuite : importer une copie, au départ, ou modifier le fichier lui-même. Un fichier déjà ouvert s'affiche sans question |
| **RG-444** | La copie est une nouvelle note, au nom du fichier. Le Markdown y est mis en forme comme au collage (RG-440). L'original n'est jamais modifié |
| **RG-445** | Un fichier modifié sur place a sa ligne dans la liste et son onglet, et s'enregistre tout seul comme une note (RG-356, RG-358). Une ligne que je ne touche pas est réécrite telle quelle, avec sa fin de ligne |
| **RG-446** | Dans un `.md` modifié sur place, ce que le Markdown n'a pas est grisé : couleurs, surlignage, taille, accordéon, « Aujourd'hui ». `# ` et `## ` marchent. Un `.txt` s'affiche en texte brut, sans aucune mise en forme |
| **RG-447** | Un tel fichier ne se renomme pas dans l'appli. « Retirer de la liste » remplace « Supprimer » : le fichier reste où il est. « Dupliquer » en fait une note |
| **RG-448** | Un fichier qui n'est pas du texte en UTF-8 n'est pas ouvert. Un fichier sur le réseau peut seulement être importé : l'appli n'attend jamais le réseau pour s'ouvrir |

## Comment un `.md` reste intact

- L'appli garde le texte du fichier tel qu'elle l'a lu. À l'enregistrement, chaque ligne inchangée reprend son texte d'origine.
- Une ligne modifiée garde sa marque : `*`, `+` ou `-` pour une puce, `>`, les `#` d'un titre. Le reste de cette ligne est réécrit : `__gras__` y devient `**gras**`.
- Ce que l'appli n'affiche pas mis en forme reste du texte, donc intact : tableaux, listes numérotées, images, HTML.
- Le fichier est écrit à côté, puis renommé : après une coupure, l'ancien ou le nouveau est là, entier.

## Conséquences

- `index.json` retient le chemin de ces fichiers. Le journal ne l'écrit jamais.
- **Limite :** un lecteur réseau qui a une lettre, comme `Z:`, n'est pas reconnu comme tel.
- **Limite :** si le dossier de l'appli n'est pas modifiable, « Ouvrir » est grisé.
- **Limite :** un fichier déplacé ou supprimé reste dans la liste, comme illisible, jusqu'à ce que je le retire.
