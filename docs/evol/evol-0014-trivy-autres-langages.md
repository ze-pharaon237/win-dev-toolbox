# evol-0014 : Trivy, d'autres langages

**Date :** 2027-01-01
**Concerne :** Trivy : F-60, élargie. Remplace RG-241. Complète RG-242, RG-255, RG-271, RG-283 et RG-290.
**Statut :** fait (0.37.0), validé le 2027-01-01, en une seule livraison, et essayé sous Windows. Scan des programmes compilés abandonné le même jour.

## Pourquoi

L'outil n'accepte que des fichiers Node.js et Java. Trivy sait en lire bien d'autres, avec la base de vulnérabilités déjà téléchargée.

## Étude

Faite sur Trivy 0.77.0, la version livrée : sa documentation, son code, puis de vrais scans de faux projets sous Linux, le 2027-01-01.

| Question | Réponse |
|---|---|
| Nouvelle bibliothèque dans l'appli ? | Non |
| Nouvelle base à télécharger ? | Non. La base de vulnérabilités couvre tous les langages. La base Java ne sert qu'aux `.jar` |
| Même JSON ? | Oui, pour tous les langages. Certains champs facultatifs manquent parfois, ce que l'appli accepte déjà |
| Julia ? | Oui, mais seulement si un `Project.toml` est à côté du `Manifest.toml` (RG-649) |

La difficulté n'est donc pas de lire la réponse, mais de ne jamais afficher « Aucune vulnérabilité » quand Trivy a ignoré une partie du fichier.

## Ce qui change

| N° | Règle ajoutée ou remplacée |
|---|---|
| **RG-636** | Remplace RG-241. Les fichiers acceptés sont ceux du tableau « Fichiers acceptés ». Le message de refus et celui d'un dossier sans résultat les citent par langage |
| **RG-637** | Seul le fichier choisi est copié et scanné. Aucun fichier voisin n'est demandé, comme le `package.json` d'un `yarn.lock` |
| **RG-638** | Le réglage « Dépendances de développement » vaut pour `package-lock.json`, `pnpm-lock.yaml`, `bun.lock`, `composer.lock` et `uv.lock`. Les autres fichiers ajoutés ne permettent pas de les reconnaître seuls : elles sont toujours incluses |
| **RG-639** | Dans un `requirements.txt`, Trivy n'analyse que les versions exactes (`==`) et ignore les autres lignes sans le dire. L'appli compte ces lignes, et le résultat est « Incomplet » (RG-283) |
| **RG-640** | Le résultat est aussi « Incomplet », avec sa raison, pour un `go.mod` d'avant Go 1.17, où les dépendances indirectes manquent, et pour un `pnpm-lock.yaml` d'avant la version 9, où Trivy écarte toujours celles de développement |
| **RG-641** | Le projet scanné figure parfois dans sa propre liste, sans version. Il ne compte pas comme une bibliothèque incomplète (RG-283) |
| **RG-642** | La version proposée (RG-271) suit les règles du langage : celles de npm pour Node.js, Go, Rust, PHP, Dart, Julia et `Package.resolved`, et celles de Python (PEP 440) et de CocoaPods pour les leurs |
| **RG-643** | Le parcours d'un dossier ignore aussi `vendor`, `gomod`, `.venv`, `venv`, `.build`, `Pods` et `.dart_tool` : ce sont des bibliothèques installées |

### Ajouté après les vrais scans

Ces cas n'étaient pas dans la première version validée, et l'ont été ensuite, le 2027-01-01. Sans ces règles, l'appli aurait affiché « Aucune vulnérabilité » à tort.

| N° | Règle ajoutée |
|---|---|
| **RG-647** | Une bibliothèque prise sur une branche a un nom à la place de sa version, comme `main` ou `dev-main`. Trivy ne peut pas la comparer et ne le dit pas : elle compte comme incomplète (RG-283). Java n'est pas concerné, car une vraie version peut y commencer par une lettre |
| **RG-648** | Trivy ignore toujours les dépendances de développement d'un `Pipfile.lock`. S'il y en a, le résultat est « Incomplet », avec leur nombre. Comme pour un ancien `pnpm-lock.yaml` (RG-640), rien n'est signalé si le réglage est sur « Ignorées » |
| **RG-649** | À côté de la copie d'un `Manifest.toml`, l'appli écrit un `Project.toml` minimal qui cite toutes ses bibliothèques. Trivy n'en analyse aucune sans ce fichier. Celui du projet n'est ni demandé, ni lu (RG-637) |

### Fichiers acceptés

| Langage | Fichiers |
|---|---|
| Node.js | `package-lock.json`, `yarn.lock`, `pnpm-lock.yaml`, `bun.lock` |
| Java | `gradle.lockfile`, `pom.xml`, `.jar` |
| Python | `requirements.txt`, `Pipfile.lock`, `poetry.lock`, `uv.lock`, `pylock.toml` |
| Go | `go.mod` |
| Rust | `Cargo.lock` |
| PHP | `composer.lock` |
| Dart | `pubspec.lock` |
| Swift | `Package.resolved`, `Podfile.lock` |
| Julia | `Manifest.toml` |

## Hors périmètre

- Les programmes compilés en Go ou en Rust (F-86, RG-644 à RG-646) : codés, puis retirés avant la publication, car ils ne sont pas nécessaires. Ces numéros ne seront pas réutilisés.
- .NET, Ruby, C/C++, Elixir, et les archives `.war` et `.ear`.
- Lire un `package.json`, un `Cargo.toml` ou un `pyproject.toml` pour écarter les dépendances de développement.

## Critères d'acceptation

- [x] Chaque fichier du tableau est accepté, seul et dans un dossier. Un autre est refusé (RG-636).
- [x] Un rapport de chaque langage est lu, avec ses vulnérabilités et ses versions corrigées.
- [x] Un `yarn.lock` sans `package.json` à côté est scanné en entier (RG-637).
- [x] Le réglage change le résultat des cinq fichiers de RG-638, et d'aucun autre fichier ajouté ici, sauf la mention « Incomplet » d'un `Pipfile.lock` (RG-648).
- [x] Une bibliothèque prise sur une branche et un `Pipfile.lock` avec des dépendances de développement sont « Incomplets » (RG-647, RG-648). Un `Manifest.toml` est scanné sans le `Project.toml` du projet (RG-649).
- [x] Sous Linux, avec le vrai Trivy et le code de l'appli : 21 fichiers de verrouillage donnent le résultat attendu.
- [x] Un `requirements.txt` avec des versions non exactes n'affiche jamais « Aucune vulnérabilité » (RG-639).
- [x] Un `go.mod` d'avant Go 1.17 et un ancien `pnpm-lock.yaml` sont « Incomplets ». Un `go.mod` récent ne l'est pas (RG-640, RG-641).
- [x] Versions de Go avec et sans `v`, préversions de Python (`1.0rc1`, `.dev1`, `.post1`) et de CocoaPods : la bonne version est proposée (RG-642).
- [x] Les dossiers de RG-643 ne sont pas parcourus.
- [x] Une liste de scans gardée par la 0.36.0 se relit sans changement (RG-277).
- [x] À la main : un vrai scan de chaque langage avec `trivy.exe`, Julia compris.

## Conséquences

- Aucune nouvelle dépendance, et rien de plus à télécharger.
- Un dossier peut proposer plus de fichiers qu'avant.
- Ajouter .NET, Ruby ou Elixir plus tard sera du même ordre : un nom de fichier, et ses règles de version.
- `README.md` : la liste des fichiers acceptés change aussi.
