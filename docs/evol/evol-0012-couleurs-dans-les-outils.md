# evol-0012 : les couleurs d'un outil dans son dossier

**Date :** 2026-12-31
**Concerne :** les thèmes (RG-39, RG-600, RG-608) et la séparation des outils (RG-18). Rien ne change à l'écran.
**Statut :** fait (0.36.0), validé le 2026-12-31 et essayé sous Windows.

## Pourquoi

Un outil doit tenir dans son dossier (RG-18). Les noms et les explications de ses couleurs y sont déjà, mais pas les couleurs elles-mêmes : elles sont dans le thème commun. Ajouter ou retirer un outil oblige donc à modifier les trois thèmes natifs, `theme.rs` et les contrôles de contraste.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-626** | Chaque outil déclare ses couleurs dans son dossier : leurs valeurs pour Clair, Sombre et Sombre 2, et les fonds où chaque texte s'affiche, pour l'avertissement de RG-607 |
| **RG-627** | Le thème commun ne garde que les couleurs générales et la coloration du code, utilisée par trois outils. Il assemble le reste à partir de la liste des outils, sans en connaître aucun |
| **RG-628** | Un thème personnalisé reste un seul fichier, avec une section par outil, dans le même format. Les thèmes déjà créés ou exportés marchent sans changement |

| Outil | Sections qui le rejoignent |
|---|---|
| JWT | `token` |
| Ansible Vault | `vault` |
| Trivy | `severity`, `trivy` |
| Bloc-notes | `text_colors`, `highlights`, `code`, `accordion` |

## Critères d'acceptation

- [x] Les trois thèmes natifs ont exactement les mêmes couleurs qu'avant.
- [x] Un thème exporté par la 0.35.0 s'importe avec les mêmes couleurs (RG-628).
- [x] Mêmes avertissements de contraste qu'avant (RG-607). Seul l'ordre des fonds cités peut changer.
- [x] Aucune section d'un outil n'est citée hors de son dossier : un test le vérifie (RG-626, RG-627).
- [x] À la main : aspect des quatre outils avec un thème natif et un thème personnalisé.

## Conséquences

- Le critère « Presse-papiers, séparation des outils et versions figées » des fondations est coché.
- Un thème exporté ne peut plus devenir natif tel quel, comme le permettait RG-600 : ses sections sont à répartir entre les dossiers.
- Les couleurs d'un outil sont dans `tools/<outil>/themes/` : un fichier par thème natif, et `mod.rs` pour leurs noms et leurs fonds.
- Dans un nouvel export, les sections ne sont plus dans le même ordre. Cela ne change rien à la lecture.
- Aucune nouvelle dépendance.
