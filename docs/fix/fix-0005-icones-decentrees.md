# fix-0005 : icônes trop basses dans les boutons

**Date :** 2026-12-31
**Concerne :** tous les boutons à icône de l'appli (RG-151).
**Statut :** fait (0.28.0), à confirmer sous Windows.

- **Problème :** dans un bouton, il y a plus de place au-dessus de l'icône qu'en dessous.
- **Cause :** egui pose les icônes sur la ligne d'écriture du texte, et la bibliothèque des icônes ajoute un décalage fixe vers le bas. Avec Segoe UI, le total est trop bas d'environ 1 px.
- **Correction :** le décalage est calculé d'après la police réellement chargée, pour que le milieu d'une icône soit au milieu de sa ligne. Il vaut pour toute l'appli. À côté d'un texte, une icône remonte donc aussi d'environ 1 px.
- **Vérifié par :** `icons_are_centered_in_their_line`, avec la police intégrée, car les tests n'ont pas Segoe UI. Mon essai reste à faire.
