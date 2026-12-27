# 0005 : barre de titre propre à l'appli, avec les outils en onglets

**Date :** 2026-12-27
**Remplace :** dans la fiche [01-fondations](../cadrage/01-fondations.md), le menu de gauche (F-01, RG-02, RG-26, RG-27, RG-33), les écrans « Accueil » et « Outil affiché » et la ligne « Navigation » des décisions. Dans l'[ADR 0004](0004-contenu-livraison-2.md), le point sur l'état du menu.

## Pourquoi

Le menu de gauche prend de la place et se charge à chaque ajout. Le logo répète l'icône de la barre des tâches. La barre de titre de Windows ne peut pas contenir nos boutons, et tranche avec les couleurs de l'appli.

## Décision

La barre de titre de Windows est remplacée par une barre dessinée par l'appli. Le menu de gauche disparaît : l'outil occupe toute la largeur. Tout est fait à la livraison 2.

```text
┌────┬───────────┬───────┬─────────────────────┬──────┬───┬───────────┐
│ ⌂  │ ▤ Exemple │ ⚿ JWT │   (déplacer ici)    │ 🔔 1 │ ⚙ │ —   □   ✕ │
├────┴───────────┴───────┴─────────────────────┴──────┴───┴───────────┤
│  [ contenu de l'outil, sur toute la largeur ]                       │
└─────────────────────────────────────────────────────────────────────┘
```

| N° | Règle modifiée |
|---|---|
| **F-01** | Fenêtre redimensionnable, avec une barre de titre propre à l'appli et un onglet par outil |
| **RG-02** | L'onglet de l'outil affiché est souligné, et pas seulement coloré |
| **RG-26** | Supprimée avec le menu. Le numéro n'est pas réutilisé |
| **RG-27** | Le bouton Accueil, à gauche de la barre, ramène à l'accueil sans rien perdre ni arrêter. Il n'y a plus de logo |
| **RG-33** | L'icône de l'onglet indique si l'outil travaille ou s'il a un résultat non vu, même quand l'onglet est réduit à son icône |

| N° | Règle ajoutée |
|---|---|
| **RG-62** | Les onglets sont fixes : un par outil, dans l'ordre de la liste, sans bouton pour les fermer |
| **RG-63** | S'il manque de la place, seul l'onglet de l'outil affiché garde son nom. Les autres se réduisent à leur icône, et leur nom s'affiche au survol. Il reste toujours une zone vide pour déplacer la fenêtre |
| **RG-64** | La barre se comporte comme celle de Windows : glisser déplace la fenêtre, un double-clic l'agrandit ou la restaure, et les bords de la fenêtre la redimensionnent. Les boutons réduire, agrandir et fermer sont à droite |

La cloche (RG-32) garde son rôle et passe dans la barre, à la livraison 4. Les Réglages y passent aussi.

## Police et icônes

- L'appli utilise Segoe UI, lue dans le dossier des polices de Windows. Si elle est absente, la police intégrée à l'exe la remplace.
- Les icônes viennent toutes du même jeu, Phosphor (licence MIT), avec la bibliothèque `egui-phosphor` : environ 0,5 Mo dans l'exe. Elle remplace la police de symboles d'egui, environ 0,7 Mo.

## Conséquences

- Perdus : le menu d'ancrage de Windows 11 au survol d'« Agrandir », et le menu du clic droit sur la barre. Les retrouver demanderait du code `unsafe` : c'est exclu, et leur absence est acceptée.
- Le critère « Accueil, menu réduit et retour par le logo » devient « Accueil, onglets réduits et retour par le bouton Accueil » (RG-01, RG-02, RG-27, RG-62, RG-63).
- À essayer à la main sous Windows : RG-64, l'ancrage avec `Win` + flèches et en glissant vers un bord, la fenêtre agrandie, plusieurs écrans, un zoom différent de 100 %.
- La RAM est à mesurer de nouveau : Segoe UI est chargée en mémoire.
