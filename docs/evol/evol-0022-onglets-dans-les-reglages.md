# evol-0022 : des onglets dans les Réglages, et une page plus aérée

**Date :** 2027-01-01
**Concerne :** la page Réglages : F-97, nouvelle. Complète RG-490, RG-492, RG-494, RG-495 et RG-496, et remplace la liste de RG-491 ([ADR 0052](../adr/0052-menu-dans-les-reglages.md)). Complète RG-601 à RG-603 et RG-321. Remplace, dans RG-695, la place de l'interrupteur dans une ligne. Remplace les choix de RG-434.
**Statut :** validé le 2027-01-02, fait (0.43.0) et essayé le même jour. Une seule livraison, à la demande de l'utilisateur. RG-745 à RG-747 ajoutées le même jour, à sa demande, après son premier essai.

## Pourquoi

Certaines rubriques sont devenues trop longues. Celle du bloc-notes a huit blocs à la suite, et un thème personnalisé ajoute encore ses couleurs à la fin, sans les ranger. Il faut beaucoup défiler pour trouver un réglage.

Toutes les lignes ont aussi la même carte grise : la page a l'air d'un copier-coller. Et elle n'occupe qu'une petite partie d'une grande fenêtre.

## Ce qui change

### Les onglets

| N° | Règle ajoutée ou remplacée |
|---|---|
| **F-97** | Séparer une rubrique en onglets |
| **RG-705** | Une rubrique a des onglets sous son titre. Seul l'onglet choisi est affiché, et un trait marque son nom |
| **RG-706** | Un onglet seul ne s'affiche pas. Journal et À propos n'ont donc pas d'onglets, et Apparence, JWT et Ansible Vault n'en ont qu'avec un thème personnalisé |
| **RG-707** | Avec un thème personnalisé, chaque rubrique qui a des couleurs a un onglet « Couleurs », en dernier. C'est la même règle pour Apparence et pour tous les outils : une couleur ajoutée plus tard a déjà sa place |
| **RG-708** | Le titre et les onglets restent en place quand le contenu défile. Chaque onglet garde sa position de défilement |
| **RG-709** | Une rubrique se rouvre sur son dernier onglet affiché, jusqu'à la fermeture de l'appli. Si l'onglet « Couleurs » n'existe plus, elle s'ouvre sur le premier |
| **RG-710** | Une notification dont le résultat est dans les réglages n'est lue que si son onglet est affiché. Un clic sur la notification ouvre toujours l'outil, qui montre aussi ce résultat (RG-31) |
| **RG-711** | Les onglets s'utilisent au clavier : `Tab` pour y aller, `←` et `→` pour en changer. Si la place manque, ils passent à la ligne |
| **RG-741** | Dans l'onglet « Couleurs », les couleurs sont rangées en groupes, un par sujet. Le nom du thème est écrit une fois, en haut. Les fichiers de thème ne changent pas |

### La page

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-742** | « Mises à jour » rejoint « À propos », et quitte le menu : Apparence, Journal, À propos, puis les outils. « À propos » donne le nom de l'appli, sa version, son dossier, son fichier de réglages et ses données. « Ouvrir » montre le dossier de l'appli dans l'Explorateur. En dessous : l'état de la mise à jour, la date de la dernière recherche, le bouton, et l'interrupteur de la recherche automatique, qui remplace « Jamais » et « Au démarrage » |
| **RG-743** | Un interrupteur est posé sur la page, sans carte : lui à gauche, le nom et l'aide à sa droite. Les autres réglages d'un même sujet partagent une carte, où un trait sépare les lignes. Le titre d'un groupe est petit, gris et en capitales. Un lecteur d'écran le lit normalement |
| **RG-744** | La page occupe jusqu'à 972 points de large, au lieu de 720 (35 % de plus) |
| **RG-745** | Un réglage qui n'a que deux réponses, comme la langue, est posé sur la page, sans carte, comme un interrupteur : le nom et l'aide à gauche, les deux réponses à droite |
| **RG-746** | Dans « Styles », les accordéons et citations forment un tableau, et les titres un autre : le nom de chaque colonne n'est écrit qu'une fois. Toute la place d'une case se clique. Chaque ligne montre son propre aspect, avec la barre sous un titre qui en a une |
| **RG-747** | « Lignes affichées d'un bloc de code » est un nombre libre de 3 à 100, au lieu de sept choix. Le menu d'un bloc, dans une note, garde les siens (RG-671). « Par défaut » remet 20 lignes, et il est grisé si c'est déjà le cas. De même pour le zoom de l'appli |

## Le découpage

Les couleurs ne sont là qu'avec un thème personnalisé (RG-601).

| Rubrique | Onglet | Groupes |
|---|---|---|
| **Apparence** | Général | Thèmes, langue et zoom |
| | Couleurs | Fonds et bordures, Textes et accent, Messages, Coloration du code |
| **JWT** | Général | Conservation, Saisie |
| | Couleurs | Parties du token |
| **Ansible Vault** | Général | Conservation, Saisie |
| | Couleurs | Vault |
| **Trivy** | Scan | Analyse, Résultats |
| | Bases et espace | Trivy et ses bases, Espace disque |
| | Couleurs | Gravités, Repères de gravité, Résultats |
| **Bloc-notes** | Écriture | Saisie, Clavier |
| | Styles | Accordéons et citations, Titres, Blocs de code |
| | Fichiers | Enregistrement, Notes chiffrées, Corbeille et dossier, Taille et mémoire |
| | Couleurs | Texte, Surlignages, Code, Accordéons |

Aucun réglage ne disparaît. « Lignes affichées d'un bloc de code » passe dans Styles, et « Styles par défaut » s'appelle « Accordéons et citations ».

## À l'écran

```
Bloc-notes
 Écriture    Styles    Fichiers    Couleurs
 ────────
 SAISIE
 ( ●)  Mettre en forme pendant la saisie
       Par exemple **gras**…

 CLAVIER
 ┌──────────────────────────────────────────────────────────┐
 │ Touche des raccourcis                  Alt | Ctrl | Aucun │
 │ ──────────────────────────────────────────────────────── │
 │ Déplacer avec les flèches              Alt | Ctrl | Aucun │
 └──────────────────────────────────────────────────────────┘
```

## Critères d'acceptation

- [x] Tous les réglages d'avant sont présents, une seule fois (RG-705).
- [x] Journal et À propos n'ont pas d'onglets, et Apparence, JWT et Ansible Vault n'en ont pas avec un thème de l'appli (RG-706).
- [x] Passer d'un thème personnalisé à un thème de l'appli enlève « Couleurs », sans page vide (RG-707, RG-709).
- [x] Les onglets restent visibles en bas d'une longue page, et chacun retrouve sa position (RG-708).
- [x] Après être passé sur un outil, la rubrique et l'onglet sont les mêmes (RG-709).
- [x] Une notification de Trivy reste non lue tant que « Bases et espace » n'est pas affiché (RG-710).
- [x] Les onglets marchent sans la souris (RG-711).
- [x] À 900 × 600, dans les deux langues, rien n'est coupé ni superposé (RG-711).
- [x] Chaque couleur d'un thème est dans un groupe, et un seul (RG-741).
- [x] « À propos » montre les mises à jour, et ouvre le dossier de l'appli (RG-742).
- [x] La langue et les deux choix de Trivy à deux réponses n'ont pas de carte (RG-745).
- [x] « Niveau », dans Journal, n'a plus une seconde carte dans la sienne (RG-743).
- [x] Chaque case et chaque liste des deux tableaux change son réglage. La barre d'un titre se voit dans son exemple (RG-746).
- [x] Un nombre de lignes libre est relu à l'ouverture suivante, et un ancien fichier se lit encore (RG-747).
- [x] À la main : « Ouvrir » montre le bon dossier dans l'Explorateur (RG-742).
- [x] À la main : l'aspect, dans un thème clair et un thème sombre, à 900 × 600 et en plein écran (RG-743, RG-744).

## Conséquences

- Un outil décrit lui-même ses onglets et les groupes de ses couleurs, comme ses réglages : la page Réglages ne connaît toujours aucun outil en particulier (RG-18).
- Trivy ne mesure l'espace occupé qu'à l'ouverture de « Bases et espace ».
- Les fichiers de thème ne changent pas, et `settings.toml` garde ses noms. Une version plus ancienne de l'appli ne sait pas lire un nombre de lignes libre : elle mettrait alors le fichier de côté (RG-37).
- Aucune nouvelle dépendance.
