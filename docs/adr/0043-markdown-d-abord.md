# 0043 : le Markdown d'abord, et la citation

**Date :** 2026-12-30
**Change :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (RG-323, RG-328, RG-336, RG-390, RG-391), l'[ADR 0037](0037-precisions-livraison-1-bloc-notes.md) (RG-399) et l'[ADR 0041](0041-precisions-livraison-4-bloc-notes.md) (RG-428).

## Pourquoi

`__texte__` soulignait et `> ` créait un accordéon. En Markdown, ce sont du gras et une citation : un texte venu d'ailleurs changeait de sens. Priorité : ne pas casser le Markdown, et ajouter les commandes de l'appli par-dessus.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-438** | Une citation est un type de ligne, comme une puce : `> ` au début d'une ligne, ou le bouton « Citation » (`G`). Elle a une barre à gauche et un texte plus pâle. `Entrée` la continue. `Entrée` ou `Retour arrière` sur une citation vide l'arrête. Rien ne se range dedans. L'accordéon s'écrit maintenant `>> ` |
| **RG-439** | Pendant la frappe, `__texte__` donne du gras, `_texte_` de l'italique, `___texte___` les deux et `<u>texte</u>` du souligné. RG-391 s'applique : `un_nom` et `nom__de__variable` restent intacts. Dans un `.md`, le souligné est gardé avec `<u>` |
| **RG-440** | Du Markdown collé est mis en forme, sauf dans un bloc de code, au collage en texte brut ou quand RG-395 est désactivé. `Ctrl` + `Z` rend le texte collé tel quel. Les titres `#` et `##` prennent les tailles « titre » et « grand », les suivants deviennent une ligne en gras. Les tableaux, les listes numérotées, les images et le HTML restent du texte |

## Conséquences

- Le format `.note` passe en version 2. Une note en version 1 s'ouvre comme avant : son `>` y était du texte, et le reste (RG-381). La version 0.20.0 refuse une note en version 2, sans la modifier.
- Les notes déjà écrites ne changent pas : le fichier `.note` écrivait déjà le souligné avec `<u>`.
- `__init__` devient gras hors du code. `Ctrl` + `Z`, `\__init__` ou des accents graves l'évitent.
- Le `.json` a un type de plus, `quote`.
