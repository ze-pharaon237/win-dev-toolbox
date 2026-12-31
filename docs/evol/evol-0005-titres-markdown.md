# evol-0005 : les titres du Markdown, et l'extension `.ngbmd`

**Date :** 2026-12-30, détaillée le 2026-12-31
**Concerne :** le bloc-notes. Remplace les tailles de RG-331, les marques `# ` et `## ` de RG-390, la phrase de RG-440 sur les titres, celle de RG-446 sur `# ` et `## `, la perte des tailles dans l'export `.md` (RG-367), et l'extension `.note` choisie dans la fiche.
**Statut :** fait (0.30.0), essayé sous Windows.

## Pourquoi

« Titre » et « Grand » ne disent pas à quoi ils correspondent en Markdown. Et de `###` à `######`, un titre devient une simple ligne en gras : son niveau est perdu.

L'extension `.note` est déjà utilisée par d'autres programmes. Comme le format change, c'est le moment d'en prendre une propre à l'appli.

## Ce qui change

### Les titres

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-517** | Le menu des tailles va du plus grand au plus petit : `H1`, `H2`, `H3`, `H4`, « Normal », `H5`, `H6`, « Petit ». `H1` remplace « Titre » et `H2` remplace « Grand ». « Normal » est la taille par défaut, celle du texte ordinaire. « Petit » n'existe pas en Markdown, et reste propre à l'appli |
| **RG-518** | En début de ligne, `# ` à `###### ` donnent `H1` à `H6`, pendant la frappe comme au collage. `Ctrl` + `Z` juste après rend les caractères tapés |
| **RG-519** | Un titre change la taille, et rien d'autre. Le gras s'ajoute à part, comme sur un texte ordinaire |
| **RG-537** | `H5` est un titre à part, un peu plus petit que le texte ordinaire, comme en Markdown. Choisir « Normal » sur un titre en refait un texte ordinaire |
| **RG-520** | Dans un `.md` modifié sur place, `#` à `######` s'affichent à leur taille et gardent leur niveau à l'enregistrement, même si le texte du titre change. Une ligne non modifiée reste identique (RG-445) |
| **RG-538** | Dans un export `.md`, une ligne de texte entièrement en `H1` à `H6` garde ses `#`. Une taille posée sur une partie de la ligne, une puce, une tâche ou une citation est perdue, comme avant, et la fenêtre d'export le dit |
| **RG-521** | Une note déjà écrite s'ouvre normalement : « Titre » y devient `H1`, et « Grand » `H2` |

| Taille | H1 | H2 | H3 | H4 | Normal | H5 | H6 | Petit |
|---|---|---|---|---|---|---|---|---|
| Points | 24 | 21 | 19 | 17 | 15 | 14 | 13 | 12 |
| Aujourd'hui | 22 | 18 | gras | gras | 15 | gras | gras | 12 |

### Le fichier

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-563** | Le fichier d'une note a l'extension `.ngbmd` (NgBlays Markdown), dans la liste, la corbeille et les copies de secours. Son format passe en version 3 |
| **RG-564** | À l'ouverture du bloc-notes, les fichiers `.note` de l'appli sont renommés en `.ngbmd`, sans toucher à leur contenu ni à leur date. Le contenu passe en version 3 au premier changement de la note (RG-381). Seul le dossier des notes de l'appli est concerné |
| **RG-565** | Rien n'est écrasé : si `3.note` et `3.ngbmd` existent tous les deux, l'ancien prend un numéro libre et les deux notes sont dans la liste. Si le renommage échoue, la note s'ouvre depuis son `.note`, et il est retenté à l'ouverture suivante |
| **RG-566** | Quand des notes viennent d'être renommées, une notification dit que les fichiers sont passés à la nouvelle version des notes. Elle ne revient pas aux ouvertures suivantes |

## Critères d'acceptation

- [x] Les six marques tapées, annulées, collées, protégées par `\`, et dans un bloc de code (RG-518).
- [x] Menu au clavier et à la souris, dans un texte, une tâche, une puce et un titre d'accordéon. Aucun titre n'est mis en gras, et « Normal » refait un texte ordinaire (RG-517, RG-519, RG-537).
- [x] `.md` avec les six niveaux : non modifié, il reste identique. Un titre modifié garde ses `#` (RG-520).
- [x] Note en version 2 avec les deux anciennes tailles : relue, puis enregistrée au nouveau format (RG-521).
- [x] Export `.md` d'une ligne entière et d'une partie de ligne, dans et hors d'un accordéon. Export `.json` avec chaque taille (RG-538).
- [x] Notes, corbeille et copies de secours en `.note` : renommées, avec leur contenu, leur date, leurs onglets et leurs épingles (RG-563, RG-564).
- [x] Même numéro dans les deux extensions, puis renommage impossible : aucune note perdue ni écrasée (RG-565).
- [x] Notification après le renommage, et une seule fois (RG-566).
- [x] Notes au hasard écrites puis relues à l'identique (RG-377).
- [x] Aide « ? » et `docs/syntaxe-bloc-notes.md` à jour.
- [x] À la main : mes vraies notes sont toutes là après la mise à jour, puis essai des tailles à l'écran.

## Livraison

Une seule : il y a peu de visuel, l'essentiel est le comportement.

## Conséquences

- **Revenir à une version précédente de l'appli :** elle ne connaît pas `.ngbmd`, et sa liste de notes sera vide. Les fichiers restent dans `session/notes/`, et la nouvelle version les retrouve.
- Dans un export `.md`, les accordéons deviennent déjà des titres : les deux sortes de titres y sont mélangées.
- L'export `.json` écrit `h1` à `h6` à la place de `title` et `large`. Son numéro de version passe à 2.
- Les titres des notes existantes seront un peu plus grands.
- Une ligne `###` collée avant cette évolution reste une ligne en gras : son niveau n'a pas été gardé.
