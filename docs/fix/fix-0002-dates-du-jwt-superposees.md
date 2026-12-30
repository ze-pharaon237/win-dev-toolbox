# fix-0002 : dates du JWT superposées

**Date :** 2026-12-30
**Concerne :** le JWT, la date au bout d'une ligne (RG-73).
**Statut :** fait (0.25.2), essayé sous Windows.

- **Problème :** quand `iat` et `exp` se suivent, le bas du « g » de « ago » passait sous la date de la ligne suivante.
- **Cause :** la bulle était plus haute que sa ligne, d'environ 3 px. Son fond recouvrait donc le bas du texte du dessus.
- **Correction :** la bulle ne dépasse plus de sa ligne, et sa police est réduite juste assez pour y tenir. Un pixel sépare deux bulles.
- **Vérifié par :** `the_bubbles_of_two_lines_do_not_overlap`, en modifiable et en lecture seule. Essai sous Windows réussi.
