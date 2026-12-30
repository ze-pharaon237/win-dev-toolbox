# 0052 : un menu à gauche dans les Réglages

**Date :** 2026-12-30
**Complète :** l'[ADR 0014](0014-reglages-des-outils.md), qui reportait ce menu. La fiche [01-fondations](../cadrage/01-fondations.md) (F-10).
**Statut :** fait (0.25.0), essayé sous Windows. Le dernier critère reste à confirmer point par point.

## Pourquoi

Avec quatre outils, la page Réglages compte huit groupes à la suite. Il faut beaucoup défiler pour trouver un réglage.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-490** | La page Réglages a un menu à gauche, avec une rubrique par ligne. Seule la rubrique choisie est affichée, à droite, avec son nom en titre |
| **RG-491** | Le menu a deux parties. D'abord les réglages de l'appli : Apparence, Journal, Mises à jour, À propos. Puis, sous un titre « Outils », une rubrique par outil qui a des réglages, dans l'ordre des onglets |
| **RG-492** | Le menu reste en place quand la rubrique défile. Chaque rubrique garde sa position de défilement |
| **RG-493** | La rubrique affichée est marquée par un fond et un trait à gauche. Le menu s'utilise au clavier : `Tab`, puis `Entrée` ou `Espace` |
| **RG-494** | La page s'ouvre sur Apparence. Ensuite, elle se rouvre sur la dernière rubrique affichée, jusqu'à la fermeture de l'appli |
| **RG-495** | Une notification dont le résultat est dans les réglages d'un outil n'est lue que si la rubrique de cet outil est affichée. Avant, ouvrir la page Réglages suffisait |
| **RG-496** | Les réglages de Trivy et du bloc-notes sont rangés en blocs, un par sujet. Un bloc a un titre, puis une seule carte où un trait sépare les lignes. Un espace sépare deux blocs |

## Critères d'acceptation

- [x] Une seule rubrique affichée, et toutes accessibles depuis le menu (RG-490, RG-491).
- [x] Un outil sans réglage n'est pas dans le menu. Sans aucun outil à régler, le titre « Outils » n'y est pas non plus (RG-491).
- [x] Menu fixe, et défilement propre à chaque rubrique (RG-492).
- [x] Menu utilisable au clavier (RG-493).
- [x] Rubrique retrouvée après être passé sur un outil (RG-494).
- [x] Notification lue dans la bonne rubrique seulement (RG-495).
- [x] Blocs de Trivy et du bloc-notes : titres dans l'ordre, et tous les réglages d'avant présents (RG-496).
- [ ] À la main : aspect dans les deux thèmes et les deux langues, et fenêtre à 900 × 600.

## Conséquences

- Trivy : Analyse, Résultats, Trivy et ses bases, Espace disque. Bloc-notes : Enregistrement, Écriture, Clavier, Taille et mémoire, Corbeille et dossier. Certains réglages changent donc de place, aucun ne disparaît.
- « À propos » passe avant les outils, alors que l'ADR 0014 le plaçait après : sous le titre « Outils », il semblerait en faire partie.
- Le menu ne change ni les outils, ni `settings.toml`. Les blocs ne changent que les réglages affichés de Trivy et du bloc-notes. Un nouvel outil apparaît seul dans le menu (RG-18).
- Trivy ne mesure l'espace occupé par ses bases qu'à l'ouverture de sa rubrique, et non plus à chaque ouverture des Réglages.
