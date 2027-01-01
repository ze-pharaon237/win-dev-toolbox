# fix-0015 : relecture de tous les textes

**Date :** 2026-12-31
**Concerne :** les textes de l'appli, en français et en anglais (RG-535, RG-536).
**Statut :** fait (0.35.0), essayé sous Windows.

- **Problème :** la relecture prévue par l'[evol-0007](../evol/evol-0007-textes-neutres.md) n'était pas faite. Quelques textes étaient maladroits, surtout en anglais, ou nommaient la même chose de deux façons.
- **Cause :** des phrases traduites mot à mot, et des textes ajoutés à des moments différents.
- **Correction :** 52 remplacements dans les fichiers de textes. Les textes de l'installeur sont relus aussi, sans changement. Exemples :

| Avant | Après |
|---|---|
| Not valid yet, will be in 2 h | Not valid yet, valid in 2 h |
| Lines shown of a code block | Lines shown in a code block |
| Scan without network | Scan offline |
| 12 selected of 340 characters | 12 of 340 characters selected |
| On, Off (JWT) | Enabled, Disabled, comme dans les réglages |
| Content (couleur du token) | Payload, comme le bloc |
| Il n'a pas été modifié, dans session/notes. | Il reste inchangé dans session/notes. |
| Trivy ne démarre pas si l'espace restant doit être inférieur | Trivy ne démarre pas s'il doit rester moins d'espace |

- **Vérifié par :** les tests des textes et ceux de l'affichage à la taille minimale, et mon essai.
