# Bloc-notes : les syntaxes comprises

Taper une de ces marques met le texte en forme dès qu'elle est fermée, et la marque disparaît. `Ctrl` + `Z` juste après rend les caractères tapés. La même liste s'ouvre dans l'outil, avec le bouton « ? ».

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

## Quand rien ne change

- La marque doit toucher le mot, et suivre un espace, une ponctuation ou le début de la ligne. `2 * 3 * 4`, `a*b*c`, `rm *.log *.txt` et `#3` restent intacts.
- Un `\` juste avant une marque l'empêche d'agir, puis disparaît : `\**mot**` donne `**mot**`, et `\# 3` donne `# 3`. Ailleurs, comme dans `C:\temp`, il reste.
- Un texte collé n'est jamais converti.

## Différence avec le Markdown courant

- `__texte__` souligne. Le Markdown n'a pas de souligné, et y voit du gras. C'est Discord qui l'emploie ainsi.
- `_texte_` ne fait rien. L'italique s'écrit `*texte*`.
- `__init__`, comme en Python, serait donc souligné : `Ctrl` + `Z` rend les caractères tapés, et `\__init__` ou un texte entre accents graves l'évite.
