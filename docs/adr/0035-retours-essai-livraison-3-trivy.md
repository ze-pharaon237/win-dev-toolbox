# 0035 : retours de l'essai de la livraison 3 de Trivy

**Date :** 2026-12-29
**Remplace :** la règle RG-313 de l'[ADR 0034](0034-precisions-livraison-3-trivy.md).
**Complète :** la fiche [04-trivy](../cadrage/04-trivy.md) (RG-273, RG-276).

## Pourquoi

À l'essai sous Windows, rien ne montrait qu'une vulnérabilité se déplie. Et la confirmation d'un export, affichée 3 secondes en bas à droite, n'a pas été vue.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-314** | Une vulnérabilité a devant elle le même triangle qu'une bibliothèque : vers la droite si elle est fermée, vers le bas si elle est dépliée. La souris devient une main sur les lignes qui se déplient |
| **RG-315** | Un export réussi affiche « Export terminé », avec le nom du fichier, au-dessus du filtre. Le message reste jusqu'à l'export suivant ou la fermeture du détail, comme celui d'un échec |

## Conséquences

- « Lien copié » reste un message de quelques secondes (RG-273).
- Les notifications de l'appli et de Windows arrivent à la livraison 4 (F-12). Elles concernent la fin d'une série de scans (RG-279), pas l'export.
