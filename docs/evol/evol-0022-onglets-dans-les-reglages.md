# evol-0022 : des onglets dans les Réglages

**Date :** 2027-01-01
**Concerne :** la page Réglages : F-97, nouvelle. Complète RG-490, RG-492, RG-494, RG-495 et RG-496 ([ADR 0052](../adr/0052-menu-dans-les-reglages.md)), et RG-601 à RG-603.
**Statut :** proposé. Se code après l'[evol-0021](evol-0021-composants-de-saisie.md).

## Pourquoi

Certaines rubriques sont devenues trop longues. Celle du bloc-notes a huit blocs à la suite, et un thème personnalisé ajoute encore ses couleurs à la fin. Il faut beaucoup défiler pour trouver un réglage.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-97** | Séparer une longue rubrique en onglets |
| **RG-705** | Une rubrique longue a des onglets sous son titre. Seul l'onglet choisi est affiché, et un trait marque son nom. Le menu de gauche ne change pas |
| **RG-706** | Une rubrique courte n'a pas d'onglets : Journal, Mises à jour, À propos, JWT et Ansible Vault. Un onglet seul ne s'affiche pas non plus |
| **RG-707** | Avec un thème personnalisé, une rubrique à onglets a un onglet « Couleurs » en dernier. Une rubrique courte garde ses couleurs à la fin |
| **RG-708** | Le titre et les onglets restent en place quand le contenu défile. Chaque onglet garde sa position de défilement |
| **RG-709** | Une rubrique se rouvre sur son dernier onglet affiché, jusqu'à la fermeture de l'appli. Si l'onglet « Couleurs » n'existe plus, elle s'ouvre sur le premier |
| **RG-710** | Une notification dont le résultat est dans les réglages n'est lue que si son onglet est affiché. Un clic sur la notification ouvre le bon onglet |
| **RG-711** | Les onglets s'utilisent au clavier : `Tab` pour y aller, `←` et `→` pour en changer. Si la place manque, ils passent à la ligne |

## Le découpage

| Rubrique | Onglet | Contenu |
|---|---|---|
| **Apparence** | Général | Thèmes, langue, zoom |
| | Couleurs | Couleurs de l'appli et coloration du code, avec un thème personnalisé |
| **Trivy** | Scan | Analyse, Résultats |
| | Bases et espace | Trivy et ses bases, Espace disque |
| | Couleurs | Avec un thème personnalisé |
| **Bloc-notes** | Écriture | Écriture, Clavier |
| | Styles | Styles par défaut, Titres |
| | Enregistrement | Enregistrement, Taille et mémoire |
| | Fichiers | Notes chiffrées, Corbeille et dossier |
| | Couleurs | Avec un thème personnalisé |

Aucun réglage ne disparaît, et les blocs gardent leur nom.

## À l'écran

```
Bloc-notes
 Écriture    Styles    Enregistrement    Fichiers    Couleurs
 ────────
 Écriture
 ┌──────────────────────────────────────────────────────────┐
 │ …                                                        │
 └──────────────────────────────────────────────────────────┘
 Clavier
 ┌──────────────────────────────────────────────────────────┐
 │ …                                                        │
 └──────────────────────────────────────────────────────────┘
```

## Livraisons

1. **Le visuel :** les onglets et le découpage (RG-705 à RG-707). À essayer avant la suite.
2. **Le reste :** le défilement, l'onglet retenu, les notifications, le clavier et les tests (RG-708 à RG-711).

## Critères d'acceptation

- [ ] Tous les réglages d'avant sont présents, une seule fois (RG-705).
- [ ] Les rubriques courtes n'ont pas d'onglets, et Apparence n'en a pas avec un thème de l'appli (RG-706).
- [ ] Passer d'un thème personnalisé à un thème de l'appli enlève « Couleurs », sans page vide (RG-707, RG-709).
- [ ] Les onglets restent visibles en bas d'une longue page, et chacun retrouve sa position (RG-708).
- [ ] Après être passé sur un outil, la rubrique et l'onglet sont les mêmes (RG-709).
- [ ] Une notification de Trivy reste non lue tant que « Bases et espace » n'est pas affiché (RG-710).
- [ ] Les onglets marchent sans la souris (RG-711).
- [ ] À 900 × 600, dans les deux langues, rien n'est coupé ni superposé (RG-711).

## Conséquences

- Un outil décrit lui-même ses onglets, comme ses réglages : la page Réglages ne connaît toujours aucun outil en particulier (RG-18).
- Trivy ne mesure l'espace occupé qu'à l'ouverture de « Bases et espace ».
- `settings.toml` ne change pas. Aucune nouvelle dépendance.
