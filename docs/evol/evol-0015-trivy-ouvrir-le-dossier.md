# evol-0015 : Trivy, ouvrir le dossier d'un fichier scanné

**Date :** 2027-01-01
**Concerne :** Trivy : F-87, nouvelle. Complète RG-266 et RG-268.
**Statut :** fait (0.37.0), validé le 2027-01-01, avec evol-0014, et essayé sous Windows.

## Pourquoi

Après un scan, il faut souvent aller dans le projet pour corriger une version. Aujourd'hui, son chemin n'est visible qu'au survol. « Ouvrir l'emplacement » (RG-293) n'ouvre que les dossiers de l'appli.

## Ce qui change

| N° | Règle ajoutée |
|---|---|
| **F-87** | Ouvrir le vrai dossier d'un fichier scanné |
| **RG-650** | Chaque ligne de fichier a un bouton « Ouvrir le dossier », avant les trois autres. Il ouvre dans l'Explorateur le dossier du fichier d'origine, WSL compris, jamais celui de la copie. Un projet de plusieurs fichiers n'a pas ce bouton sur son titre : ses fichiers peuvent être dans des dossiers différents |
| **RG-651** | Le bouton reste utilisable pendant un scan, et quand la copie a été supprimée. Si le fichier a disparu mais pas son dossier, le dossier s'ouvre |
| **RG-652** | Si le dossier est introuvable, un message bref affiche « Dossier introuvable », et le chemin est en haut de la page. Il n'est jamais recréé (RG-13). La recherche du dossier ne bloque pas la fenêtre, même si WSL est arrêté (RG-07) |

## Critères d'acceptation

- [x] Le bouton demande le dossier d'origine, et non celui de la copie (RG-650).
- [x] Il est utilisable pendant un scan et sans copie (RG-651).
- [x] Un dossier absent affiche le message, et n'est pas créé (RG-652).
- [x] À la taille minimale de la fenêtre, rien ne se chevauche, dans les deux langues.
- [x] À la main : un projet sous Windows, un autre sous WSL, puis un dossier renommé.

## Conséquences

- La colonne du fichier perd la largeur d'un bouton, 40 pixels.
- Aucune nouvelle dépendance : l'appli ouvre déjà ses propres dossiers.
