# evol-0005 : les six titres du Markdown

**Date :** 2026-12-30
**Concerne :** le bloc-notes. Remplace les tailles de RG-331, les marques `# ` et `## ` de RG-390, la phrase de RG-440 sur les titres, et la perte des tailles dans l'export `.md` (RG-367).
**Statut :** proposé.

## Pourquoi

« Titre » et « Grand » ne disent pas à quoi ils correspondent en Markdown. Et de `###` à `######`, un titre devient une simple ligne en gras : son niveau est perdu.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-517** | Le menu des tailles va du plus grand au plus petit : `H1`, `H2`, `H3`, `H4`, « Normal », `H6`, « Petit ». `H1` remplace « Titre » et `H2` remplace « Grand ». « Normal » est à la place de `H5`, qui a la même taille : il sert de repère. « Petit » n'existe pas en Markdown, et reste propre à l'appli |
| **RG-518** | En début de ligne, `# ` à `###### ` donnent `H1` à `H6`, pendant la frappe comme au collage. `Ctrl` + `Z` juste après rend les caractères tapés |
| **RG-519** | Un titre est toujours affiché en gras. Le niveau se distingue par la taille |
| **RG-520** | Dans un `.md` modifié sur place, `###` à `######` s'affichent comme des titres et gardent leur niveau à l'enregistrement. Une ligne non modifiée reste identique (RG-445) |
| **RG-537** | `##### ` donne toujours un titre de niveau 5, en gras et à la taille normale. Le menu y montre « Normal ». Choisir « Normal » en fait un texte ordinaire |
| **RG-538** | Dans un export `.md`, une ligne entièrement en `H1` à `H6` garde ses `#`. Une taille posée sur une partie de la ligne est perdue, comme avant, et la fenêtre d'export le dit |
| **RG-521** | Une note déjà écrite s'ouvre normalement : « Titre » y devient `H1`, et « Grand » `H2` |

| Taille | H1 | H2 | H3 | H4 | H5 | H6 | Normal | Petit |
|---|---|---|---|---|---|---|---|---|
| Points | 24 | 21 | 19 | 17 | 15 | 13 | 15 | 12 |
| Aujourd'hui | 22 | 18 | gras | gras | gras | gras | 15 | 12 |

## Critères d'acceptation

- [ ] Les six marques tapées, annulées, collées, protégées par `\`, et dans un bloc de code (RG-518).
- [ ] Menu au clavier et à la souris, dans un texte, une tâche, une puce et un titre d'accordéon (RG-517, RG-519).
- [ ] `.md` avec les six niveaux : non modifié, il reste identique. Un titre modifié garde ses `#` (RG-520).
- [ ] Note en version 2 avec les deux anciennes tailles : relue, puis enregistrée au nouveau format (RG-521).
- [ ] `##### ` : niveau gardé à l'enregistrement, « Normal » dans le menu, puis texte ordinaire si je le choisis (RG-537).
- [ ] Export `.md` d'une ligne entière et d'une partie de ligne, dans et hors d'un accordéon (RG-538).
- [ ] Notes au hasard écrites puis relues à l'identique (RG-377).
- [ ] Aide « ? » et `docs/syntaxe-bloc-notes.md` à jour.

## Conséquences

- Dans un export `.md`, les accordéons deviennent déjà des titres : les deux sortes de titres y sont mélangées.
- Le format `.note` passe en version 3. Les versions précédentes de l'appli refusent une telle note, sans la modifier.
- Les titres des notes existantes seront un peu plus grands, et en gras.
- Une ligne `###` collée avant cette évolution reste une ligne en gras : son niveau n'a pas été gardé.
