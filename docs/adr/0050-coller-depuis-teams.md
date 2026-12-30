# 0050 : coller depuis Teams, sans collage en bloc de code

**Date :** 2026-12-30
**Complète :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (F-82, RG-328, RG-369) et l'[ADR 0043](0043-markdown-d-abord.md) (RG-440).
**Statut :** reporté après la v1. Proposé, pas encore validé : l'essai avec Teams passe avant.

## Pourquoi

Un message copié dans Teams arrive dans la note sans aucune mise en forme. C'est l'inverse de l'[ADR 0049](0049-copier-vers-teams.md).

F-82 prévoyait autre chose, qui n'est plus à faire : coller du Markdown est fait depuis l'ADR 0043, et « coller comme bloc de code » est abandonné. Créer le bloc puis coller dedans suffit.

## Décision

| N° | Règle ajoutée |
|---|---|
| **F-84** | Coller un message copié dans Teams en gardant sa mise en forme |
| **RG-478** | Un clic droit dans la note propose « Coller depuis Teams ». `Ctrl` + `V` et « Coller » ne changent pas |
| **RG-479** | Gras, italique, souligné, barré, code, liens, puces et leurs niveaux, citations et blocs de code sont repris. Les titres suivent RG-440. Une ligne qui commence par ☐ ou ☑ devient une tâche |
| **RG-480** | Une couleur ou un surlignage prend la plus proche des couleurs de l'appli (RG-331). Un noir, un blanc ou un gris est ignoré : c'est la couleur normale de Teams |
| **RG-481** | Ce que la note n'a pas devient du texte : numéros de liste, cellules d'un tableau, mentions. Une image est ignorée, et rien n'est téléchargé |
| **RG-482** | Un lien n'est gardé que s'il commence par `http://` ou `https://`. Sinon, il ne reste que son texte |
| **RG-483** | Sans mise en forme dans le presse-papiers, la commande colle comme « Coller » |
| **RG-484** | `Ctrl` + `Z` annule ce collage en une fois. La taille maximale s'applique (RG-369) |
| **RG-485** | La commande est absente dans un bloc de code, le code source, un fichier `.txt` et un bloc agrandi |

## Critères d'acceptation

- [ ] Un vrai message d'essai de Teams, au texte inventé, donne le résultat attendu (RG-479 à RG-482).
- [ ] Une note copiée vers Teams, puis recopiée ici, garde ce que Teams a gardé.
- [ ] HTML vide, incomplet, mal fermé ou très imbriqué : pas de plantage, aucun texte perdu. Lien `javascript:` : seulement son texte.
- [ ] Presse-papiers vide, ou texte simple (RG-483). Un seul `Ctrl` + `Z`, collage trop gros refusé (RG-484).
- [ ] `Ctrl` + `V` donne exactement la même chose qu'avant (RG-478).

## Conséquences

- Aucune dépendance prévue : un petit lecteur, limité à ce que la note sait afficher. Si l'essai montre que le HTML de Teams est trop irrégulier, une bibliothèque sera proposée ici avant d'être ajoutée.
- **Limite :** un texte venu d'une autre appli, comme Word ou un navigateur, peut marcher avec cette commande, sans garantie.
