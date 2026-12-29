# 0036 : précisions de la livraison 4 de Trivy

**Date :** 2026-12-29
**Complète :** la fiche [04-trivy](../cadrage/04-trivy.md) (RG-279, RG-280), et les règles des notifications de la fiche [01-fondations](../cadrage/01-fondations.md) (RG-31 à RG-35) et de l'[ADR 0010](0010-sans-outil-exemple.md) (RG-67).

## Pourquoi

Trivy refuse de télécharger une base encore valable : « Mettre à jour » (RG-280) ne ferait alors rien. La fiche ne dit pas non plus si une base absente se télécharge depuis les réglages, si ce téléchargement prévient à sa fin, ni ce qu'écrit une notification.

## Décision

| N° | Règle ajoutée |
|---|---|
| **RG-316** | « Mettre à jour » télécharge toujours la base. Si elle est encore valable, une question prévient d'abord que les fichiers seront peut-être identiques, avec la taille à télécharger. Si elle est périmée, il n'y a pas de question. Après un échec ou une annulation, l'ancienne base reste, avec ses dates |
| **RG-317** | Pour une base absente, le bouton s'appelle « Télécharger » et pose la question du premier scan, avec les trois tailles (RG-253) |
| **RG-318** | Le téléchargement d'une base compte comme un traitement de l'outil : jamais en même temps qu'un scan (RG-09), avec son étape, ses Mo et « Annuler », dans les réglages comme dans l'outil. Sa fin crée une notification, comme celle d'une série (RG-279) |
| **RG-319** | La notification d'une série donne son état, le nombre d'échecs, le nombre de fichiers, et le nombre de vulnérabilités critiques et hautes. Jamais un chemin, ni un nom de fichier ou de projet. « Aucune vulnérabilité » demande que tous les fichiers le disent (RG-255, RG-283) |
| **RG-320** | Le message en bas à droite reste 8 secondes. Ce temps ne passe que si la fenêtre est au premier plan. Un nouveau message remplace le précédent, qui reste dans la cloche |
| **RG-321** | « Ailleurs » (RG-31) : une autre page est affichée, ou la fenêtre n'est pas au premier plan. Le résultat d'un téléchargement de base se voit aussi dans les réglages : cette page compte alors comme celle de l'outil |
| **RG-322** | Le repère de RG-33 est un cercle vide sur l'icône de l'onglet quand l'outil travaille, et un point plein quand il a un résultat non vu. Au survol et pour un lecteur d'écran, il est écrit en toutes lettres |

## Conséquences

- Pour obliger Trivy à télécharger une base valable, l'appli change deux dates dans son fichier `metadata.json`, puis les remet si rien n'est arrivé. Vérifié avec Trivy 0.77.0 pour Linux, dans un conteneur jetable : l'ancienne base n'est supprimée qu'une fois la nouvelle entièrement reçue.
- **Limite :** si l'appli est tuée pendant ce téléchargement, la base reste utilisable, mais elle est vue comme périmée. Le scan suivant la met à jour, ou prévient si le réglage est « À la main ».
- **Limite :** si l'installation échoue après la réception complète, l'ancienne base est perdue, comme pour une mise à jour au moment d'un scan.
- Les notifications sont communes à l'appli. Un autre outil peut s'en servir sans rien changer à la barre ni à la cloche.
