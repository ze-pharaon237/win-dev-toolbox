# Le format `.ngbmd` d'une note

Ce document décrit tout ce que peut contenir le fichier d'une note du bloc-notes de NgBlays - Dev ToolBox. Il se suffit à lui-même : il peut être donné seul à une personne ou à un modèle, avec un texte à convertir.

`.ngbmd` veut dire « NgBlays Markdown » : du Markdown, avec quelques balises pour ce qu'il n'a pas (accordéons, couleurs, surlignage, tailles, souligné).

> **Ne pas confondre avec ce qui se tape dans l'appli.** Dans un fichier, `>> ` ne crée pas d'accordéon, `[] ` ne crée pas de tâche et `# ` ne crée pas de titre. Ces raccourcis de frappe sont dans le [guide de saisie](saisie.md), et ils n'ont aucun effet ici.

## L'essentiel

| Pour obtenir | Écrire dans le fichier | Ne pas écrire |
|---|---|---|
| Accordéon ouvert | `<details open><summary>Titre</summary>` … `</details>` | `>> Titre` |
| Accordéon replié | `<details><summary>Titre</summary>` … `</details>` | |
| Accordéon d'un jour | `<details open date=2026-12-23><summary>Mercredi 23 décembre 2026</summary>` … `</details>` | |
| Titre | `<s:h1>Titre</s>` | `# Titre` |
| Tâche à faire | `- [ ] texte` | `[] texte` |
| Tâche faite | `- [x] texte` | `[x] texte`, `- [X] texte` |
| Puce | `- texte` | `* texte`, `+ texte` |
| Citation | `> texte` | `>texte` |
| Gras | `**texte**` | `__texte__` |
| Italique | `*texte*` | `_texte_` |
| Souligné | `<u>texte</u>` | |
| Barré | `~~texte~~` | |
| Code dans le texte | `` `texte` `` | |
| Lien | `[texte](https://exemple.fr)` | |
| Couleur | `<c:red>texte</c>` | `<c:rouge>` |
| Surlignage | `<m:yellow>texte</m>` | |

## Un fichier complet

```ngbmd
ngblays-note: 5
name: Journal
---
<details open date=2026-12-23><summary><s:h3>Mercredi 23 décembre 2026</s></summary>
Point avec l'équipe, **à refaire** lundi.
- [x] Envoyer le compte rendu
- [ ] Préparer la démo
  - Vérifier le <c:red>micro</c>
  - Imprimer le plan

<details><summary>Notes de réunion</summary>
> La livraison passe en janvier.
Voir le [suivi](https://exemple.fr/suivi).
</details>
</details>
<details date=2026-12-22><summary><s:h3>Mardi 22 décembre 2026</s></summary>
Rien à signaler.
</details>
```

## Le fichier

- Texte en UTF-8. Les fins de ligne de Linux et de Windows sont acceptées.
- D'abord l'en-tête, puis une ligne `---`, puis le contenu.
- **Une ligne du fichier donne une ligne de la note.** Une ligne vide reste une ligne vide. Il ne faut pas en ajouter entre deux paragraphes, comme en Markdown, sauf pour en voir une.

### L'en-tête

```text
ngblays-note: 5
name: Journal
---
```

| Ligne | Rôle |
|---|---|
| `ngblays-note: 5` | Obligatoire, et toujours la première. `5` est la version du format à écrire |
| `name: Journal` | Le nom de la note dans la liste |
| `source: note` | Écrite par l'appli seulement, quand le contenu a une erreur pas encore corrigée. Ne pas l'ajouter |
| `source: markdown` | Écrite par l'appli seulement, dans la copie de secours d'un fichier `.md`. Ne pas l'ajouter |
| `encrypted: windows` | Écrite par l'appli seulement : la suite est chiffrée, et illisible sur un autre PC. Ne pas l'ajouter |
| `encrypted: windows-pin` | De même, et Windows Hello (PIN, empreinte ou visage) vérifie l'identité avant d'afficher la note. Ne pas l'ajouter |
| `encrypted: windows-password` | De même, avec le mot de passe du compte Windows. Ne pas l'ajouter |
| `---` | Obligatoire : la fin de l'en-tête |

## Les lignes

Le début d'une ligne donne son type. Chaque marque est suivie d'un espace.

```ngbmd
Une ligne de texte ordinaire
- Une puce
- [ ] Une tâche à faire
- [x] Une tâche faite
> Une citation
```

Tout le reste est du texte, et s'affiche tel quel : listes numérotées (`1. `), tableaux, images, traits `---`, et titres en `#`.

### Placer une ligne sous une autre

Ce qui est sous une **tâche** ou une **puce** a deux espaces de plus par niveau :

```ngbmd
- [ ] Préparer la livraison
  - [ ] Relire les textes
    Seulement la page d'accueil
  - [x] Mettre à jour la version
- Autre sujet
  > Une citation sous cette puce
```

- Deux espaces exactement, jamais de tabulation.
- Un texte, une citation ou un bloc de code ne contient rien : sous eux, un retrait de plus n'a pas de sens.
- Dix niveaux au plus, accordéons compris.

## Les accordéons

Un titre qui se replie, avec un contenu :

```ngbmd
<details open><summary>Courses</summary>
- pommes
- poires
</details>
```

| Partie | Rôle |
|---|---|
| `<details` … `>` | Ouvre l'accordéon |
| `open` | Facultatif : affiché ouvert. Sans lui, il est replié |
| `date=2026-12-23` | Facultatif : c'est l'accordéon de ce jour. Année, mois, jour |
| `<summary>` … `</summary>` | Le titre, sur la même ligne que `<details>`. Il peut être mis en forme |
| `</details>` | Ferme l'accordéon, seul sur sa ligne |

Règles :

- `<details>`, `<summary>`, le titre et `</summary>` sont **sur une seule ligne**, sans rien après.
- **Le contenu d'un accordéon n'a pas de retrait.** C'est `</details>` qui marque sa fin. Ce qui est sous une puce ou une tâche y prend deux espaces, comme ailleurs.
- Chaque `<details>` a son `</details>`.
- `open` et `date=` sont les seuls mots acceptés, séparés par un espace, sans guillemets.

Un accordéon dans un autre, puis un accordéon sous une puce :

```ngbmd
<details open><summary>Projet</summary>
<details><summary>Semaine 1</summary>
Cadrage.
</details>
<details><summary>Semaine 2</summary>
- Développement
  <details><summary>Détail</summary>
Dans « Détail », le retrait repart de zéro.
  </details>
</details>
</details>
```

### Les jours d'un journal

Le bouton « Aujourd'hui » crée un accordéon avec `date=`. C'est cette date que l'appli cherche, pas le titre. Pour un journal :

- une seule fois chaque date ;
- l'accordéon au premier niveau, pas dans un autre ;
- un titre libre. L'appli écrit la date en toutes lettres, en taille `H3` : `<s:h3>Mercredi 23 décembre 2026</s>`.

Si une date est inconnue ou incomplète, faire un accordéon ordinaire, sans `date=`.

## La mise en forme d'un texte

Elle marche dans un texte, une tâche, une puce, une citation et un titre d'accordéon. **Elle se ferme toujours sur la même ligne.**

```ngbmd
**gras**, *italique*, ***gras et italique***, <u>souligné</u>, ~~barré~~ et `code`
<c:green>**gras et vert**</c>, puis <m:yellow>surligné</m>
<s:h1>Un titre</s>
<s:small>Une remarque en petit</s>
- [ ] Une tâche <c:orange>urgente</c>
```

### Couleur du texte : `<c:…>` … `</c>`

| Valeur | Couleur |
|---|---|
| `red` | Rouge |
| `orange` | Orange |
| `green` | Vert |
| `blue` | Bleu |
| `gray` | Gris |

### Surlignage : `<m:…>` … `</m>`

| Valeur | Couleur |
|---|---|
| `yellow` | Jaune |
| `green` | Vert |
| `blue` | Bleu |
| `red` | Rouge |

### Taille : `<s:…>` … `</s>`

| Valeur | Taille |
|---|---|
| `h1` | Titre 1, le plus grand |
| `h2` | Titre 2 |
| `h3` | Titre 3 |
| `h4` | Titre 4 |
| `h5` | Titre 5, un peu plus petit que le texte |
| `h6` | Titre 6 |
| `small` | Petit |

Un titre est une ligne de texte **entièrement** dans une taille `h1` à `h6`. Sans balise, la taille est normale.

### Liens

```ngbmd
Voir la [documentation](https://exemple.fr/guide) avant lundi
```

L'adresse commence par `http://` ou `https://`, sans espace. Sinon, tout reste du texte. Une parenthèse seule dans l'adresse s'écrit `\(` ou `\)`.

## Les blocs de code

````ngbmd
```python tab=4 lines=20
def bonjour():
    print("**pas en gras ici**")
```
````

- Trois accents graves ouvrent le bloc, les mêmes le ferment, seuls sur leur ligne. Si le code en contient au début d'une ligne, en mettre un de plus des deux côtés.
- Le code est écrit **tel quel** : aucune marque n'y agit, aucun `\` à ajouter.
- Sous une puce ou une tâche, seules les lignes d'accents graves prennent le retrait. Le code n'en prend pas :

````ngbmd
- Lancer la commande
  ```shell
ls -la
  ```
````

Après les accents graves, tout est facultatif, séparé par un espace :

| Mot | Rôle | Valeurs |
|---|---|---|
| Le langage | Colore le code. Sans lui, c'est du texte brut | Voir la liste ci-dessous |
| `tab=` | Ce que fait la touche `Tab`. Sans lui, 4 espaces | `1`, `2`, `3`, `4`, `8`, `tab` |
| `lines=` | Lignes affichées avant de défiler. Sans lui, le choix des réglages | `3`, `5`, `10`, `20`, `30`, `50`, `100` |
| `reduce=yes` | Un bloc affiché en entier se réduit quand le curseur en sort | `yes` |

Langages : `batch`, `c`, `cpp`, `csharp`, `css`, `diff`, `go`, `groovy`, `html`, `java`, `javascript`, `json`, `makefile`, `markdown`, `php`, `properties`, `python`, `ruby`, `rust`, `shell`, `sql`, `typescript`, `xml`, `yaml`. Un autre nom est gardé, sans couleurs.

## Garder un caractère tel quel

Un `\` devant un caractère lui retire son sens. Il ne s'affiche pas.

| Dans le texte d'origine | À écrire | Sinon |
|---|---|---|
| `2 * 3` | `2 \* 3` | L'astérisque disparaît, et la suite passe en italique |
| Un accent grave seul | `` \` `` | La suite passe en code |
| `~~` | `\~\~` | La suite est barrée |
| `- ` ou `> ` au début d'un texte ordinaire | `\- ` ou `\> ` | La ligne devient une puce ou une citation |
| Une balise de ce document, à afficher | `\<u>`, `\</details>` | Elle agit |
| `\\serveur\partage` | `\\\\serveur\partage` | Un `\` est perdu |

- **`*` et l'accent grave sont les deux à surveiller** : ils agissent partout, même entourés d'espaces, et même dans du `code` en ligne.
- Rien à faire pour `#`, `_`, `~` seul, `<` devant autre chose qu'une balise d'ici, ni pour `C:\temp`.
- Les balises HTML que ce document ne cite pas, comme `<div>` ou `<br>`, s'affichent telles quelles.

```ngbmd
Le prix est de 2 \* 3 euros, dans le fichier mon_fichier_final
\- cette ligne n'est pas une puce
```

## Les erreurs

Avec une de ces erreurs, l'appli montre le code source de la note et la ligne à corriger :

| Erreur | Exemple |
|---|---|
| Accordéon jamais fermé | `</details>` manque |
| `</details>` en trop | Il n'y a rien à fermer |
| Accordéon sans titre, ou titre sur une autre ligne | `<details>` seul sur sa ligne |
| Titre pas fermé | `</summary>` manque au bout de la ligne |
| Date impossible | `date=2026-02-30`, `date=23/12/2026` |
| Mot inconnu dans `<details` | `<details class="x">` |
| Valeur inconnue | `<c:rouge>`, `<s:h7>` |
| Balise pas fermée sur sa ligne | `<c:red>texte` |
| Balise fermée sans être ouverte | `texte</c>` |
| Bloc de code jamais fermé | Les derniers accents graves manquent |

Un `**`, un `*`, un `~~` ou un accent grave jamais fermé n'est pas signalé : il agit jusqu'à la fin de la ligne.

## Convertir un texte existant

Consignes pour la personne ou le modèle qui convertit, par exemple, un ancien journal :

1. Garder tout le texte, dans le même ordre, sans résumer ni corriger.
2. N'utiliser que les syntaxes de ce document. En cas de doute, laisser du texte ordinaire.
3. Faire de chaque jour un accordéon avec `date=`, au premier niveau.
4. Transformer les titres en `<s:h1>` à `<s:h6>`, ou en accordéons s'ils ont un contenu à replier.
5. Garder une ligne par ligne d'origine, et seulement les lignes vides utiles.
6. Mettre un `\` devant chaque `*` et chaque accent grave qui n'est pas une mise en forme, sauf dans un bloc de code.
7. Rendre le résultat comme un texte brut, sans commentaire avant ni après.

Exemple de texte d'origine :

```text
23/12/2026
# Matin
[] appeler Paul
* fichier *.log trop gros
IMPORTANT : sauvegarder

22/12
rien
```

Résultat, si l'année est connue :

```ngbmd
<details open date=2026-12-23><summary><s:h3>Mercredi 23 décembre 2026</s></summary>
<s:h1>Matin</s>
- [ ] appeler Paul
- fichier \*.log trop gros
**IMPORTANT** : sauvegarder
</details>
<details date=2026-12-22><summary><s:h3>Mardi 22 décembre 2026</s></summary>
rien
</details>
```

À vérifier avant de rendre le résultat :

- autant de `<details` que de `</details>` ;
- chaque `<summary>` et son `</summary>` sur la ligne de `<details>` ;
- chaque balise `<c:…>`, `<m:…>`, `<s:…>` et `<u>` fermée sur sa ligne ;
- aucune date en double ;
- aucun `>> `, `[] ` ni `# ` au début d'une ligne.

## Mettre le résultat dans l'appli

Deux façons :

- **Par un fichier :** enregistrer le résultat avec l'extension `.ngbmd`, puis l'ouvrir avec le bouton « Ouvrir », ou le déposer sur la note. L'appli en importe une copie. Son nom est celui de l'en-tête, ou celui du fichier si l'en-tête n'en donne pas ou s'il manque.
- **Par un collage :** coller le résultat dans une note, avec ou sans l'en-tête. Sans en-tête, l'appli reconnaît ce format s'il contient au moins un accordéon.

En cas d'erreur, le fichier s'ouvre dans son code source, avec la ligne à corriger. Un texte collé reste tel quel, et un message donne la ligne.

## Versions du format

L'appli lit toutes les versions, et écrit la dernière.

| Version | Ce qui a changé |
|---|---|
| 1 | La première. `> ` y était du texte |
| 2 | Les citations. Les tailles n'étaient que `<s:title>` (`h1`) et `<s:large>` (`h2`), encore lues |
| 3 | Les tailles `h1` à `h6` |
| 4 | Réservée aux notes chiffrées |
| 5 | La taille du titre d'un accordéon du jour est écrite dans le fichier |
