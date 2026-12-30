# Bloc-notes : les syntaxes et les gestes

Taper une de ces marques met le texte en forme dès qu'elle est fermée, et la marque disparaît. `Ctrl` + `Z` juste après rend les caractères tapés. Tout ce qui suit s'affiche aussi dans l'outil, avec le bouton « ? ».

## Autour d'un texte

| Je tape | J'obtiens |
|---|---|
| `**texte**` | Gras |
| `*texte*` | Italique |
| `***texte***` | Gras et italique |
| `__texte__` | Souligné |
| `~~texte~~` | Barré |
| `` `texte` `` | Code dans le texte |

## Au début d'une ligne

| Je tape | J'obtiens |
|---|---|
| `# texte` | Taille « titre » |
| `## texte` | Taille « grand » |
| `[] texte` | Tâche |
| `- texte` | Puce |
| `> texte` | Accordéon |
| ```` ``` ```` | Bloc de code |

## Quand rien ne change

- La marque doit toucher le mot, et suivre un espace, une ponctuation ou le début de la ligne. `2 * 3 * 4`, `a*b*c`, `rm *.log *.txt` et `#3` restent intacts.
- Un `\` juste avant une marque l'empêche d'agir, puis disparaît : `\**mot**` donne `**mot**`, et `\# 3` donne `# 3`. Ailleurs, comme dans `C:\temp`, il reste.
- Un texte collé n'est jamais converti, et rien ne l'est dans un bloc de code.

## Clavier et souris

Ce qu'on ne devine pas en regardant l'écran. `Alt` est la touche par défaut.

| Geste | Effet |
|---|---|
| Tab | Ranger la ligne dans celle du dessus |
| Maj + Tab | Remonter d'un niveau, par exemple pour sortir d'un accordéon |
| Entrée, deux fois de suite | Arrêter une liste, ou sortir d'un bloc de code |
| Retour arrière, au début d'une ligne | Enlever sa case, sa puce ou sa flèche |
| Alt + flèche du haut ou du bas | Déplacer la ligne ou l'accordéon du curseur |
| Clic sous la note | Écrire sous le dernier accordéon |
| Souris sur le titre d'un accordéon | Afficher ses boutons : monter, descendre, supprimer |
| Alt, maintenue | Afficher la lettre de chaque bouton |
| Alt + N | Créer une note |
| Alt + Maj + la lettre | Ouvrir le menu à côté du bouton |
| Flèches, Entrée ou Échap, dans un menu | Parcourir, choisir ou fermer |
| Bouton de couleur ou de surlignage | Remettre le dernier choix, ou l'enlever s'il y est déjà |
| Ctrl + Maj + V | Coller en texte brut |
| Clic sur « à faire » | Voir seulement les tâches. Un clic sur l'une d'elles y mène |
| Échap | Revenir à la note, depuis les tâches, un bloc agrandi ou la corbeille |
| Double-clic sur le nom d'une note | La renommer, dans la liste ou dans son onglet |
| Clic droit sur une note ou un onglet | Renommer, dupliquer, épingler ou supprimer |
| Onglet tiré avec la souris | Changer l'ordre des onglets |

- Une sélection qui part du dessus d'un accordéon replié et va au bout de son titre prend aussi son contenu caché.
- Ctrl + Z n'annule pas le repli d'un accordéon. Les touches des raccourcis se changent dans les réglages.

## Différence avec le Markdown courant

- `__texte__` souligne. Le Markdown n'a pas de souligné, et y voit du gras. C'est Discord qui l'emploie ainsi.
- `_texte_` ne fait rien. L'italique s'écrit `*texte*`.
- `__init__`, comme en Python, serait donc souligné : `Ctrl` + `Z` rend les caractères tapés, et `\__init__` ou un texte entre accents graves l'évite.
