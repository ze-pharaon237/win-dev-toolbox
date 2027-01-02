# evol-0029 : des tâches plus faciles à saisir, et importer une note `.ngbmd`

**Date :** 2027-01-02
**Concerne :** le bloc-notes. Ajoute F-103. Précise RG-336, RG-440 et RG-443.
**Statut :** validé le 2027-01-02, fait (0.44.0) et essayé le même jour.

## Pourquoi

`[] ` ne crée une tâche qu'au tout début d'une ligne. Après quelques espaces, ou au bout d'une phrase, rien ne se passe. Et collé, il reste toujours du texte.

Il n'y a pas non plus de moyen direct de faire entrer une note préparée ailleurs, par exemple un ancien journal converti par un modèle. « Ouvrir » refuse un `.ngbmd`, et son contenu collé s'affiche avec ses balises. Il faut passer par le code source.

## Ce qui change

### La tâche

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-780** | `[] ` crée une tâche au début d'une ligne, même après des espaces. Deux espaces valent un niveau, sans dépasser ce que permet la ligne du dessus (RG-333) |
| **RG-792** | `[]` à la fin d'une ligne, après un espace, en fait aussi une tâche : « Acheter du pain [] » devient « ☐ Acheter du pain », avec la case au début. À la frappe, cela se fait avec `Entrée`, car avant la phrase peut encore continuer |
| **RG-793** | Au milieu d'une phrase, `[]` reste du texte, comme aujourd'hui. `int[]` aussi, même à la fin, car aucun espace ne le précède |
| **RG-794** | Les mêmes règles valent pour chaque ligne d'un texte collé, sauf dans un bloc de code |
| **RG-779** | `Ctrl` + `Z` juste après rend les caractères tapés ou collés. `\[]` n'est jamais converti, et `Ctrl` + `Maj` + `V` colle sans rien changer |

### Le format `.ngbmd`

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-103** | Importer une note `.ngbmd` |
| **RG-781** | « Ouvrir » et le dépôt d'un fichier acceptent un `.ngbmd`. L'appli en importe une copie, avec le nom écrit dans son en-tête, ou celui du fichier. « Modifier le fichier lui-même » n'est pas proposé |
| **RG-782** | Un fichier mal écrit s'ouvre quand même : la note montre son code source, avec l'erreur et sa ligne (RG-465, RG-469). Une note chiffrée sur un autre PC est refusée, avec la raison |
| **RG-783** | Un texte collé dans une note, qui commence par l'en-tête `ngblays-note:` ou contient un accordéon écrit `<details…><summary>`, est lu comme du `.ngbmd`, sans son en-tête. S'il contient une erreur, il est collé tel quel, et un message donne la ligne |

## Critères d'acceptation

- [x] `[] ` au début, puis après 2, 4 et 20 espaces, sous une tâche et sous un texte (RG-780).
- [x] `Acheter du pain []` puis `Entrée`, et `Acheter [] demain`, qui reste du texte (RG-792, RG-793).
- [x] `int[]`, `int[] x`, `\[]` et un bloc de code ne changent pas (RG-793, RG-779).
- [x] Les mêmes lignes, collées ensemble (RG-794).
- [x] `Ctrl` + `Z` rend les caractères d'origine (RG-779).
- [x] `.ngbmd` importé par « Ouvrir » et en le déposant, avec et sans nom, abîmé, chiffré, et d'une version plus récente (RG-781, RG-782).
- [x] L'exemple complet de la doc, importé puis collé, donne la même note (RG-781, RG-783).
- [x] À la main : un ancien journal, converti par un modèle avec la doc du format, puis importé.

## Conséquences

- Le format des notes ne change pas.
- Une ligne de code écrite hors d'un bloc, comme `x = []`, devient une tâche avec `Entrée`. `Ctrl` + `Z` la rend.
- La bulle « ? », le [guide de saisie](../bloc-notes/saisie.md) et la [doc du format](../bloc-notes/format-ngbmd.md) changent avec le code.
- Le texte d'une note vide dit encore « > » pour un accordéon, au lieu de « >> ». Il est corrigé en même temps.
- Aucune nouvelle dépendance. Une seule livraison.
- **Écarté :** convertir `>> ` au collage (RG-777 et RG-778, jamais codées). Il faudrait deviner quelles lignes vont dans l'accordéon. Un `>> ` collé reste une citation, comme aujourd'hui.
