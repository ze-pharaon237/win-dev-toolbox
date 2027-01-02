# fix-0020 : le numéro de ligne affiché dans « Ranger les jours »

**Date :** 2027-01-02
**Concerne :** le bloc-notes, [evol-0030](../evol/evol-0030-ranger-les-jours.md), RG-791.
**Statut :** fait (0.44.0).

- **Problème :** RG-791 demande le numéro du code source, « le seul que l'appli affiche ». C'est faux : depuis [evol-0008](../evol/evol-0008-bloc-notes-visuel.md), une note mise en forme a aussi ses numéros dans la marge (RG-581).
- **Cause :** une erreur dans la fiche, vue en écrivant le code. Les deux numéros diffèrent, car le code source a des lignes en plus, comme la fin de chaque accordéon.
- **Correction :** la fenêtre donne le numéro de la marge, celui que l'on voit dans la note en la fermant. Le reste de RG-791 ne change pas.
- **Vérifié par :** `a_click_goes_to_what_stays`, et mon essai.
