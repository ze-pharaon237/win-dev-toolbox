# 0038 : précisions de la livraison 2 du bloc-notes

**Date :** 2026-12-30
**Complète :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (RG-325, RG-334 à RG-338, RG-340, RG-342, RG-344, RG-345, RG-370, RG-380, RG-382) et l'[ADR 0037](0037-precisions-livraison-1-bloc-notes.md).

## Pourquoi

La fiche ne dit pas quelles lettres prennent « Souligner » et « Code », ni ce que fait `Retour arrière` au début d'une tâche. RG-340 (« en haut de la note ») et RG-380 (« du plus récent au plus ancien ») se contredisent si l'accordéon de demain existe déjà. Quelques gestes, comme sortir d'un bloc de code, manquent aussi.

## Décision

La livraison 2 reste en un seul morceau.

| N° | Règle ajoutée |
|---|---|
| **RG-405** | « Souligner » prend `Alt` + `U`, « Code dans le texte » `Alt` + `Q` |
| **RG-406** | « Aujourd'hui » crée toujours son accordéon tout en haut, même au-dessus de celui de demain. Les autres dates se placent selon RG-380 |
| **RG-407** | `Retour arrière` au début d'une tâche, d'une puce ou d'un titre d'accordéon en fait un texte. Un second appui le joint à la ligne du dessus. Le contenu d'un accordéon reste, un niveau plus haut |
| **RG-408** | Ce qui est placé sous une tâche ou une puce la suit : `Tab`, `Maj` + `Tab`, `Alt` + `↑` et `Alt` + `↓`. `Entrée` à la fin d'une tâche qui a des sous-tâches en crée une première dessous |
| **RG-409** | « Tâche » et « Puce » changent les lignes sélectionnées, et les remettent en texte si elles le sont déjà toutes. « Bloc de code » suit RG-382 sans sélection. Avec une sélection, ses lignes deviennent le code. Dans un bloc, il en refait du texte |
| **RG-410** | `Entrée` sur la dernière ligne d'un bloc de code, si elle est vide, sort du bloc. `Retour arrière` dans un bloc vide en fait un texte. Un bloc ouvert en entier (RG-344) peut être réduit à nouveau |
| **RG-411** | Au sens de RG-338, une sélection couvre un accordéon replié si elle vient d'une ligne plus haut et va jusqu'au bout de son titre. Sélectionner seulement le titre permet donc de le renommer sans perdre le contenu |
| **RG-412** | Replier ou ouvrir n'est pas une modification au sens de RG-325 : `Ctrl` + `Z` ne le défait pas |
| **RG-413** | La bulle « ? » (RG-401) a une seconde page, « Clavier et souris », avec tout ce qu'un nouvel utilisateur ne peut pas deviner. Les touches affichées suivent les réglages. Chaque livraison ajoute ses gestes, et [la même liste](../syntaxe-bloc-notes.md) est dans la documentation |

Le découpage de la fiche se lit ainsi :

| Sujet | Livraison |
|---|---|
| Choix du langage d'un bloc, flèche et `Alt` + `Maj` + `E` (RG-342, RG-387) | 4, avec les couleurs. D'ici là, un nouveau bloc est en texte brut, et le langage déjà écrit dans un fichier est gardé |
| Raccourcis de « Nouvelle note » (3), « Lien », « Chercher » et « Exporter » (4) | Avec leur bouton. D'ici là, ils ne font rien |
| Bouton des tâches restantes, « à droite des onglets » (RG-373) | 2, à droite de la barre de mise en forme. Il rejoint les onglets en livraison 3 |

## Conséquences

- **`Alt` seule sous Windows :** `winit`, la bibliothèque de fenêtre d'egui, ne transmet pas son relâchement à Windows quand la fenêtre n'a pas de menu. Le menu système ne s'ouvre donc pas. Confirmé à l'essai.
- `Alt` + une lettre arrive aussi comme une lettre tapée : la note l'ignore.
- « Agrandir » a son propre historique. Une fois le bloc réduit, tout ce qui y a été changé compte pour une seule action de la note.
- Une note de la livraison 1 s'ouvre telle quelle : le format prévoyait déjà ces lignes.
