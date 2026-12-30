# fix-0001 : calendrier du bloc-notes trop large

**Date :** 2026-12-30
**Concerne :** le bloc-notes, « Choisir une date » (RG-380).
**Statut :** fait (0.25.1), essayé sous Windows.

- **Problème :** le calendrier prenait environ 600 px de large, alors que ses sept jours n'en occupaient que la moitié.
- **Cause :** la flèche « Mois suivant » se plaçait au bout de toute la largeur disponible, ce qui étirait la bulle.
- **Correction :** la bulle a la largeur des sept jours, 222 px, et chaque jour est une case de 30 × 30. Les flèches sont alignées sur lundi et dimanche.
- **Vérifié par :** `the_calendar_is_as_wide_as_a_week`, qui contrôle la largeur sur douze mois.
