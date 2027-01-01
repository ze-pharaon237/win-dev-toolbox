# fix-0018 : les boutons d'un bloc de code agrandi

**Date :** 2027-01-01
**Concerne :** le bloc-notes, un bloc de code agrandi (RG-392, RG-591).
**Statut :** fait (0.38.0), essayé sous Windows.

- **Problème :** dans un bloc agrandi, « Formater », « Copier », « Réduire » et les deux menus ne réagissent pas à la souris : le curseur reste une flèche et le texte ne change pas de couleur. Dans la note, les mêmes boutons le font.
- **Cause :** l'en-tête du bloc agrandi a ses propres boutons. Leur couleur était fixe, et le curseur n'était pas demandé.
- **Correction :** la main et la couleur sous la souris sont les mêmes que dans la note.
- **Vérifié par :** `the_buttons_of_an_enlarged_block_react_to_the_mouse`, puis mon essai.
