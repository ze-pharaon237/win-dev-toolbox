# fix-0007 : boutons et textes de l'espace disque de Trivy

**Date :** 2026-12-31
**Concerne :** Trivy, réglages, bloc « Espace disque » (RG-280, RG-286, RG-293).
**Statut :** fait (0.32.1), essayé sous Windows.

- **Problème :**
  - sur les lignes « Fichiers copiés » et « Résultats », le texte de « Ouvrir l'emplacement » et de « Nettoyer » touche ou dépasse le bord du bouton. Les deux lignes du dessus sont correctes ;
  - dans ce bloc, les descriptions sont plus petites que celles des autres réglages.
- **Cause :**
  - le titre repliable de ces deux lignes met la marge intérieure des boutons à zéro. Ce réglage reste actif pour les boutons dessinés ensuite sur la même ligne ;
  - ces descriptions sont écrites avec la petite police (12), au lieu de celle des lignes de réglage.
- **Correction :**
  - la marge nulle est limitée au titre, dans son propre `ui.scope` ;
  - les descriptions ont la même police que celles de `setting_row.rs`.
- **Vérifié par :** `each_line_of_the_disk_space_looks_the_same`, qui compare les boutons et la police des quatre lignes, en français et en anglais. Il échoue sans la correction. Reste mon essai, à la taille minimale.

## Fichiers concernés

Dans `crates/app/src/tools/trivy/ui/space_panel/` :

| Fichier | Ce qui change |
|---|---|
| `kept_files_list.rs` | La marge nulle (`button_padding.x = 0.0`) et la description en petit |
| `mod.rs` | La description en petit des deux bases, dans `show_base` |

## Décidé

- Le panneau « Espace occupé » de la page Trivy, plus étroit, prend la même taille de texte. À la taille minimale de la fenêtre, il défile donc un peu : à juger à l'essai.
