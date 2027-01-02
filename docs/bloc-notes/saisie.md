# Bloc-notes : écrire dans l'appli

Ce guide explique ce qui se tape **dans l'appli**, et à quoi servent ses boutons. L'essentiel s'affiche aussi dans l'outil, avec le bouton « ? ».

> **Pas pour préparer un fichier.** Les marques de ce guide, comme `>> ` ou `[] `, n'existent que pendant la frappe : l'appli les remplace aussitôt. Pour écrire une note hors de l'appli, ou la faire écrire par un modèle, il faut le [format `.ngbmd`](format-ngbmd.md).

Taper une marque met le texte en forme dès qu'elle est fermée, et la marque disparaît. `Ctrl` + `Z` juste après rend les caractères tapés.

## Autour d'un texte

| Saisie | Résultat |
|---|---|
| `**texte**` | Gras |
| `*texte*` | Italique |
| `***texte***` | Gras et italique |
| `__texte__` | Gras |
| `_texte_` | Italique |
| `___texte___` | Gras et italique |
| `<u>texte</u>` | Souligné |
| `~~texte~~` | Barré |
| `` `texte` `` | Code dans le texte |
| `[texte](https://…)` | Lien |

Une adresse `http://` ou `https://` devient aussi un lien, quand on tape une espace ou `Entrée` juste après, ou quand on la colle. `Ctrl` + `Z` ne retire que le lien.

Exemple : taper `Livrer **avant midi** au plus tard` donne « Livrer **avant midi** au plus tard ».

## Au début d'une ligne

La marque se tape au tout début d'une ligne de texte, suivie d'un espace. Seul le bloc de code n'en demande pas.

| Saisie | Résultat |
|---|---|
| `# texte` | Titre `H1` |
| `## texte` | Titre `H2` |
| `### texte` | Titre `H3` |
| `#### texte` | Titre `H4` |
| `##### texte` | Titre `H5` |
| `###### texte` | Titre `H6` |
| `[] texte` | Tâche |
| `- texte` | Puce |
| `> texte` | Citation |
| `>> texte` | Accordéon |
| ```` ``` ```` | Bloc de code |

| Pour obtenir | Taper |
|---|---|
| Une tâche à cocher | `[] Appeler le support`. La case se coche d'un clic |
| Une sous-tâche | Des espaces avant `[] `, deux par niveau : `  [] Trouver le numéro`. Elle se place au plus un niveau sous la ligne du dessus |
| Une tâche après coup | `[]` à la fin de la ligne, après un espace, puis `Entrée` : `Acheter du pain []`. La case passe au début |
| Une liste | `- pommes`, `Entrée`, `poires`. `Entrée` sur une puce vide arrête la liste |
| Une sous-liste | `Tab` au début de la puce, et `Maj` + `Tab` pour remonter |
| Une citation | `> Ce qui a été dit`. `Entrée` la continue |
| Un accordéon | `>> Réunion`, puis `Entrée` : la ligne suivante est dedans. `Maj` + `Tab` pour en sortir |
| Un bloc de code | Trois accents graves : le bloc s'ouvre aussitôt. Le langage se choisit en haut du bloc. `Entrée` deux fois de suite en sort |
| Un titre | `## Semaine 12` |

## Les boutons

Chaque bouton a un raccourci : `Alt` et une lettre. `Alt` maintenue affiche les lettres.

| Bouton | Ce qu'il fait |
|---|---|
| **Aujourd'hui** | Crée l'accordéon du jour, et y place le curseur. Son titre est la date, comme « Mercredi 23 décembre 2026 », et il se crée à l'endroit du curseur, toujours au premier niveau : à la place d'une ligne vide, ou juste après l'accordéon, la tâche ou la ligne où se trouve le curseur. Si la note n'a pas été touchée depuis son ouverture, il se crée à la fin. S'il existe déjà, il s'ouvre et le curseur va à la fin : deux clics n'en créent pas deux. L'appli le reconnaît à sa date, même renommé ou déplacé. Sans aucune note, il crée d'abord « Journal » |
| **Sa flèche** | La même chose pour hier, demain ou une date choisie. Les jours ne sont jamais triés tout seuls : ils restent là où ils ont été créés |
| **Ranger les jours** | Remet les accordéons du jour dans l'ordre de leur date, du plus ancien au plus récent ou l'inverse : dans toute la note, au-dessus ou en dessous du curseur, ou dans la sélection. La fenêtre dit d'abord combien changeront de place. Seuls les accordéons datés du premier niveau bougent, avec leur contenu. Ce qui est écrit entre eux reste à sa place, et la fenêtre en donne la liste avec le numéro de ligne : un clic y mène. `Ctrl` + `Z` annule tout |
| **Taille** | Passe le texte choisi de `H1` à `H6`, « Normal » ou « Petit » |
| **Gras, italique, souligné, barré, code** | Met ou retire cette mise en forme, sur la sélection ou pour la suite de la frappe |
| **Couleur, surlignage** | Applique le dernier choix. La flèche ouvre la liste |
| **Accordéon** | Crée un accordéon à l'endroit du curseur : à la place d'une ligne vide, sinon juste après. Il n'a pas de date |
| **Tâche, puce, citation** | Change la ligne, ou la remet en texte |
| **Bloc de code** | Crée un bloc. Sa flèche choisit le langage |
| **Lien** | Met une adresse sur le texte choisi |
| **À faire** | Affiche seulement les tâches de la note |
| **Code source** | Montre la note telle qu'elle est écrite dans son fichier, et permet de la modifier ou d'y coller une note au [format `.ngbmd`](format-ngbmd.md) |
| **Ouvrir** | Importe un fichier `.md` ou `.txt`, ou le modifie sur place. Un fichier [`.ngbmd`](format-ngbmd.md) est toujours importé en copie, avec le nom écrit dans son en-tête |
| **Exporter** | Enregistre la note, ou la sélection, en `.md`, `.txt` ou `.json` |

Un accordéon du jour n'est différent d'un accordéon ordinaire que par sa date. L'aspect de départ des deux se change dans Réglages > Bloc-notes > Styles.

## Quand rien ne change

- La marque doit toucher le mot, et suivre un espace, une ponctuation ou le début de la ligne. `2 * 3 * 4`, `a*b*c`, `rm *.log *.txt` et `#3` restent intacts.
- Un `\` juste avant une marque l'empêche d'agir, puis disparaît : `\**mot**` donne `**mot**`, et `\# 3` donne `# 3`. Ailleurs, comme dans `C:\temp`, il reste.
- `[]` au milieu d'une phrase reste du texte, et `int[]` aussi, même à la fin. Une ligne comme `x = []`, hors d'un bloc de code, devient une tâche avec `Entrée` : `Ctrl` + `Z` la rend.
- Rien n'est converti dans un bloc de code ni à l'intérieur d'une adresse.
- Un réglage désactive toute la mise en forme pendant la frappe.

## Au collage

- Un texte collé en Markdown est mis en forme aussitôt. `Ctrl` + `Z` juste après rend le texte brut, et `Ctrl` + `Maj` + `V` colle sans rien changer.
- De `# ` à `###### `, la ligne prend la taille `H1` à `H6`. Un titre ne met pas en gras.
- Le collage lit du Markdown courant : une tâche s'y écrit `- [ ] texte`, et `>> texte` y est une citation, pas un accordéon. `[] ` au début d'une ligne et `[]` à la fin y sont aussi des tâches, comme à la frappe.
- Un texte au [format `.ngbmd`](format-ngbmd.md) est reconnu à son en-tête ou à ses accordéons : il arrive avec ses couleurs et ses accordéons. S'il contient une erreur, il est collé tel quel, et un message donne la ligne.

## Dans un bloc de code

- `Tab` avance jusqu'au retrait suivant, et `Retour arrière` efface ce retrait d'un coup. Sa taille se choisit en haut du bloc : 1, 2, 3, 4 ou 8 espaces, ou une vraie tabulation.
- « Formater » remet en page un bloc JSON. Un JSON incorrect n'est pas modifié.

## Clavier et souris

Ce qu'on ne devine pas en regardant l'écran. `Alt` est la touche par défaut.

| Geste | Effet |
|---|---|
| Tab | Placer la ligne dans celle du dessus |
| Maj + Tab | Remonter d'un niveau, par exemple pour sortir d'un accordéon |
| Entrée, deux fois de suite | Arrêter une liste, ou sortir d'un bloc de code |
| Retour arrière, au début d'une ligne | Retirer sa case, sa puce, sa barre ou sa flèche |
| Alt + flèche du haut ou du bas | Déplacer la ligne ou l'accordéon du curseur |
| Clic sous la note | Écrire sous le dernier accordéon |
| Souris sur le titre d'un accordéon | Afficher ses boutons : monter, descendre, supprimer |
| Alt, maintenue | Afficher la lettre de chaque bouton |
| Alt + N | Créer une note |
| Alt + Maj + la lettre | Ouvrir le menu à côté du bouton |
| Flèches, Entrée ou Échap, dans un menu | Parcourir, choisir ou fermer |
| Une lettre, dans un menu | Aller au choix suivant qui commence par elle |
| Bouton de couleur ou de surlignage | Appliquer le dernier choix, ou le retirer s'il est déjà appliqué |
| Clic sur un lien | Copier son adresse |
| Ctrl + Maj + V | Coller en texte brut |
| Ctrl + S | Enregistrer la note immédiatement |
| Ctrl + molette, ou Ctrl + + et Ctrl + - | Zoomer dans la note. Ctrl + 0 revient à 100 % |
| Fichier .md, .txt ou .ngbmd déposé sur la note | L'ouvrir, comme avec le bouton « Ouvrir » |
| Clic sur « à faire » | Afficher seulement les tâches. Un clic sur l'une d'elles y mène |
| Échap | Revenir à la note, depuis les tâches, un bloc agrandi ou la corbeille |
| Double-clic sur le nom d'une note | La renommer, dans la liste |
| Clic droit sur une note de la liste | Renommer, dupliquer, exporter, épingler ou supprimer |
| Note déplacée avec la souris dans la liste | Changer l'ordre de son groupe. Les notes épinglées restent en haut |

- Une sélection qui part du dessus d'un accordéon replié et va au bout de son titre prend aussi son contenu caché.
- Ctrl + Z n'annule pas le repli d'un accordéon. Les touches des raccourcis se changent dans les réglages.

## Différence avec le Markdown courant

- Tout le Markdown de cette page a son sens habituel. L'appli y ajoute `[] ` pour une tâche et `>> ` pour un accordéon.
- `__init__`, comme en Python, devient donc gras : `Ctrl` + `Z` rend les caractères tapés, et `\__init__` ou un texte entre accents graves l'évite.
- Les tableaux, les listes numérotées et les images restent du texte.
