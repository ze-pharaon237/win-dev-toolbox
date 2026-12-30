# fix-0004 : barre d'une citation trop longue

**Date :** 2026-12-30
**Concerne :** le bloc-notes, la citation (RG-438).
**Statut :** fait (0.25.2), essayé sous Windows.

- **Problème :** à la fin d'un accordéon, la barre d'une citation descendait plus bas que son texte, jusqu'au bord du cadre.
- **Cause :** elle occupait toute la hauteur de la ligne, avec l'espace réservé dessous au cadre qui se ferme.
- **Correction :** la barre s'arrête au bas du texte de la dernière ligne. Elle reste continue entre deux lignes d'une même citation.
- **Vérifié par :** `the_bar_of_a_quote_ends_with_its_text`, avec un à trois accordéons imbriqués. Essai sous Windows réussi.
