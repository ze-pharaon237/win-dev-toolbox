# 0034 : précisions de la livraison 3 de Trivy

**Date :** 2026-12-29
**Remplace :** la règle RG-303 de l'[ADR 0033](0033-precisions-livraison-2-trivy.md), prévue jusqu'à cette livraison.
**Complète :** la fiche [04-trivy](../cadrage/04-trivy.md) (RG-270 à RG-276, RG-281, RG-290).

## Pourquoi

La fiche ne dit pas quel séparateur est proposé au premier export, ni si la version à installer tient compte des gravités masquées. Elle suppose aussi que la sélection d'egui suffit d'une ligne à l'autre : en fait, elle est perdue dès qu'une de ses extrémités sort de l'écran.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-308** | Le séparateur se choisit à chaque export, dans la même fenêtre que les colonnes. Le dernier choix est retenu. Au premier export, c'est le point-virgule, attendu par Excel en français |
| **RG-309** | Un réglage de plus, « Version proposée » : pour une bibliothèque, elle corrige les vulnérabilités affichées (par défaut), ou toutes, même masquées par le filtre. Une phrase sous le filtre dit lequel des deux est actif |
| **RG-310** | Une même bibliothèque présente en deux versions donne deux groupes, chacun avec sa version proposée |
| **RG-311** | La version proposée pour une bibliothèque est la plus petite qui corrige tout à coup sûr. Une version corrigée d'une autre branche ne suffit pas : avec « 2.12.2, 2.15.0 » pour une vulnérabilité et « 2.13.0 » pour une autre, c'est 2.15.0 |
| **RG-312** | Le détail est un seul texte : la sélection reste entière quand il défile, et sélectionner au-delà du bord le fait défiler (comme RG-296). Au clavier, les flèches déplacent le curseur. `Entrée` replie ou déplie la ligne, ou copie le lien si le curseur est dans l'identifiant |
| **RG-313** | Un export réussi affiche « Export terminé » quelques secondes, comme « Lien copié » (RG-273) |

La gravité d'une vulnérabilité est montrée par la couleur de sa barre, sans son nom, comme sur la maquette. À revoir si ce n'est pas assez lisible.

## Conséquences

- Les groupes sont ouverts à l'ouverture d'un résultat, et les vulnérabilités fermées. Le filtre et les groupes repliés ne sont pas retenus d'une ouverture à l'autre.
- Un groupe replié est exporté : seul le filtre compte (RG-274).
- **Limite :** l'apostrophe de RG-275 se voit dans Excel, par exemple pour `'@babel/core`.
- **Limite :** Excel peut lire comme un nombre une version à deux parties, comme `1.10`. Le fichier, lui, est juste.
