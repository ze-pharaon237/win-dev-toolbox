# fix-0014 : les coins de l'onglet ouvert

**Date :** 2026-12-31
**Concerne :** le bloc-notes, la note affichée dans la liste (RG-576).
**Statut :** fait (0.34.0), essayé sous Windows.

- **Problème :** là où la note affichée touche la page, les deux coins sont à angle droit, alors que tous les autres sont arrondis.
- **Cause :** les deux bordures étaient seulement coupées à leur rencontre.
- **Correction :** les deux coins sont arrondis, avec le même rayon que l'onglet. Un coin n'est pas dessiné si la liste a défilé et cache ce bord.
- **Vérifié par :** un test de leur place, et mon essai pour l'aspect.
