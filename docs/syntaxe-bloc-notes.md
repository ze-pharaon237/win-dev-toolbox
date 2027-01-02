# Bloc-notes : les syntaxes et les gestes

Taper une de ces marques met le texte en forme dès qu'elle est fermée, et la marque disparaît. `Ctrl` + `Z` juste après rend les caractères tapés. Tout ce qui suit s'affiche aussi dans l'outil, avec le bouton « ? ».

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

## Au début d'une ligne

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

## Quand rien ne change

- La marque doit toucher le mot, et suivre un espace, une ponctuation ou le début de la ligne. `2 * 3 * 4`, `a*b*c`, `rm *.log *.txt` et `#3` restent intacts.
- Un `\` juste avant une marque l'empêche d'agir, puis disparaît : `\**mot**` donne `**mot**`, et `\# 3` donne `# 3`. Ailleurs, comme dans `C:\temp`, il reste.
- Rien n'est converti dans un bloc de code ni à l'intérieur d'une adresse.
- Un réglage désactive toute la mise en forme pendant la frappe.

## Au collage

- Un texte collé en Markdown est mis en forme aussitôt. `Ctrl` + `Z` juste après rend le texte brut, et `Ctrl` + `Maj` + `V` colle sans rien changer.
- De `# ` à `###### `, la ligne prend la taille `H1` à `H6`. Un titre ne met pas en gras.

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
| Fichier .md ou .txt déposé sur la note | L'ouvrir, comme avec le bouton « Ouvrir » |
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
