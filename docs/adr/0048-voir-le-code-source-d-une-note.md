# 0048 : voir et modifier le code source d'une note

**Date :** 2026-12-30
**Change :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) : « affichage du source dans l'appli » n'est plus hors périmètre. L'aperçu à côté du texte le reste.
**Statut :** fait, dans une livraison à part (0.23.0).

## Pourquoi

La note s'écrit directement mise en forme. Il manque un moyen de voir et de corriger ce qui est vraiment écrit, comme « Code » et « Preview » sur GitHub, ou le mode texte de Jira.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-462** | Un bouton avec une icône, à gauche de la loupe, passe de la mise en forme au source, et inversement. Son icône et son nom disent où mène le clic : « Voir le code source », ou « Revenir à la mise en forme ». Il n'a pas de raccourci. Un fichier `.txt` n'a pas ce bouton |
| **RG-463** | Le source est modifiable, avec les numéros de ligne à gauche, comme dans le JWT (RG-155). Une ligne qui passe à la ligne à l'écran n'a qu'un numéro. Les boutons de mise en forme sont grisés |
| **RG-464** | Pour une note, le source est son vrai format : du Markdown, et des balises pour ce qu'il n'a pas, comme les couleurs et les accordéons. L'en-tête du fichier (version et nom) n'est pas montré. Pour un `.md` modifié sur place, c'est le texte exact du fichier |
| **RG-465** | Si une balise de la note est mal écrite, revenir à la mise en forme est refusé. Un message dit quelle erreur et à quelle ligne, un clic y mène, et le numéro de la ligne est marqué. Rien de ce que j'ai tapé n'est changé |
| **RG-466** | Dans le source, `Ctrl` + `Z` annule ce que j'y ai tapé. De retour à la mise en forme, il annule d'un coup tout ce qui a changé dans le source. Si je retourne au source sans avoir rien changé entre-temps, son historique est toujours là |
| **RG-467** | La vue n'est pas retenue : une note s'ouvre mise en forme. Voir sans rien changer ne modifie ni la note, ni son fichier |
| **RG-468** | Chercher, exporter et enregistrer marchent aussi dans le source. L'enregistrement suit les mêmes réglages (RG-450) et la même copie de secours (RG-458) |
| **RG-469** | Si je ferme la note ou l'appli avec une erreur dans le source, il est enregistré tel quel : rien n'est perdu. À la réouverture, la note s'affiche dans le source avec son message, jusqu'à ce que l'erreur soit corrigée. C'est la seule exception à RG-467 |

## Ce qui est une erreur, dans une note

- Un accordéon jamais fermé, ou un `</details>` en trop.
- Un `<details>` incomplet : titre absent ou pas fermé, date impossible, mot inconnu.
- Une balise de l'appli avec une valeur inconnue, comme `<c:bleu>` au lieu de `<c:blue>`, jamais fermée sur sa ligne, ou fermée sans être ouverte.
- Un bloc de code jamais fermé.

Une balise que l'appli ne connaît pas, comme `<div>`, reste du texte (RG-359). Un `**` seul aussi, comme en Markdown.

**Un fichier `.md` n'est jamais refusé :** tout texte est du Markdown valable. Ce que l'appli n'affiche pas mis en forme reste du texte.

## Conséquences

- Aucune dépendance nouvelle.
- La lecture d'une note devient capable de dire ce qui ne va pas et où. Avant, elle gardait une balise mal écrite comme du texte, sans le signaler.
- Une note enregistrée avec une erreur a une ligne de plus dans l'en-tête de son fichier, `source: note`. Elle disparaît une fois l'erreur corrigée. Une copie de secours d'un `.md` porte `source: markdown`. Les notes déjà enregistrées se lisent comme avant.
- Une balise de l'appli à la valeur inconnue, déjà présente dans une note comme du texte, est protégée par un `\` dans le source : l'appli n'écrit jamais d'erreur elle-même.
