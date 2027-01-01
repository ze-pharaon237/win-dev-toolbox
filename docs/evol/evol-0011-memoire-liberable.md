# evol-0011 : voir et libérer la mémoire

**Date :** 2026-12-31
**Concerne :** la barre de titre, le bloc-notes, et les outils qui gardent des données en mémoire. Complète RG-32, RG-98 et RG-353.
**Statut :** fait (0.36.0), validé le 2026-12-31 et essayé sous Windows.

## Pourquoi

Après avoir travaillé sur de gros textes, la RAM ne redescend pas complètement. L'appli garde des données que je ne vois pas, comme l'historique de `Ctrl` + `Z`. Je veux savoir lesquelles, combien elles pèsent, et pouvoir les vider.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-620** | Un bouton « Mémoire », à gauche de la cloche, ouvre un panneau comme le sien. Au survol, il dit à quoi il sert : voir et vider ce que l'appli garde en mémoire |
| **RG-621** | Le panneau donne une ligne par donnée gardée, rangée par outil : son nom, sa taille, ce que je perds en la vidant, et « Vider ». En haut, le total et « Tout vider ». Une donnée vide n'a pas de ligne |
| **RG-622** | Seul ce qui peut être perdu sans risque est proposé. Un texte, une note, un ancien token, un résultat ou un réglage n'est jamais supprimé. Une note non enregistrée reste en mémoire |
| **RG-623** | Vider s'applique tout de suite, sans confirmation : la ligne dit avant le clic ce qui est perdu |
| **RG-624** | Les tailles sont calculées seulement quand le panneau est ouvert. Le bouton n'affiche donc aucun chiffre, et l'appli reste à 0 % de processeur au repos |
| **RG-625** | Chaque outil déclare lui-même ce qu'il garde, dans son dossier. La barre de titre ne connaît aucun outil (RG-18) |
| **RG-629** | Dans un champ du JWT ou d'Ansible Vault, l'historique de `Ctrl` + `Z` ne garde que le morceau changé, 10 Mo au plus par champ. egui gardait jusqu'à cent copies du texte entier. Les actions les plus anciennes partent d'abord, et la dernière reste toujours |
| **RG-634** | Une donnée répétée n'est gardée qu'une fois, et une liste vidée rend sa place. Cela vaut surtout pour les couleurs d'un bloc de code : chaque ligne en gardait une copie, bien plus lourde que son texte |
| **RG-635** | Deux secondes après le dernier travail d'un outil, et après « Vider », l'appli demande à Windows de reprendre la mémoire qu'elle a libérée. Aucune donnée n'est supprimée, et l'appli ne se réveille qu'une fois |

## Ce qui est proposé

| Outil | Donnée | Ce que je perds |
|---|---|---|
| JWT, Ansible Vault | Historique de `Ctrl` + `Z` des champs, 10 Mo au plus par champ | Je ne peux plus annuler ce qui est déjà fait |
| Bloc-notes | Historique de `Ctrl` + `Z`, 10 Mo au plus par note | La même chose |
| Bloc-notes | Notes ouvertes non affichées, déjà enregistrées | Rien : elles sont relues quand j'y reviens |

```text
                                        [▤][🔔][⚙]  –  □  ×
┌──────────────────────────────────────────────┐
│ Mémoire                 18 Mo   [Tout vider] │
│ ──────────────────────────────────────────── │
│ JWT                                          │
│ Historique de Ctrl + Z   12 Mo       [Vider] │
│ Les modifications ne pourront plus être      │
│ annulées.                                    │
│ ──────────────────────────────────────────── │
│ Bloc-notes                                   │
│ Notes ouvertes non affichées  6 Mo   [Vider] │
│ Aucune perte : elles sont relues à leur      │
│ prochain affichage.                          │
└──────────────────────────────────────────────┘
```

## Hors périmètre

- La RAM totale de l'appli : le Gestionnaire des tâches la donne déjà.
- Vider tout seul, après un délai ou au-delà d'une taille.

## Critères d'acceptation

- [x] Chaque donnée affiche une taille proche de ce qu'elle occupe, et 0 après « Vider » (RG-621).
- [x] « Tout vider » ne change aucun texte, aucune note, aucun ancien token et aucun réglage (RG-622).
- [x] Une note non enregistrée, avec l'enregistrement manuel, reste en mémoire (RG-622).
- [x] `Ctrl` + `Z` ne ramène rien après « Vider », et remarche à la modification suivante.
- [x] Panneau fermé : aucun calcul (RG-624).
- [x] Vingt modifications d'un gros texte ne gardent que ce qui a changé, et des actions au hasard s'annulent exactement (RG-629).
- [x] À 900 pixels de large, dans les deux langues et au clavier : les onglets et les boutons restent utilisables (RG-620).
- [x] Un JSON aux lignes répétées partage quelques états de couleur, et une note vidée rend la place de ses lignes (RG-634).
- [x] Un seul réveil après un travail, puis plus aucun (RG-635).
- [x] À la main : RAM relevée avant et après « Tout vider », avec un gros JSON dans le JWT puis dans un bloc de code du bloc-notes.
- [ ] À la main : la même chose plusieurs fois, sur une journée de travail. La RAM ne doit pas monter à chaque tour.

## Mesures

Relevé sous Windows avant RG-634 et RG-635, dans le Gestionnaire des tâches :

| Étape | RAM |
|---|---|
| JWT, JSON de 1 Mo, puis de 5 Mo | 64 Mo, puis 95 Mo |
| JWT, `{}` à la place, puis « Tout vider » | 86 Mo, puis 77 Mo |
| Bloc-notes, JSON de 5 Mo dans un bloc de code | 519 Mo |
| Bloc-notes, texte supprimé, puis « Tout vider » | 200 Mo |
| Bloc-notes, note fermée | de 75 à 77 Mo |

Ce que l'appli utilise vraiment, mesuré sous Linux dans un test, sans la fenêtre ni le pilote graphique :

| Étape | Avant | Après |
|---|---|---|
| Bloc-notes, JSON imbriqué de 1 Mo dans un bloc de code | environ 60 Mo | environ 22 Mo |
| Bloc-notes, 125 000 lignes supprimées, puis « Tout vider » | 17 Mo | 3 Mo |
| JWT, JSON de 5 Mo | 27 Mo | 18 Mo |
| JWT, `{}` à la place, puis « Tout vider » | 4,5 Mo | 3,5 Mo |

Dans le JWT, presque tout était donc déjà libéré par l'appli. Ce qui reste affiché sous Windows serait gardé par Windows ou par le pilote graphique : RG-635 agit sur la part de Windows.

Relevé sous Windows après RG-634 et RG-635 :

| Étape | RAM |
|---|---|
| JWT, texte supprimé, puis « Tout vider » | 55 Mo, contre 77 avant |
| Bloc-notes, JSON de 5 Mo dans un bloc de code | 219 Mo, contre 519 avant |
| Bloc-notes, note fermée, juste après | 148 Mo, le temps de l'enregistrer ([fix-0017](../fix/fix-0017-enregistrement-lent-du-code.md)) |
| Bloc-notes, note fermée et enregistrée | 68 Mo |

## Conséquences

- egui ne donne pas la taille de son historique : il est remplacé par le nôtre (RG-629). La mise en page d'un gros texte modifiable, bien plus lourde, n'est pas dans le panneau : c'est l'[evol-0013](evol-0013-champ-ligne-par-ligne.md) qui la supprime.
- `Ctrl` + `Z` n'annule plus que des changements de texte. Avant, il s'arrêtait aussi sur un simple déplacement du curseur.
- La RAM du Gestionnaire des tâches peut baisser moins que le total affiché : Windows et le pilote graphique ne rendent pas tout immédiatement.
