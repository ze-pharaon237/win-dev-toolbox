# 0037 : précisions de la livraison 1 du bloc-notes

**Date :** 2026-12-30
**Complète :** la fiche [05-bloc-notes](../cadrage/05-bloc-notes.md) (RG-326, RG-328, RG-329, RG-335, RG-390, RG-392).

## Pourquoi

La fiche prévoit le code dans le texte, mais aucun bouton pour lui : `{ }` crée un bloc de code, ce qui est autre chose. Elle n'a pas de texte souligné. Rien ne dit dans l'appli quelles marques elle comprend. Enfin, elle ne dit pas quoi faire d'une action plus grosse que l'historique, ni quelle est la mise en forme d'une nouvelle ligne.

## Décision

| N° | Règle ajoutée |
|---|---|
| **F-83** | Souligner un texte, et afficher l'aide des syntaxes. Première version, livraison 1 |
| **RG-399** | Le souligné s'ajoute aux mises en forme de RG-329 et suit les mêmes règles. Bouton après « Italique », ou `__mot__` pendant la frappe. `***mot***` donne du gras italique, comme en Markdown |
| **RG-400** | Le code dans le texte a son bouton, après « Barré ». Il montre une lettre entre deux accents graves, pas `</>`, qui ferait penser à du HTML |
| **RG-401** | Un bouton « ? », à droite de la barre, ouvre une bulle avec toutes les syntaxes comprises et leur résultat. Elle ne montre que ce qui marche déjà : chaque livraison ajoute les siennes. [La même liste](../syntaxe-bloc-notes.md) est dans la documentation |
| **RG-402** | La dernière action reste toujours annulable, même si elle dépasse à elle seule les 10 Mo de RG-326 |
| **RG-403** | `Entrée` commence une ligne sans mise en forme. Après une marque Markdown convertie, la frappe reprend la mise en forme d'avant la marque |
| **RG-404** | Un texte collé venu d'ailleurs arrive sans mise en forme, même au milieu d'un texte en gras |

Le découpage de la fiche ne change pas. Il se lit ainsi :

| Sujet | Livraison |
|---|---|
| Boutons « couleur » et « surlignage » avec leur flèche, dernier choix retenu (RG-387, RG-388) | 1, à la souris. Le clavier vient avec les raccourcis, en livraison 2 |
| `Tab` et `Maj` + `Tab` (RG-334) | 2. D'ici là, `Tab` ne fait rien dans la note |
| Raccourcis des boutons « Souligner » et « Code » | 2, lettres à choisir. Avec `Ctrl` (RG-397), `C` est déjà pris par la copie |
| `[texte](https://…)` (RG-390) | 4, avec les liens. D'ici là, il reste du texte |
| Réglage qui désactive le Markdown (RG-395) | 4, avec les réglages |

## Conséquences

- **`__mot__` n'est pas du Markdown standard :** il n'a pas de souligné, et `__mot__` y donne du gras. L'usage suivi ici est celui de Discord.
- Le code dans le texte est dans un cadre, avec ses propres couleurs dans les thèmes.
- Dans le fichier `.note`, le souligné est écrit `<u>` et `</u>`. Ce que devient le souligné dans un export `.md` se décide en livraison 4.
- Avant la liste des notes (livraison 3), l'outil n'a qu'une note, « Note 1 ». « Garder ma version » (RG-358) met l'autre version dans un second fichier de `session/notes/`, visible dans l'appli à partir de la livraison 3.
- Les emojis viennent de la police Segoe UI Emoji, lue dans Windows au premier caractère qui en a besoin (complète l'ADR 0005). Ils sont en couleur grâce à l'option `color_fonts` d'`epaint`, la partie dessin d'egui, déjà dans l'exe. **Limite :** la police reste ensuite en mémoire, et le dessin dépend de la version de Windows.
- **Limite :** une ligne de plus de 10 Ko est mise en page par tranches d'environ 2 000 caractères. Chaque tranche commence une nouvelle ligne à l'écran, sans rien changer au texte.
- **Limite :** le texte en cours de composition d'une saisie japonaise ou chinoise n'apparaît qu'une fois validé.
