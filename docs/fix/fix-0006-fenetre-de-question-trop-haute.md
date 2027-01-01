# fix-0006 : fenêtre de question trop haute

**Date :** 2026-12-31
**Concerne :** toutes les fenêtres de question de l'appli.
**Statut :** fait (0.31.0), essayé sous Windows.

- **Problème :** une question courte, comme « Supprimer cette note épinglée ? », a parfois un grand vide sous ses boutons.
- **Cause :** la rangée des boutons prenait toute la hauteur disponible. Or egui garde la taille de la fenêtre précédente : après une question longue, la suivante restait aussi haute.
- **Correction :** la rangée a la hauteur d'un bouton. Rien d'autre ne change dans les autres outils.
- **Vérifié par :** `a_short_question_is_not_as_tall_as_the_previous_one`. Essai sous Windows réussi.
