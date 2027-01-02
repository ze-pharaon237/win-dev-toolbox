# NgBlays - Dev ToolBox

Appli Windows de bureau qui regroupe mes petits outils de dev et fonctionne en local.

**État :** les quatre outils prévus sont faits. L'appli continue d'évoluer, et la v1 n'est plus une priorité. Stack : Rust et egui, après comparaison de cinq démos.

**Règle de base :** on avance étape par étape, et on ne code rien avant d'avoir défini et validé ce qu'on construit (voir [Méthode](#méthode--cadrer-avant-de-coder)).

## Pourquoi

J'ai régulièrement besoin de petits outils : lire un JWT, déchiffrer un vault Ansible, lancer un scan Trivy. Les outils en ligne ne conviennent pas, car ils demandent d'y coller des données sensibles.

**Réussi si** je l'ouvre par réflexe à la place d'un site web, et si elle reste assez légère pour que je l'oublie.

## Priorités

Dans cet ordre, quand il faut choisir :

1. **Confidentialité** : aucune donnée ne sort du PC.
2. **Légèreté** : très peu de RAM et de CPU.
3. **Fluidité** : la fenêtre ne se fige jamais.
4. **Simplicité** : peu de fonctions, faciles à maintenir.

## Contraintes

- Windows, **sans droits administrateur**.
- Appli non signée : l'avertissement SmartScreen est accepté.
- Livraison par un installeur ou un `.zip` : l'appli, son programme de mise à jour et `trivy.exe`, sans dossier de DLL.
- L'appli n'écrit jamais hors de son dossier, sauf un export dont je choisis l'emplacement, ou un fichier `.md` ou `.txt` que je choisis de modifier sur place ([ADR 0044](adr/0044-ouvrir-un-fichier-externe.md)).
- Développement et compilation dans Docker.
- Aucun service permanent et aucun lancement au démarrage de Windows.

## Méthode : cadrer avant de coder

Le développement se fait étape par étape, un module à la fois. Chaque module suit le même chemin :

1. **Cadrer.** On remplit ensemble une fiche `cadrage/<module>.md`.
2. **Valider.** Je relis la fiche et je donne mon accord explicite. Sans accord, pas de code.
3. **Découper.** La fiche est découpée en petites livraisons, chacune testable seule.
4. **Coder et tester**, une livraison à la fois.
5. **Utiliser** le module au quotidien quelques jours avant de cadrer le suivant.

Tant que la fiche n'est pas validée, un besoin qui change la met à jour d'abord, le code ensuite.

### Après le cadrage

Les fiches et les ADR décrivent la base de l'appli. Ils ne bougent plus, sauf leurs statuts et leurs critères. Tout ce qui change ensuite a son propre fichier :

| Ce qui change | Identifiant | Où |
|---|---|---|
| **Évolution** : l'appli fait quelque chose de nouveau, ou autrement | `evol-0001` | [evol/](evol/README.md) |
| **Correction** : l'appli ne fait pas ce qui était prévu, ou s'affiche mal | `fix-0001` | [fix/](fix/README.md) |
| **Architecture** : structure du code, bibliothèque importante, format de fichier, sécurité, publication | ADR 0001 | `adr/` |

- Chaque dossier a sa propre numérotation. Un numéro ne change pas et n'est pas réutilisé.
- Les numéros `F-` et `RG-` continuent ceux des fiches et des ADR.
- Une règle remplacée est citée avec son numéro. L'ancien document n'est pas corrigé : le plus récent l'emporte.
- Les ADR déjà écrits restent à leur place, même ceux qui seraient aujourd'hui des évolutions.
- Un nouvel outil a toujours sa fiche dans `cadrage/`.

### Contenu d'une fiche

| Rubrique | Ce qu'elle précise |
|---|---|
| **But** | Le problème réglé, et quand je m'en sers |
| **Fonctionnalités** | Liste numérotée (`F-01`…), triée en « première version », « plus tard » et « non » |
| **Règles de gestion** | Liste numérotée (`RG-01`…) : un comportement précis et vérifiable par règle, cas limites compris |
| **Écrans et parcours** | Ce que je vois et fais, y compris les états vide, en cours et erreur |
| **Données** | Ce qui est lu, gardé en mémoire, écrit sur le disque, et quand c'est effacé |
| **Erreurs et limites** | Entrées invalides, tailles maximales, messages affichés |
| **Performance** | Seuils propres au module, en plus du budget général |
| **Critères d'acceptation** | Comment vérifier chaque règle de gestion |
| **Hors périmètre** | Ce qu'on ne fait pas |
| **Questions ouvertes** | Ce qui reste à décider |

Exemple de règle de gestion, pour le JWT :

> **RG-01** : un token avec `alg: none` est affiché « non signé », jamais « valide ».

### Prêt à coder

- [ ] Les fonctionnalités de la première version sont listées.
- [ ] Chaque règle de gestion est vérifiable et a son critère d'acceptation.
- [ ] Les cas d'erreur et les limites sont décrits.
- [ ] Il ne reste aucune question ouverte qui bloque la première version.
- [ ] J'ai validé la fiche.

## Budget de performance

Seuils de départ, à ajuster au cadrage de chaque module.

| Mesure | Seuil |
|---|---|
| RAM, fenêtre ouverte, tous processus compris | < 50 Mo |
| CPU au repos | 0 % |
| Ouverture | < 0,5 s |
| Coller 1 Mo de texte | Pas de gel visible |
| Coller puis supprimer un gros texte, plusieurs fois | La RAM se stabilise, elle ne monte pas à chaque tour |
| Pendant un scan Trivy | Interface fluide, scan annulable |
| Appli fermée | Aucun processus restant |

Trivy est mesuré à part : il consomme ses propres ressources pendant un scan.

## Règles de sécurité

- [ ] L'appli n'ouvre elle-même aucune connexion réseau. Deux exceptions, dans des programmes séparés : la mise à jour et Trivy.
- [ ] Aucun token, clé, mot de passe ou contenu collé n'est écrit dans les logs.
- [ ] Le contenu saisi peut être gardé sur le disque, en clair, uniquement dans le dossier de l'appli. Exception : une note chiffrée n'y est jamais écrite en clair (evol-0006). Un réglage permet de tout effacer à la fermeture. La protection du dossier revient à l'utilisateur.
- [ ] Les primitives cryptographiques viennent de bibliothèques reconnues, jamais de code maison.
- [ ] Un secret n'est jamais passé en argument de ligne de commande, car il serait visible des autres processus.
- [ ] Le développement et les tests utilisent **uniquement de fausses données**.

## Stack

| | Choix |
|---|---|
| **Langage** | Rust |
| **Interface** | egui (via eframe, rendu OpenGL) |

Technos testées et écartées :

| Techno | Raison |
|---|---|
| **Slint** | La plus belle et la plus légère au repos, mais les gros textes de la démo étaient en lecture seule. Les rendre modifiables demanderait un éditeur sur mesure |
| **Tauri** | RAM : 85 Mo au repos, pic à 5 Go pendant les collages |
| **WPF** | Trop de fichiers à livrer, RAM non rendue après suppression |
| **PySide6** | Lancement par un `.cmd`, trop de fichiers à livrer, RAM non rendue après suppression |

Règles de code :

- code et noms de fichiers du code en anglais, commentaires et documentation en français ;
- pas de `unsafe` dans mon code, sauf raison écrite ;
- pas de `unwrap()` sur une donnée venant de l'utilisateur, d'un fichier ou de Trivy ;
- `clippy` et `rustfmt` font partie de `make check` ;
- chaque nouvelle dépendance est justifiée.

## Architecture

```text
Interface   →  un onglet par outil, aucune logique métier
Outils      →  un module indépendant par outil, testable sans interface
Système     →  fichiers, presse-papiers, lancement de Trivy
```

- Un outil peut être ajouté ou supprimé sans toucher aux autres.
- Les traitements longs ne bloquent jamais l'interface.
- La logique se teste sous Linux, dans Docker. Seuls l'interface et l'accès au système demandent un essai sous Windows.

## Feuille de route

| Étape | Contenu | Risque | Statut |
|---|---|---|---|
| **0** | Démos jetables et choix de la stack | Fort | Fait |
| **1** | Fondations : structure, contrôles, CI, fenêtre vide | Moyen | Fait |
| **2** | JWT | Fort | Fait |
| **3** | Ansible Vault | Fort | Fait |
| **4** | Trivy | Moyen | Fait |
| **5** | Anonymiseur, ou comparateur JSON/YAML | Moyen | Annulé |
| **6** | Bloc-notes | Moyen | Fait |

Chaque étape commence par sa fiche de cadrage, fondations comprises.

Statuts : Prévu, Cadrage, En cours, Fait, Annulé.

## Étape 0 : choix de la stack

Cinq démos jetables ont été comparées sous Windows. **egui est retenu** : un seul `.exe` de 5,7 Mo, rapide, peu de RAM, et des gros textes qui restent modifiables.

| Mesure | egui | Slint | Tauri | WPF | PySide6 |
|---|---|---|---|---|---|
| RAM au repos | 40 Mo | 7 Mo | 85 Mo | 60 Mo | 29 Mo |
| RAM après essais | 65 Mo | pic à 1 Go, puis redescend | pic à 5 Go, puis 700 Mo | ne redescend pas | 2 Go, ne redescend pas |
| CPU au repos | 0 % | 0 % | 0 % | 0 % | 0 % |
| Ouverture | < 1 s | environ 1 s | un peu plus de 1 s | 2 à 3 s | 1 s |
| Taille à livrer | 5,7 Mo | 13 Mo | 5,1 Mo | 158 Mo | 56 Mo |

Ces mesures sont faites à la main, sur un PC rapide : ce sont des ordres de grandeur.

Points faibles d'egui à traiter : l'aspect, seulement passable dans la démo, et le bouton « Agrandir » des blocs, qui ne marchait pas.

**Le code des démos n'est pas repris**, en particulier le bloc-notes.

## Étape 1 : fondations

- [x] Dépôt git public et propre, avec un `README.md` court et une licence MIT.
- [x] `make check` lance le formatage, le lint et les tests dans Docker.
- [x] `make build` produit l'exe Windows.
- [x] La CI lance les mêmes contrôles.
- [x] Un contrôle automatique échoue si une bibliothèque réseau entre dans les dépendances.
- [x] La fenêtre s'ouvre sur un accueil, avec la liste des outils.
- [x] Thèmes, langues, réglages, journal, installeur et mises à jour fonctionnent.
- [x] Les versions sont publiées par GitHub Actions, avec une preuve d'origine.
- [x] Ajouter un outil est expliqué en quelques lignes dans le `README.md`.
- [x] Le budget de performance est de nouveau mesuré.
- [ ] Je comprends le code produit et je peux y faire une petite modification seul.

Le détail est dans la fiche [cadrage/01-fondations.md](cadrage/01-fondations.md).

**Hors périmètre de cette étape :** thèmes personnalisés, notifications Windows.

## Les outils

Premières idées, qui servent de point de départ aux fiches. **Elles ne suffisent pas pour coder :** les fonctionnalités et les règles de gestion sont définies dans la fiche de chaque outil.

### JWT

- Lire l'en-tête et le contenu, avec les dates lisibles et l'expiration bien visible.
- Vérifier la signature avec une clé.
- Modifier le contenu, puis re-signer avec une clé.
- Chiffrer et déchiffrer (JWE), en second temps.

Critères clés :
- [ ] Les exemples officiels des RFC 7515 (signature) et 7516 (chiffrement) passent.
- [x] « Lu » et « signature vérifiée » ne peuvent pas être confondus à l'écran.
- [x] Un token sans signature (`alg: none`) n'est jamais présenté comme valide.
- [x] Un token mal formé affiche une erreur claire, sans plantage.

### Ansible Vault

- Chiffrer et déchiffrer un fichier complet ou une valeur seule.
- Produire et lire un bloc `!vault` correctement indenté dans du YAML.

Critères clés :
- [ ] Ce que l'appli chiffre est déchiffré par le vrai `ansible-vault`, et inversement (test automatique dans Docker).
- [ ] Un mauvais mot de passe donne une erreur claire, jamais un résultat faux.
- [ ] Le chiffrement puis le déchiffrement redonnent exactement le texte de départ, accents et retours à la ligne compris.

### Trivy

- Lancer un scan, suivre son avancement et l'annuler.
- Trier et filtrer par gravité, voir la version corrigée, exporter.

Critères clés :
- [ ] La version de Trivy est fixée et son empreinte contrôlée.
- [ ] Trivy tourne en priorité basse et s'arrête si je ferme l'appli.
- [ ] « Aucune vulnérabilité » et « le scan a échoué » ne peuvent pas être confondus.
- [ ] La date de la base de vulnérabilités est affichée.

### Anonymiseur

**Annulé le 2026-12-29 :** les outils obligatoires passent d'abord. L'idée reste notée ici.

- Remplacer secrets, IP, e-mails et noms choisis par des étiquettes (`IP_1`, `NOM_2`), puis les remettre.

Critères clés :
- [ ] La même valeur reçoit toujours la même étiquette dans un texte.
- [ ] Les remplacements sont affichés avant la copie.
- [ ] L'appli rappelle qu'un élément peut avoir été oublié.

Alternative : un comparateur JSON/YAML entre deux environnements.

### Bloc-notes

Un éditeur sur mesure, avec mise en forme directe du texte ([fiche](cadrage/05-bloc-notes.md)). Le fichier est du Markdown complété par quelques balises, pour que le format ne limite pas la mise en forme.

L'éditeur de la démo egui ne sert pas de base, ni pour le code ni pour l'ergonomie. Il est à repenser entièrement, avec l'optimisation en tête dès le cadrage.

- Onglets, titre, date, cases à cocher, accordéons.
- Texte personnalisable (taille, couleur…), au mot près.
- Notes enregistrées dans le dossier de l'appli. Un export permet de les sortir.

Critères clés :
- [ ] Une coupure pendant l'enregistrement ne fait pas perdre la note.
- [ ] Un texte collé reste modifiable, quelle que soit sa taille.
- [ ] La RAM se stabilise quand on colle puis supprime un gros texte plusieurs fois.
- [ ] Une note modifiée ailleurs n'est pas écrasée sans avertissement.

## Hors périmètre

- Compte, synchronisation, cloud, télémétrie
- IA intégrée
- Version Mac, Linux ou mobile
- Système de plugins externes

## Questions ouvertes

- [x] Trivy : images, dossiers ou les deux ? Des fichiers et des dossiers, pas d'images ([fiche](cadrage/04-trivy.md))
- [x] Trivy : `trivy.exe` livré à côté de l'appli, ou installé à part ? Livré avec l'appli ([fiche](cadrage/04-trivy.md))
- [x] JWT : quels algorithmes en premier ? `HS256`, les autres au choix ([fiche](cadrage/02-jwt.md))
- [x] Ansible : faut-il gérer les vault IDs ? Oui ([fiche](cadrage/03-ansible-vault.md))
- [x] Bloc-notes : quel format de fichier, et faut-il un export en texte simple ? Markdown et quelques balises, export en `.md`, `.txt` ou `.json` ([fiche](cadrage/05-bloc-notes.md))
- [x] Anonymiseur ou comparateur ? Aucun des deux, l'étape 5 est annulée

## Journal des décisions

| Date | Décision | Raison |
|---|---|---|
| 2026-12-27 | Appli Windows locale plutôt que des outils en ligne | Données sensibles |
| 2026-12-27 | Pas de navigateur embarqué | RAM et CPU |
| 2026-12-27 | Langage : Rust | Légèreté, envie d'essayer autre chose |
| 2026-12-27 | Interface : Slint testé d'abord, egui en plan B | Interface native, sans changer de langage |
| 2026-12-27 | Interface : egui retenu, remplace la décision précédente | Comparaison de cinq démos (étape 0) |
| 2026-12-27 | Le bloc-notes de la démo n'est pas repris | Pas une bonne base, trop peu optimisé |
| 2026-12-27 | Bloc-notes : éditeur sur mesure, sans Markdown | Le Markdown limite les possibilités et impose son format |
| 2026-12-27 | Fiche de cadrage validée avant tout code | Définir les fonctionnalités et les règles de gestion d'abord |
| 2026-12-27 | Bloc-notes en dernier | C'est presque une appli à lui seul |
| 2026-12-27 | Nom : NgBlays - Dev ToolBox | Choix définitif |
| 2026-12-27 | Thèmes, réglages, installeur et mises à jour dès les fondations | Base complète avant le premier outil |
| 2026-12-27 | Contenu gardé en clair dans le dossier de l'appli | Responsabilité de l'utilisateur, comme pour le bloc-notes. À revoir plus tard |
| 2026-12-27 | Dépôt public sous licence MIT, documentation comprise | Partager le projet avec son code |
| 2026-12-27 | Interface en français et en anglais, documentation et commentaires en français, code en anglais | L'appli suit la langue du PC |
| 2026-12-27 | Publication par GitHub Actions avec attestation, sans clé de signature | L'origine est vérifiable sans clé à gérer |
| 2026-12-27 | Pas d'outil d'exemple. Traitements, notifications et contenu gardé arrivent avec le premier outil concerné | Pas de code inutilisé, et chaque élément est essayé pour de vrai ([ADR 0010](adr/0010-sans-outil-exemple.md)) |
| 2026-12-29 | Étape 5 annulée : ni anonymiseur, ni comparateur. Le bloc-notes est l'étape suivante | Coder d'abord les outils obligatoires |
| 2026-12-29 | Notes gardées dans `session/notes/`, et non dans un dossier choisi | L'appli n'écrit hors de son dossier que pour un export |
| 2026-12-30 | Notes enregistrées en Markdown, avec quelques balises. Remplace la décision « sans Markdown » du 2026-12-27 | Lisible sans l'appli, et les balises gardent couleurs, surlignage et tailles |
| 2026-12-30 | Le bloc-notes suit d'abord le Markdown, ses propres marques viennent en plus | Un `.md` ne doit jamais être cassé ([ADR 0043](adr/0043-markdown-d-abord.md)) |
| 2026-12-30 | Un fichier `.md` ou `.txt` peut être modifié sur place, hors du dossier de l'appli | Seulement si je le choisis, fichier par fichier ([ADR 0044](adr/0044-ouvrir-un-fichier-externe.md)) |
| 2026-12-30 | Couleurs du code avec `syntect` | Plus de langages, sans listes de mots à tenir ([ADR 0042](adr/0042-couleurs-du-code-avec-syntect.md)) |
| 2026-12-30 | Évolutions dans `docs/evol/`, corrections dans `docs/fix/`. Les ADR sont réservés à l'architecture | Les fiches et les ADR restent ceux du cadrage de base |
| 2026-12-30 | Après la v1 : `yarn.lock` dans Trivy, thème réglable, échanges avec Teams | Finir d'abord l'interface |
| 2026-12-31 | Un dossier par composant, et un dossier par famille de composants | Voir d'un coup d'œil ce qui va ensemble ([ADR 0054](adr/0054-un-dossier-par-composant.md)) |
| 2026-12-31 | Thèmes personnalisés avant la v1. Remplace, pour le thème, la décision du 2026-12-30 | Le thème sombre est à revoir, autant faire les deux ensemble ([evol-0009](evol/evol-0009-themes-personnalises.md)) |
| 2026-12-31 | Avant la v1 : voir et vider la mémoire, et les couleurs d'un outil dans son dossier. Après : un champ de texte ligne par ligne pour le JWT et Ansible Vault | Le champ est un gros chantier ([evol-0011](evol/evol-0011-memoire-liberable.md), [evol-0012](evol/evol-0012-couleurs-dans-les-outils.md), [evol-0013](evol/evol-0013-champ-ligne-par-ligne.md)) |
| 2026-12-31 | Le champ de texte ligne par ligne passe avant la v1 | Même après la suppression d'un texte de 249 Ko, la RAM restait au-dessus de 100 Mo ([evol-0013](evol/evol-0013-champ-ligne-par-ligne.md), [ADR 0055](adr/0055-champ-de-texte-ligne-par-ligne.md)) |
| 2027-01-01 | La v1 n'est plus une priorité. Trivy passe d'abord, avec d'autres langages | L'appli publiée suffit au quotidien ([evol-0014](evol/evol-0014-trivy-autres-langages.md)) |
| 2027-01-01 | F-21 et F-22 annulées : ni icône près de l'horloge, ni démarrage avec Windows | L'appli garde son contenu et s'ouvre vite : la fermer souvent est plus économe ([ADR 0006](adr/0006-zone-de-notification-et-demarrage.md)) |
