# fix-0003 : token coupé après un point

**Date :** 2026-12-30
**Concerne :** le JWT, le champ du token.
**Statut :** fait (0.25.2), essayé sous Windows.

- **Problème :** un token long passait à la ligne après un point ou un tiret, avant le bord du champ. On croyait voir une espace dans le token.
- **Cause :** egui coupe de préférence une ligne après un signe.
- **Correction :** le token se coupe à n'importe quel caractère, au bord du champ, comme il le faisait déjà en lecture seule. Les autres champs ne changent pas.
- **Vérifié par :** `a_token_is_cut_at_the_edge_of_the_field`. Essai sous Windows réussi.
