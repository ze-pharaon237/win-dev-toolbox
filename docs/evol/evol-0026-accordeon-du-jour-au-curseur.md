# evol-0026 : l'accordéon du jour se crée au curseur

**Date :** 2027-01-02
**Concerne :** le bloc-notes. Remplace RG-406, et la place donnée par RG-340 et RG-380.
**Statut :** validé le 2027-01-02, fait et essayé le même jour. Une seule livraison.

## Pourquoi

« Aujourd'hui » crée son accordéon tout en haut de la note, et les autres jours sont rangés par date. L'ordre d'une note doit être celui que l'utilisateur choisit, comme pour un accordéon ordinaire.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-755** | Remplace RG-406 et la place de RG-340 et RG-380. « Aujourd'hui », hier, demain et une date choisie créent leur accordéon au curseur, **toujours au premier niveau de la note**. Sur une ligne vide du premier niveau, il prend sa place. Sinon, il se crée juste après la ligne du curseur, ou après l'élément entier du premier niveau qui la contient : accordéon, tâche, puce ou bloc de code. Aucun tri par date |
| **RG-756** | Sans curseur, l'accordéon se crée à la fin de la note, au premier niveau. Si la note finit par une ligne vide au premier niveau, il prend sa place. « Sans curseur » veut dire : ni clic, ni frappe, ni déplacement du curseur dans la note depuis son ouverture. La position retrouvée de la dernière fois (RG-355) ne compte pas |
| **RG-757** | La note défile pour montrer le titre de l'accordéon et la ligne du curseur, même dans une longue note |

Ne changent pas : si l'accordéon de ce jour existe déjà, il est ouvert et le curseur va à la fin, où qu'il soit dans la note (RG-340, RG-341). `Ctrl` + `Z` annule la création en une fois.

Exemple : le curseur est dans un accordéon, lui-même dans celui de la veille. Le nouveau jour se crée après celui de la veille, jamais dedans.

## Critères d'acceptation

- [x] Création depuis une ligne vide, un texte, le titre d'un accordéon ouvert puis replié, une tâche et un bloc de code (RG-755).
- [x] Curseur dans un accordéon, puis dans un accordéon imbriqué, sur une ligne vide ou non : le jour se crée après, au premier niveau (RG-755).
- [x] La même chose avec hier, demain et une date choisie : aucun tri (RG-755).
- [x] Note rouverte sans y toucher, note vide, et note qui finit par une ligne vide ou par un accordéon replié : à la fin (RG-756).
- [x] Note plus longue que l'écran, affichée en haut : le titre et le curseur sont visibles après le clic, et après le raccourci (RG-757).
- [x] Deux fois de suite : un seul accordéon, et le curseur à la fin de son contenu.
- [x] `Ctrl` + `Z` rend la note d'avant.

## Conséquences

- Les notes déjà écrites ne changent pas, et leur format non plus.
- Aucune nouvelle dépendance.
- Le [guide de saisie](../bloc-notes/saisie.md) décrit la nouvelle place.
- **Précision :** cocher une tâche ou replier un accordéon ne place pas le curseur. Après ces seuls gestes, le jour va donc encore à la fin. Un changement fait dans le code source non plus.
